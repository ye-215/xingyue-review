//! XY-PLAN-030 Phase 6 合成规模压测（无外网、无真实站点/正文）。
//! 运行：cargo run -p xy-reader-source --example adr0020_phase6_bench -- --out <json>

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use xy_reader_model::ports::{
    BoxFuture, HttpFailure, HttpFailureKind, HttpFetcher, JsHttpRequest, JsHttpResponse,
    MemorySourceCache, SourceCache,
};
use xy_reader_model::{BookSearchResult, BookSource, BookSourceType, SearchEvent, SourceCancel};
use xy_reader_source::event_queue::SearchEventQueue;
use xy_reader_source::*;

#[derive(Clone)]
struct MockFetcher {
    inner: Arc<MockInner>,
}

struct MockInner {
    delay_ms: u64,
    requests: AtomicUsize,
    active: AtomicUsize,
    peak: AtomicUsize,
    first_completed: Mutex<Option<Instant>>,
}

impl MockFetcher {
    fn new(delay_ms: u64) -> Arc<Self> {
        Arc::new(Self {
            inner: Arc::new(MockInner {
                delay_ms,
                requests: AtomicUsize::new(0),
                active: AtomicUsize::new(0),
                peak: AtomicUsize::new(0),
                first_completed: Mutex::new(None),
            }),
        })
    }

    fn reset(&self) {
        self.inner.requests.store(0, Ordering::SeqCst);
        self.inner.peak.store(0, Ordering::SeqCst);
        *self.inner.first_completed.lock().unwrap() = None;
    }

    fn first_completed_at(&self) -> Option<Instant> {
        *self.inner.first_completed.lock().unwrap()
    }
}

impl HttpFetcher for MockFetcher {
    /// 基准模拟端口：把 sleep 放入阻塞任务池，等价于真实异步 HTTP 端口不占 runtime worker，
    /// 从而测得并发档位（24/12）与软截止/继续路径。
    fn fetch_async<'a>(
        &'a self,
        request: &'a JsHttpRequest,
        cancel: &'a SourceCancel,
    ) -> BoxFuture<'a, Result<JsHttpResponse, HttpFailure>> {
        let this = self.clone();
        let request = request.clone();
        let cancel = cancel.clone();
        Box::pin(async move {
            tokio::task::spawn_blocking(move || this.fetch(&request, &cancel))
                .await
                .map_err(|_| {
                    HttpFailure::new(HttpFailureKind::Network, "bench blocking task failed")
                })?
        })
    }

    fn fetch(
        &self,
        request: &JsHttpRequest,
        _cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        let now = self.inner.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.inner.peak.fetch_max(now, Ordering::SeqCst);
        self.inner.requests.fetch_add(1, Ordering::SeqCst);
        if self.inner.delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(self.inner.delay_ms));
        }
        let out = Ok(JsHttpResponse {
            status: 200,
            final_url: request.url.clone(),
            text: r#"<html><body><div class="book"><a href="/book/x"><h3 class="name">书</h3></a><span class="author">作者</span></div></body></html>"#.to_string(),
            headers: vec![],
            content_type: "text/html; charset=utf-8".to_string(),
        });
        self.inner.active.fetch_sub(1, Ordering::SeqCst);
        let mut first = self.inner.first_completed.lock().unwrap();
        if first.is_none() {
            *first = Some(Instant::now());
        }
        out
    }
}

fn source(i: usize) -> BookSource {
    let base = format!("http://h{i}.mock.local/s{i}");
    BookSource {
        id: String::new(),
        source_url: base.clone(),
        name: format!("S{i:03}"),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: false,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: 0,
        book_url_pattern: String::new(),
        explore_url: String::new(),
        search_url: format!("{base}/search?q={{{{key}}}}&page={{{{page}}}}"),
        rule_search_json: Some(
            json!({
                "bookList": "class.book",
                "name": "class.name@text",
                "author": "class.author@text",
                "bookUrl": "tag.a@href"
            })
            .to_string(),
        ),
        rule_explore_json: None,
        rule_book_info_json: None,
        rule_toc_json: None,
        rule_content_json: None,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: String::new(),
        variable_comment: String::new(),
        created_at: 0,
        updated_at: 0,
    }
}

