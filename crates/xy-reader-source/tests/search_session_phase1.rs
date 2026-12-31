//! XY-PLAN-030 Phase 1 引擎会话集成测试：立即事件、软截止/暂停/继续、停止、超时诊断与队列背压。
mod harness;
use harness::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use xy_reader_model::ports::{HttpFailure, HttpFailureKind};
use xy_reader_model::{
    BookSource, RuleError, RuleErrorCause, RuleStage, SearchEvent, SearchSessionPhase,
    SearchTimeoutStage, SourceCancel, SourceErrorKind,
};
use xy_reader_source::*;
fn indexed_source(i: usize) -> BookSource {
    let mut src = source(&format!("S{i:02}"), &format!("http://mock.local/s{i}"));
    src.search_url = format!("http://mock.local/s{i}/search?q={{{{key}}}}&page={{{{page}}}}");
    src
}
fn source_index(req: &xy_reader_model::ports::JsHttpRequest) -> usize {
    req.url
        .split("/s")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}
fn book_html(i: usize) -> String {
    format!(
        r#"<html><body><div class="book"><a href="/book/{i}"><h3 class="name">书{i:02}</h3></a><span class="author">作者{i:02}</span></div></body></html>"#
    )
}

fn session_options(max_concurrency: usize) -> SearchSessionOptions {
    SearchSessionOptions {
        page: 1,
        fallback_keys: Vec::new(),
        explore_fallback: true,
        timeout_ms: Some(10_000),
        soft_deadline_ms: None,
        max_concurrency: Some(max_concurrency),
        result_queue_capacity: Some(256),
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn session_reports_first_results_immediately_and_completes_in_input_order() {
    let mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        let delay = if idx < 2 { 20 } else { 1_500 };
        std::thread::sleep(Duration::from_millis(delay));
        Ok(response(&book_html(idx)))
    });
    let engine = engine_with(
        mock.clone(),
        EngineConfig::default().with_limits(2, 8),
        None,
    );
    let sources: Vec<BookSource> = (0..8).map(indexed_source).collect();
    let opts = session_options(4);
    let events: Arc<Mutex<Vec<(Duration, SearchEvent)>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let started = Instant::now();
    let on_event = move |event: SearchEvent| {
        sink.lock().unwrap().push((started.elapsed(), event));
    };
    let outcome = engine
        .search_session(&sources, "剑", &opts, None, &SourceCancel::new(), &on_event)
        .await;
    let total_elapsed = started.elapsed();
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Completed);
    assert_eq!(outcome.snapshot.total_sources, 8);
    assert_eq!(outcome.snapshot.scanned, 8);
    assert_eq!(outcome.snapshot.success, 8);
    assert_eq!(outcome.snapshot.pending, 0);
    assert_eq!(outcome.snapshot.active, 0);
    assert!(outcome.resume.is_none());
    let names: Vec<&str> = outcome
        .result
        .items
        .iter()
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(names[0], "书00");
    assert_eq!(names[7], "书07");

    let recorded = events.lock().unwrap().clone();
    let first_result = recorded
        .iter()
        .find_map(|(at, e)| matches!(e, SearchEvent::Result { .. }).then_some(*at))
        .expect("result event");
    assert!(
        first_result < Duration::from_millis(1_000),
        "first result waited for slow sources/batching: {:?}",
        first_result
    );
    assert!(first_result + Duration::from_millis(500) < total_elapsed);
    assert!(recorded.iter().any(|(_, e)| matches!(
        e,
        SearchEvent::PhaseChanged {
            phase: SearchSessionPhase::Completed,
            resume: None
        }
    )));
    assert!(recorded
        .iter()
        .any(|(_, e)| matches!(e, SearchEvent::Final { resume: None, .. })));
    let results = recorded
        .iter()
        .filter(|(_, e)| matches!(e, SearchEvent::Result { .. }))
        .count();
    assert_eq!(results, 8);
    assert!(
        mock.peak() <= 4,
        "C_eff worker bound exceeded: {}",
        mock.peak()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn soft_deadline_drains_inflight_pauses_without_dispatch_and_resumes() {
    let mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        std::thread::sleep(Duration::from_millis(200));
        Ok(response(&book_html(idx)))
    });
    let engine = engine_with(
        mock.clone(),
        EngineConfig::default().with_limits(2, 8),
        None,
    );
    let sources: Vec<BookSource> = (0..8).map(indexed_source).collect();
    let opts = SearchSessionOptions {
        soft_deadline_ms: Some(400),
        ..session_options(2)
    };
    let events: Arc<Mutex<Vec<SearchEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let on_event = move |event: SearchEvent| sink.lock().unwrap().push(event);
    let paused = engine
        .search_session(&sources, "剑", &opts, None, &SourceCancel::new(), &on_event)
        .await;
    let paused_scanned = paused.snapshot.scanned;
    let paused_pending = paused.snapshot.pending;
    assert_eq!(paused.snapshot.phase, SearchSessionPhase::Paused);
    assert!(paused_scanned < 8);
    assert_eq!(paused.snapshot.success, paused_scanned);
    assert_eq!(paused.snapshot.active, 0);
    assert_eq!(paused_pending, 8 - paused_scanned);
    assert_eq!(paused.snapshot.total_sources, 8);
    let resume = paused.resume.clone().expect("resume state");
    assert_eq!(resume.remaining_source_keys.len(), paused_pending);
    assert_eq!(resume.query, "剑");
    assert_eq!(
        mock.request_count(),
        paused_scanned,
        "no backfill while draining"
    );
    {
        let recorded = events.lock().unwrap();
        assert!(recorded.iter().any(|e| matches!(
            e,
            SearchEvent::PhaseChanged {
                phase: SearchSessionPhase::Draining,
                ..
            }
        )));
        assert!(recorded.iter().any(|e| matches!(
            e,
            SearchEvent::PhaseChanged {
                phase: SearchSessionPhase::Paused,
                resume: Some(_)
            }
        )));
    }

    let resumed_opts = SearchSessionOptions {
        soft_deadline_ms: None,
        ..opts.clone()
    };
    let completed = engine
        .search_session(
            &sources,
            "剑",
            &resumed_opts,
            Some(&resume),
            &SourceCancel::new(),
            &|_| {},
        )
        .await;
    assert_eq!(completed.snapshot.phase, SearchSessionPhase::Completed);
    assert_eq!(completed.snapshot.scanned, paused_pending);
    assert_eq!(completed.snapshot.total_sources, paused_pending);
    assert_eq!(completed.snapshot.pending, 0);
    assert_eq!(completed.result.items.len(), paused_pending);
    assert!(completed.resume.is_none());
    assert_eq!(mock.request_count(), 8);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn user_stop_returns_stopped_fast_and_cancel_is_not_health_failure() {
    let mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        std::thread::sleep(Duration::from_millis(800));
        Ok(response(&book_html(idx)))
    });
    let engine = engine_with(
        mock.clone(),
        EngineConfig::default().with_limits(2, 8),
        None,
    );
    let sources: Vec<BookSource> = (0..6).map(indexed_source).collect();
    let opts = session_options(2);
    let cancel = SourceCancel::new();
    let trigger = cancel.clone();
    let cancel_task = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(40)).await;
        trigger.cancel();
    });
    let started = Instant::now();
    let outcome = engine
        .search_session(&sources, "剑", &opts, None, &cancel, &|_| {})
        .await;
    let elapsed = started.elapsed();
    cancel_task.await.unwrap();
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Stopped);
    assert!(outcome.resume.is_none());
    assert_eq!(outcome.snapshot.scanned, 0);
    assert_eq!(outcome.snapshot.active, 0);
    assert_eq!(outcome.snapshot.pending, 0);
    assert_eq!(outcome.snapshot.cancelled, 6);
    assert!(
        elapsed < Duration::from_millis(500),
        "stop should return without waiting fetch sleep: {:?}",
        elapsed
    );
    assert!(mock.request_count() <= 2);
    let health = engine.health_all();
    assert!(!health.is_empty());
    assert!(health.iter().all(|h| h.failures == 0 && h.cancelled >= 1));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn timeout_diagnostics_and_small_result_queue_keep_counters() {
    let mock = MockFetcher::new(|req| {
        let url = req.url.as_str();
        if url.contains("/slow/") {
            std::thread::sleep(Duration::from_millis(250));
            return Ok(response(&book_html(9)));
        }
        if url.contains("/ct/") {
            return Err(HttpFailure::new(
                HttpFailureKind::Timeout,
                "connect_timeout: connect timeout",
            ));
        }
        let idx = source_index(req);
        Ok(response(&book_html(idx)))
    });
    let engine = engine_with(mock, EngineConfig::default().with_limits(2, 8), None);
    let mut slow = indexed_source(0);
    slow.source_url = "http://mock.local/slow".into();
    slow.search_url = "http://mock.local/slow/search?q={{key}}&page={{page}}".into();
    let mut connect = indexed_source(1);
    connect.source_url = "http://mock.local/ct".into();
    connect.search_url = "http://mock.local/ct/search?q={{key}}&page={{page}}".into();
    let opts = SearchSessionOptions {
        timeout_ms: Some(60),
        result_queue_capacity: Some(1),
        ..session_options(2)
    };
    let outcome = engine
        .search_session(
            &[slow, connect],
            "剑",
            &opts,
            None,
            &SourceCancel::new(),
            &|_| {},
        )
        .await;
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Completed);
    assert_eq!(outcome.snapshot.scanned, 2);
    assert_eq!(outcome.snapshot.timeout, 2);
    assert_eq!(outcome.snapshot.failed, 0);
    assert_eq!(outcome.result.failures.len(), 2);
    let budget = outcome
        .result
        .failures
        .iter()
        .find(|f| f.source_key.ends_with("/slow"))
        .expect("slow failure");
    assert_eq!(budget.timeout_stage, Some(SearchTimeoutStage::SourceBudget));
    assert!(budget.elapsed_ms.unwrap_or(0) >= 50);
    let connect = outcome
        .result
        .failures
        .iter()
        .find(|f| f.source_key.ends_with("/ct"))
        .expect("connect failure");
    assert_eq!(connect.timeout_stage, Some(SearchTimeoutStage::Connect));
    assert!(connect.elapsed_ms.is_some());
    let health = engine.health_snapshot("http://mock.local/slow").unwrap();
    assert_eq!(health.failures, 1);

    // 结果队列容量 1 时，5 个成功源的进度计数与最终聚合仍完整。
    let fast_mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        Ok(response(&book_html(idx)))
    });
    let engine = engine_with(fast_mock, EngineConfig::default().with_limits(2, 8), None);
    let sources: Vec<BookSource> = (0..5).map(indexed_source).collect();
    let opts = SearchSessionOptions {
        result_queue_capacity: Some(1),
        ..session_options(4)
    };
    let outcome = engine
        .search_session(&sources, "剑", &opts, None, &SourceCancel::new(), &|_| {})
        .await;
    assert_eq!(outcome.snapshot.scanned, 5);
    assert_eq!(outcome.snapshot.success, 5);
    assert_eq!(outcome.result.items.len(), 5);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn legacy_shim_overall_timeout_returns_partial_quickly() {
    let mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        std::thread::sleep(Duration::from_millis(800));
        Ok(response(&book_html(idx)))
    });
    let config = EngineConfig::default()
        .with_max_inflight(4)
        .with_limits(2, 8);
    let engine = engine_with(mock, config, None);
    let sources: Vec<BookSource> = (0..4).map(indexed_source).collect();
    let opts = SearchBatchOptions {
        timeout_ms: Some(1_000),
        overall_timeout_ms: Some(60),
        ..Default::default()
    };
    let started = Instant::now();
    let outcome = engine
        .search_batch(&sources, "剑", opts, &SourceCancel::new())
        .await
        .expect("legacy overall timeout keeps partial Ok");
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "legacy overall timeout waited for fetch: {:?}",
        started.elapsed()
    );
    assert!(outcome.items.is_empty());
    assert!(outcome.runs.is_empty());
    assert!(outcome.batches >= 1);
}

