//! 手动暂停专项：暂停令牌透传后停止派发、在途收尾进入 Paused 并保留剩余队列。
mod harness;
use harness::*;
use std::time::Duration;
use xy_reader_model::{BookSource, SearchSessionPhase, SourceCancel};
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