fn opts(queue: usize, concurrency: usize, soft_deadline_ms: Option<u64>) -> SearchSessionOptions {
    SearchSessionOptions {
        page: 1,
        fallback_keys: Vec::new(),
        explore_fallback: true,
        timeout_ms: Some(10_000),
        soft_deadline_ms,
        max_concurrency: Some(concurrency),
        result_queue_capacity: Some(queue),
        ..Default::default()
    }
}

fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| {
            s.split_whitespace()
                .nth(1)
                .and_then(|v| v.parse::<u64>().ok())
        })
        .map(|pages| pages * 4)
        .unwrap_or(0)
}

fn direct_queue_bench(sources: usize, capacity: usize) -> Value {
    let queue = SearchEventQueue::new(capacity);
    let started = Instant::now();
    for i in 0..sources {
        queue.push(SearchEvent::Result {
            item: BookSearchResult {
                name: format!("书{i}"),
                book_type: String::new(),
                author: String::new(),
                cover_url: None,
                intro: None,
                latest_chapter_title: None,
                detail_key: format!("d{i}"),
                source_key: format!("s{i}"),
                source_name: format!("S{i}"),
            },
        });
    }
    let elapsed_us = started.elapsed().as_micros() as u64;
    let before_drain = json!({
        "result_len": queue.result_len(),
        "merged": queue.merged_count(),
        "evicted": queue.evicted_count(),
        "push_elapsed_us": elapsed_us,
    });
    let drained = queue.drain().len();
    json!({
        "capacity": capacity,
        "pushed": sources,
        "drained_events": drained,
        "result_len_before_drain": before_drain["result_len"],
        "merged": queue.merged_count(),
        "evicted": queue.evicted_count(),
        "push_elapsed_us": elapsed_us,
    })
}

