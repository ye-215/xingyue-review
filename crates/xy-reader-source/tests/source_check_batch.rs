//! XY-PLAN-030 Phase 4：书源校验阶段探测、并发/host gate、软截止暂停继续与停止。

mod harness;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use harness::*;
use xy_reader_model::ports::JsHttpResponse;
use xy_reader_model::{
    BookSource, SearchSessionPhase, SourceCancel, SourceCheckEvent, SourceCheckOutcome,
    SourceCheckResumeState, SourceCheckSessionLimits, SourceCheckStage, SourceCheckStatus,
};
use xy_reader_source::*;

fn limits(
    timeout_ms: u64,
    soft_deadline_ms: u64,
    max_concurrency: Option<usize>,
) -> SourceCheckSessionLimits {
    SourceCheckSessionLimits {
        timeout_ms: Some(timeout_ms),
        soft_deadline_ms: Some(soft_deadline_ms),
        max_concurrency,
    }
}

fn collect_events() -> (
    Arc<Mutex<Vec<SourceCheckEvent>>>,
    impl Fn(SourceCheckEvent) + Send + Sync,
) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    (events, move |event| sink.lock().unwrap().push(event))
}

async fn run_check(
    engine: &Arc<SourceEngine>,
    sources: &[BookSource],
    limits: &SourceCheckSessionLimits,
    resume: Option<&SourceCheckResumeState>,
    cancel: &SourceCancel,
) -> (SourceCheckOutcome, Vec<SourceCheckEvent>) {
    let (events, sink) = collect_events();
    let outcome = engine
        .check_sources_session(sources, limits, resume, cancel, &sink)
        .await;
    let drained = events.lock().unwrap().clone();
    (outcome, drained)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn check_passes_roundtrip_source_with_ordered_stages() {
    let engine = engine_with(roundtrip_mock(), EngineConfig::default(), None);
    let source = source("甲源", "http://mock.local");
    let (outcome, events) = run_check(
        &engine,
        &[source],
        &limits(5_000, 10_000, None),
        None,
        &SourceCancel::new(),
    )
    .await;
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Completed);
    assert_eq!(outcome.snapshot.passed, 1);
    assert_eq!(outcome.results.len(), 1);
    let result = &outcome.results[0];
    assert_eq!(result.status, SourceCheckStatus::Passed);
    assert_eq!(result.chapters_checked, 2);
    let stages: Vec<SourceCheckStage> = result.stages.iter().map(|s| s.stage).collect();
    assert_eq!(
        stages,
        vec![
            SourceCheckStage::Static,
            SourceCheckStage::Search,
            SourceCheckStage::Detail,
            SourceCheckStage::Toc,
            SourceCheckStage::Content
        ]
    );
    assert!(matches!(
        events.last(),
        Some(SourceCheckEvent::Final { .. })
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn check_failure_isolates_other_sources_and_records_failed_stage() {
    let mock = MockFetcher::new(|req| {
        if req.url.contains("/bad/") {
            Ok(JsHttpResponse {
                status: 502,
                final_url: req.url.clone(),
                text: "bad gateway".into(),
                headers: vec![],
                content_type: "text/html".into(),
            })
        } else if req.url.contains("/s?") {
            Ok(response(
                r#"<html><body><div class="book"><a href="/book/1"><h3 class="name">剑来</h3></a><span class="author">甲</span></div></body></html>"#,
            ))
        } else if req.url.ends_with("/book/1") {
            Ok(response(
                r#"<html><body><h1 class="title">剑来</h1><span class="author">甲</span><span class="intro">简介</span><a class="toc" href="/toc/1">目录</a></body></html>"#,
            ))
        } else if req.url.ends_with("/toc/1") {
            Ok(response(
                r#"<html><body><div class="chapter"><a href="/c/1">第一章</a></div></body></html>"#,
            ))
        } else if req.url.ends_with("/c/1") {
            Ok(response(&format!(
                r#"<html><body><div class="ctitle">第一章</div><div class="content"><p>{}</p></div></body></html>"#,
                long_para("第一章")
            )))
        } else {
            Ok(response("<html></html>"))
        }
    });
    let engine = engine_with(mock, EngineConfig::default(), None);
    let good = source("好源", "http://mock.local");
    let bad = source("坏源", "http://mock.local/bad");
    let (outcome, _) = run_check(
        &engine,
        &[good.clone(), bad.clone()],
        &limits(5_000, 10_000, Some(2)),
        None,
        &SourceCancel::new(),
    )
    .await;
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Completed);
    assert_eq!(outcome.snapshot.passed, 1);
    assert_eq!(outcome.snapshot.failed, 1);
    let good_result = outcome
        .results
        .iter()
        .find(|r| r.source_key == good.source_url)
        .unwrap();
    let bad_result = outcome
        .results
        .iter()
        .find(|r| r.source_key == bad.source_url)
        .unwrap();
    assert_eq!(good_result.status, SourceCheckStatus::Passed);
    assert_eq!(bad_result.status, SourceCheckStatus::Failed);
    assert_eq!(bad_result.failed_stage, Some(SourceCheckStage::Search));
    assert!(!bad_result.message.as_deref().unwrap_or("").is_empty());
}

fn slow_roundtrip_mock(delay_ms: u64) -> Arc<MockFetcher> {
    MockFetcher::new(move |req| {
        std::thread::sleep(Duration::from_millis(delay_ms));
        let url = req.url.as_str();
        if url.contains("/s?") {
            Ok(response(
                r#"<html><body><div class="book"><a href="/book/1"><h3 class="name">剑来</h3></a><span class="author">甲</span></div></body></html>"#,
            ))
        } else if url.ends_with("/book/1") {
            Ok(response(
                r#"<html><body><h1 class="title">剑来</h1><span class="author">甲</span><span class="intro">简介</span><a class="toc" href="/toc/1">目录</a></body></html>"#,
            ))
        } else if url.ends_with("/toc/1") {
            Ok(response(
                r#"<html><body><div class="chapter"><a href="/c/1">第一章</a></div></body></html>"#,
            ))
        } else if url.ends_with("/c/1") {
            Ok(response(&format!(
                r#"<html><body><div class="ctitle">第一章</div><div class="content"><p>{}</p></div></body></html>"#,
                long_para("第一章")
            )))
        } else {
            Ok(response("<html></html>"))
        }
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn check_soft_deadline_pauses_and_resume_runs_only_remaining() {
    let engine = engine_with(slow_roundtrip_mock(30), EngineConfig::default(), None);
    let sources: Vec<BookSource> = (0..4)
        .map(|i| source(&format!("源{i}"), &format!("http://mock.local/q{i}")))
        .collect();
    let (paused, _) = run_check(
        &engine,
        &sources,
        &limits(5_000, 20, Some(2)),
        None,
        &SourceCancel::new(),
    )
    .await;
    assert_eq!(paused.snapshot.phase, SearchSessionPhase::Paused);
    assert_eq!(paused.snapshot.passed, 2);
    assert_eq!(paused.snapshot.pending, 2);
    assert_eq!(paused.snapshot.total, 4);
    let resume = paused
        .resume
        .clone()
        .expect("paused must carry resume state");
    assert_eq!(resume.remaining_source_keys.len(), 2);
    assert_eq!(resume.scanned, 2);
    assert_eq!(resume.total, 4);
    let (completed, _) = run_check(
        &engine,
        &sources,
        &limits(5_000, 10_000, Some(2)),
        Some(&resume),
        &SourceCancel::new(),
    )
    .await;
    assert_eq!(completed.snapshot.phase, SearchSessionPhase::Completed);
    assert!(completed.resume.is_none());
    assert_eq!(completed.results.len(), 2);
    assert_eq!(completed.snapshot.scanned, 4);
    assert_eq!(completed.snapshot.passed, 4);
    let resumed_keys: Vec<String> = completed
        .results
        .iter()
        .map(|r| r.source_key.clone())
        .collect();
    assert_eq!(resumed_keys, resume.remaining_source_keys);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn check_cancel_stops_and_keeps_partial_progress() {
    let mock = MockFetcher::new(|req| {
        std::thread::sleep(Duration::from_millis(40));
        if req.url.contains("/s?") {
            Ok(response(r#"<html><body></body></html>"#))
        } else {
            Ok(response("<html></html>"))
        }
    });
    let engine = engine_with(mock, EngineConfig::default(), None);
    let sources: Vec<BookSource> = (0..4)
        .map(|i| source(&format!("源{i}"), &format!("http://mock.local/s{i}")))
        .collect();
    let cancel = SourceCancel::new();
    let engine_clone = engine.clone();
    let cancel_clone = cancel.clone();
    let sources_clone = sources.clone();
    let handle = tokio::spawn(async move {
        let (events, sink) = collect_events();
        let outcome = engine_clone
            .check_sources_session(
                &sources_clone,
                &limits(5_000, 10_000, Some(1)),
                None,
                &cancel_clone,
                &sink,
            )
            .await;
        let drained = events.lock().unwrap().clone();
        (outcome, drained)
    });
    tokio::time::sleep(Duration::from_millis(30)).await;
    cancel.cancel();
    let (outcome, _) = handle.await.unwrap();
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Stopped);
    assert!(outcome.resume.is_none());
    assert_eq!(outcome.snapshot.pending, 0);
    assert!(outcome.snapshot.cancelled + outcome.snapshot.failed >= 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn check_uses_independent_host_gate_two() {
    let mock = MockFetcher::new(|req| {
        std::thread::sleep(Duration::from_millis(25));
        if req.url.contains("/s?") {
            Ok(response(r#"<html><body></body></html>"#))
        } else {
            Ok(response("<html></html>"))
        }
    });
    let mut config = EngineConfig::default();
    config.max_inflight_sources = 32;
    config.max_jobs_per_source = 32;
    config.max_requests_per_host = 32;
    let engine = engine_with(mock.clone(), config, None);
    let sources: Vec<BookSource> = (0..5)
        .map(|i| source(&format!("源{i}"), &format!("http://mock.local/p{i}")))
        .collect();
    let (outcome, _) = run_check(
        &engine,
        &sources,
        &limits(5_000, 10_000, Some(5)),
        None,
        &SourceCancel::new(),
    )
    .await;
    assert_eq!(outcome.snapshot.phase, SearchSessionPhase::Completed);
    assert!(
        mock.peak() <= 2,
        "check host gate exceeded: {}",
        mock.peak()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn static_precheck_fails_without_network_entry() {
    let mock = MockFetcher::new(|_| Ok(response("<html></html>")));
    let engine = engine_with(mock.clone(), EngineConfig::default(), None);
    let mut source = source("无入口源", "http://mock.local/static");
    source.search_url.clear();
    source.rule_search_json = None;
    let (outcome, _) = run_check(
        &engine,
        &[source],
        &limits(5_000, 10_000, None),
        None,
        &SourceCancel::new(),
    )
    .await;
    assert_eq!(outcome.snapshot.failed, 1);
    assert_eq!(
        outcome.results[0].failed_stage,
        Some(SourceCheckStage::Static)
    );
    assert_eq!(mock.request_count(), 0);
}
