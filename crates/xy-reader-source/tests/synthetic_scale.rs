//! XY-PLAN-030 Phase 6：合成 200～711 源规模矩阵（脱敏、无外网）。
mod harness;
use harness::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use xy_reader_model::ports::JsHttpRequest;
use xy_reader_model::{BookSource, SearchEvent, SearchSessionPhase, SourceCancel};
use xy_reader_source::*;

fn indexed_source(i: usize) -> BookSource {
    let mut src = source(&format!("S{i:03}"), &format!("http://mock.local/s{i}"));
    src.search_url = format!("http://mock.local/s{i}/search?q={{{{key}}}}&page={{{{page}}}}");
    src
}

fn source_index(req: &JsHttpRequest) -> usize {
    req.url
        .split("/s")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn book_html(i: usize) -> String {
    format!(
        r#"<html><body><div class="book"><a href="/book/{i}"><h3 class="name">书{i:03}</h3></a><span class="author">作者{i:03}</span></div></body></html>"#
    )
}

fn options(
    queue: usize,
    max_concurrency: usize,
    soft_deadline_ms: Option<u64>,
) -> SearchSessionOptions {
    SearchSessionOptions {
        page: 1,
        fallback_keys: Vec::new(),
        explore_fallback: true,
        timeout_ms: Some(10_000),
        soft_deadline_ms,
        max_concurrency: Some(max_concurrency),
        result_queue_capacity: Some(queue),
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn synthetic_711_sources_keep_atomic_counts_when_result_queue_is_full() {
    let mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        Ok(response(&book_html(idx)))
    });
    let config = EngineConfig::default().with_limits(2, 8);
    let engine = engine_with(mock.clone(), config, None);
    let sources: Vec<BookSource> = (0..711).map(indexed_source).collect();
    let progress: Arc<Mutex<Vec<(usize, usize, usize, usize, usize, usize)>>> =
        Arc::new(Mutex::new(Vec::new()));
    let sink = progress.clone();
    let on_event = move |event: SearchEvent| {
        if let SearchEvent::Progress { snapshot } = event {
            sink.lock().unwrap().push((
                snapshot.scanned,
                snapshot.success,
                snapshot.failed,
                snapshot.timeout,
                snapshot.cancelled,
                snapshot.total_sources,
            ));
        }
    };
    let outcome = engine
        .search_session(
            &sources,
            "剑",
            &options(4, 24, None),
            None,
            &SourceCancel::new(),
            &on_event,
        )
        .await;
    let snap = &outcome.snapshot;
    assert_eq!(snap.phase, SearchSessionPhase::Completed);
    assert_eq!(snap.total_sources, 711);
    assert_eq!(snap.scanned, 711);
    assert_eq!(snap.success, 711);
    assert_eq!(snap.failed + snap.timeout + snap.cancelled, 0);
    assert_eq!(snap.pending, 0);
    assert_eq!(snap.active, 0);
    assert_eq!(
        snap.success + snap.failed + snap.timeout + snap.cancelled,
        711
    );
    assert_eq!(outcome.result.items.len(), 711);
    assert!(mock.peak() <= 24, "worker bound exceeded: {}", mock.peak());
    let recorded = progress.lock().unwrap();
    assert!(!recorded.is_empty());
    for (scanned, success, failed, timeout, cancelled, total) in recorded.iter() {
        assert_eq!(*total, 711);
        assert!(*scanned <= 711);
        assert!(success + failed + timeout + cancelled <= *scanned);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn synthetic_711_sources_pause_conserves_counts_and_resumes_remaining() {
    let mock = MockFetcher::new(|req| {
        let idx = source_index(req);
        std::thread::sleep(Duration::from_millis(15));
        Ok(response(&book_html(idx)))
    });
    let engine = engine_with(
        mock.clone(),
        EngineConfig::default().with_limits(2, 8),
        None,
    );
    let sources: Vec<BookSource> = (0..711).map(indexed_source).collect();
    let paused = engine
        .search_session(
            &sources,
            "剑",
            &options(256, 24, Some(60)),
            None,
            &SourceCancel::new(),
            &|_| {},
        )
        .await;
    assert_eq!(paused.snapshot.phase, SearchSessionPhase::Paused);
    assert!(paused.snapshot.scanned > 0 && paused.snapshot.scanned < 711);
    assert_eq!(paused.snapshot.total_sources, 711);
    assert_eq!(paused.snapshot.pending, 711 - paused.snapshot.scanned);
    assert_eq!(
        paused.snapshot.scanned,
        paused.snapshot.success + paused.snapshot.failed + paused.snapshot.timeout
    );
    let resume = paused
        .resume
        .clone()
        .expect("resume state for paused session");
    assert_eq!(resume.remaining_source_keys.len(), paused.snapshot.pending);
    let completed = engine
        .search_session(
            &sources,
            "剑",
            &options(256, 24, None),
            Some(&resume),
            &SourceCancel::new(),
            &|_| {},
        )
        .await;
    assert_eq!(completed.snapshot.phase, SearchSessionPhase::Completed);
    assert_eq!(completed.snapshot.total_sources, paused.snapshot.pending);
    assert_eq!(completed.snapshot.scanned, paused.snapshot.pending);
    assert_eq!(completed.snapshot.pending, 0);
    assert_eq!(mock.request_count(), 711);
}