#[tokio::main(flavor = "multi_thread", worker_threads = 32)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out_path = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1).cloned());
    let sources: Vec<BookSource> = (0..711).map(source).collect();
    let rss_before = rss_kb();

    let mut queue_runs = Vec::new();
    for capacity in [256usize, 512] {
        let mock = MockFetcher::new(0);
        mock.reset();
        let engine = SourceEngine::new(
            EngineConfig {
                max_inflight_sources: 32,
                ..EngineConfig::default().with_limits(2, 8)
            },
            mock.clone(),
            None,
            Some(Arc::new(MemorySourceCache::new()) as Arc<dyn SourceCache>),
        );
        let started = Instant::now();
        let first_result_event: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        let sink = first_result_event.clone();
        let on_event = move |event: SearchEvent| {
            if matches!(event, SearchEvent::Result { .. }) {
                let mut slot = sink.lock().unwrap();
                if slot.is_none() {
                    *slot = Some(Instant::now());
                }
            }
        };
        let outcome = engine
            .search_session(
                &sources,
                "剑",
                &opts(capacity, 24, None),
                None,
                &SourceCancel::new(),
                &on_event,
            )
            .await;
        let wall_ms = started.elapsed().as_millis() as u64;
        let first_event = *first_result_event.lock().unwrap();
        let first_event_ms = first_event.map(|at| at.duration_since(started).as_millis() as u64);
        let first_completed = mock.first_completed_at();
        let first_completed_to_event_ms = first_completed
            .zip(first_event)
            .map(|(done, event)| event.saturating_duration_since(done).as_millis() as u64);
        queue_runs.push(json!({
            "capacity": capacity,
            "wall_ms": wall_ms,
            "first_result_event_ms": first_event_ms,
            "first_fetch_return_to_first_result_event_ms": first_completed_to_event_ms,
            "requests": mock.inner.requests.load(Ordering::SeqCst),
            "peak_concurrency": mock.inner.peak.load(Ordering::SeqCst),
            "phase": outcome.snapshot.phase,
            "scanned": outcome.snapshot.scanned,
            "success": outcome.snapshot.success,
            "total_sources": outcome.snapshot.total_sources,
            "final_items": outcome.result.items.len(),
        }));
    }

    let mut concurrency_runs = Vec::new();
    for concurrency in [24usize, 12] {
        let mock = MockFetcher::new(20);
        mock.reset();
        let engine = SourceEngine::new(
            EngineConfig {
                max_inflight_sources: 32,
                ..EngineConfig::default().with_limits(2, 8)
            },
            mock.clone(),
            None,
            Some(Arc::new(MemorySourceCache::new()) as Arc<dyn SourceCache>),
        );
        let started = Instant::now();
        let outcome = engine
            .search_session(
                &sources,
                "剑",
                &opts(256, concurrency, None),
                None,
                &SourceCancel::new(),
                &|_| {},
            )
            .await;
        concurrency_runs.push(json!({
            "max_concurrency": concurrency,
            "simulated_fetch_ms": 20,
            "wall_ms": started.elapsed().as_millis() as u64,
            "requests": mock.inner.requests.load(Ordering::SeqCst),
            "peak_concurrency": mock.inner.peak.load(Ordering::SeqCst),
            "scanned": outcome.snapshot.scanned,
            "success": outcome.snapshot.success,
        }));
    }

    let mock = MockFetcher::new(3);
    mock.reset();
    let engine = SourceEngine::new(
        EngineConfig {
            max_inflight_sources: 32,
            ..EngineConfig::default().with_limits(2, 8)
        },
        mock.clone(),
        None,
        Some(Arc::new(MemorySourceCache::new()) as Arc<dyn SourceCache>),
    );
    let started = Instant::now();
    let paused = engine
        .search_session(
            &sources,
            "剑",
            &opts(256, 24, Some(20)),
            None,
            &SourceCancel::new(),
            &|_| {},
        )
        .await;
    let paused_wall_ms = started.elapsed().as_millis() as u64;
    let pending = paused.snapshot.pending;
    let resume = paused.resume.clone().expect("resume state");
    let resumed = engine
        .search_session(
            &sources,
            "剑",
            &opts(256, 24, None),
            Some(&resume),
            &SourceCancel::new(),
            &|_| {},
        )
        .await;
    let resume_wall_ms = started.elapsed().as_millis() as u64 - paused_wall_ms;
    let soft_deadline = json!({
        "sources": 711,
        "simulated_fetch_ms": 3,
        "scaled_soft_deadline_ms": 20,
        "paused_phase": paused.snapshot.phase,
        "paused_scanned": paused.snapshot.scanned,
        "paused_pending": pending,
        "paused_active": paused.snapshot.active,
        "paused_wall_ms": paused_wall_ms,
        "resumed_phase": resumed.snapshot.phase,
        "resumed_scanned": resumed.snapshot.scanned,
        "resumed_total": resumed.snapshot.total_sources,
        "resume_wall_ms": resume_wall_ms,
        "total_requests": mock.inner.requests.load(Ordering::SeqCst),
    });

    let q256 = direct_queue_bench(711, 256);
    let q512 = direct_queue_bench(711, 512);
    let rss_after = rss_kb();
    let report = json!({
        "schema": "xingyue.adr0020.phase6_bench.v1",
        "generated_date": "2026-12-31",
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "platform": format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        "cpu_cores": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        "transport": "in-process MockFetcher, one host per synthetic source, no external network",
        "limitations": "合成 711 源与加速软截止；未覆盖真实外网、真实站点差异、GUI/Windows 真机与低配真机",
        "rss_before_kb": rss_before,
        "rss_after_kb": rss_after,
        "rss_delta_kb": rss_after.saturating_sub(rss_before),
        "queue_session_runs": queue_runs,
        "concurrency_runs": concurrency_runs,
        "soft_deadline_scaled": soft_deadline,
        "queue_direct": {"capacity_256": q256, "capacity_512": q512},
    });
    let text = serde_json::to_string_pretty(&report).expect("encode report");
    if let Some(path) = out_path {
        std::fs::write(&path, text).expect("write report");
        println!("wrote {path}");
    } else {
        println!("{text}");
    }
}