#[test]
fn rule_error_js_timeout_maps_stage_and_rule_fragment() {
    let error = RuleError::new(
        RuleStage::Search,
        "name",
        "@js:while(true){}",
        RuleErrorCause::Timeout,
        "script timeout",
        "",
    );
    let failure = map_rule_error("search", "https://a.test", "甲", &error);
    assert_eq!(failure.kind, SourceErrorKind::Timeout);
    assert_eq!(failure.timeout_stage, Some(SearchTimeoutStage::Js));
    assert_eq!(failure.rule_fragment.as_deref(), Some("@js:while(true){}"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scheduler_uses_frozen_host_gate_limits() {
    let engine = engine_with(
        MockFetcher::new(|_| Ok(response("<html></html>"))),
        EngineConfig::default().with_limits(2, 32),
        None,
    );
    let scheduler = engine.scheduler();
    assert_eq!(scheduler.host_gate("a.test").limit(), 5);
    assert_eq!(
        scheduler
            .host_gate_for(RequestClass::Check, "a.test")
            .limit(),
        2
    );
    assert_eq!(
        scheduler
            .host_gate_for(RequestClass::Download, "a.test")
            .limit(),
        1
    );
    assert_ne!(
        scheduler
            .host_gate_for(RequestClass::Search, "a.test")
            .limit(),
        scheduler
            .host_gate_for(RequestClass::Check, "a.test")
            .limit()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn manual_pause_drains_inflight_then_pauses_with_remaining_sources() {
    let mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        std::thread::sleep(Duration::from_millis(250));
        Ok(response(&book_html(idx)))
    });
    let engine = engine_with(
        mock.clone(),
        EngineConfig::default().with_limits(2, 8),
        None,
    );
    let sources: Vec<BookSource> = (0..4).map(indexed_source).collect();
    let mut opts = session_options(2);
    let pause = SourceCancel::new();
    opts.pause = Some(pause.clone());
    let trigger = pause.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(60)).await;
        trigger.cancel();
    });
    let outcome = engine
        .search_session(&sources, "剑", &opts, None, &SourceCancel::new(), &|_| {})
        .await;
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Paused);
    let resume = outcome.resume.expect("paused session keeps resume state");
    assert_eq!(resume.remaining_source_keys.len(), 2);
    assert_eq!(outcome.snapshot.scanned, 2);
    assert_eq!(outcome.snapshot.pending, 2);
    assert_eq!(outcome.snapshot.active, 0);
    assert_eq!(mock.request_count(), 2);
}
