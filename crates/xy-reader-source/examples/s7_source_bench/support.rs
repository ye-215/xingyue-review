//! S-7 源引擎基准的模拟网络端口与公共夹具。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::{
    HttpFailure, HttpFetcher, JsHttpRequest, JsHttpResponse, MemorySourceCache, SourceCache,
};
use xy_reader_model::{BookSource, BookSourceType, SourceCancel, SourceRequestContext};
use xy_reader_source::*;

pub struct MockFetcher {
    books_per_search: usize,
    latency_ms: u64,
    requests: AtomicUsize,
    active: AtomicUsize,
    peak_active: AtomicUsize,
    seen: Mutex<Vec<u64>>,
}

impl MockFetcher {
    pub fn new(books_per_search: usize, latency_ms: u64) -> Arc<Self> {
        Arc::new(Self {
            books_per_search,
            latency_ms,
            requests: AtomicUsize::new(0),
            active: AtomicUsize::new(0),
            peak_active: AtomicUsize::new(0),
            seen: Mutex::new(Vec::new()),
        })
    }

    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    pub fn peak_active(&self) -> usize {
        self.peak_active.load(Ordering::SeqCst)
    }
}

impl HttpFetcher for MockFetcher {
    fn fetch(
        &self,
        request: &JsHttpRequest,
        _cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        let t0 = Instant::now();
        let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak_active.fetch_max(active, Ordering::SeqCst);
        self.requests.fetch_add(1, Ordering::SeqCst);
        let url = request.url.as_str();
        let out = if url.contains("/ajax") {
            thread::sleep(Duration::from_millis(2));
            Ok(JsHttpResponse {
                status: 200,
                final_url: url.to_string(),
                text: "ajax-书19".to_string(),
                headers: vec![],
                content_type: "text/plain".to_string(),
            })
        } else if url.contains("/slow") {
            thread::sleep(Duration::from_millis(self.latency_ms));
            Ok(JsHttpResponse {
                status: 200,
                final_url: url.to_string(),
                text: "<html></html>".to_string(),
                headers: vec![],
                content_type: "text/html".to_string(),
            })
        } else {
            thread::sleep(Duration::from_millis(self.latency_ms));
            let idx: usize = url
                .split("/s/")
                .nth(1)
                .and_then(|rest| rest.split(|c: char| c == '?' || c == '/').next())
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            let mut body = String::from("<html><body>");
            for k in 0..self.books_per_search.max(1) {
                body.push_str(&format!(
                    r#"<div class="book"><a href="/book/{idx}/{k}"><span class="name">书{k}</span></a><span class="author">作者{k}</span></div>"#
                ));
            }
            body.push_str("</body></html>");
            Ok(JsHttpResponse {
                status: 200,
                final_url: url.to_string(),
                text: body,
                headers: vec![],
                content_type: "text/html; charset=utf-8".to_string(),
            })
        };
        self.active.fetch_sub(1, Ordering::SeqCst);
        self.seen
            .lock()
            .unwrap()
            .push(t0.elapsed().as_micros() as u64);
        out
    }
}

pub fn bench_source(idx: usize, ajax: bool) -> BookSource {
    let name_rule = if ajax {
        "@js:java.ajax('http://mock.local/ajax')".to_string()
    } else {
        "class.name@text".to_string()
    };
    BookSource {
        id: format!("s-{idx}"),
        source_url: format!("http://mock.local/src/{idx}"),
        name: format!("基准源{idx:02}"),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: false,
        manual_order: idx as i64,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: 0,
        book_url_pattern: String::new(),
        explore_url: String::new(),
        search_url: format!("http://mock.local/s/{idx}"),
        rule_search_json: Some(
            json!({
                "bookList": "class.book",
                "name": name_rule,
                "author": "class.author@text",
                "bookUrl": "tag.a@href"
            })
            .to_string(),
        ),
        rule_explore_json: None,
        rule_book_info_json: None,
        rule_toc_json: None,
        rule_content_json: Some(
            json!({"content": "class.content@html", "title": "class.title@text"}).to_string(),
        ),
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

pub fn make_sources(n: usize, ajax_last: bool) -> Vec<BookSource> {
    (0..n)
        .map(|i| bench_source(i, ajax_last && i + 1 == n))
        .collect()
}

pub fn build_engine(
    config: EngineConfig,
    mock: Arc<MockFetcher>,
    with_js: bool,
) -> (Arc<SourceEngine>, Arc<SyncSource>) {
    let scheduler = SourceScheduler::new(SchedulerConfig::from_engine(&config));
    let gated = scheduler.scheduled_fetcher(mock.clone());
    let js = if with_js {
        let pool = JsPool::new(
            JsPoolConfig {
                workers: 2,
                ..JsPoolConfig::default()
            },
            EnginePorts {
                check_http: None,
                http: Some(gated.clone()),
                cookies: None,
                rule: None,
                web_page: None,
            }
            .into_ports(),
        );
        Some(pool as Arc<dyn xy_reader_model::JsEvaluator>)
    } else {
        None
    };
    let cache: Arc<dyn SourceCache> = Arc::new(MemorySourceCache::new());
    let engine = SourceEngine::with_parts_and_raw_http(
        config,
        scheduler,
        gated,
        mock,
        js,
        Some(cache),
        Arc::new(AppScope::new()),
    );
    let sync = Arc::new(SyncSource::new(engine.clone()).expect("sync bridge"));
    (engine, sync)
}

pub fn percentile_nearest_rank(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

pub fn stats_from_runs(outcome: &SearchBatchOutcome) -> Value {
    let mut latencies: Vec<u64> = outcome.runs.iter().map(|r| r.elapsed_ms).collect();
    latencies.sort_unstable();
    let p50 = percentile_nearest_rank(&latencies, 50.0);
    let p95 = percentile_nearest_rank(&latencies, 95.0);
    json!({
        "sources": outcome.runs.len(),
        "items": outcome.items.len(),
        "failures": outcome.failures.len(),
        "batches": outcome.batches,
        "wall_ms": outcome.elapsed_ms,
        "source_elapsed_ms_sorted": latencies,
        "p50_ms": p50,
        "p95_ms": p95,
        "max_ms": latencies.last().copied().unwrap_or(0),
    })
}

pub fn run_search(
    _engine: &SourceEngine,
    sync: &SyncSource,
    sources: &[BookSource],
    timeout_ms: u64,
) -> (
    Result<SearchBatchOutcome, xy_reader_model::SourceFailure>,
    u64,
) {
    let ctx = SourceRequestContext::default();
    let opts = SearchBatchOptions {
        page: 1,
        fallback_keys: Vec::new(),
        explore_fallback: false,
        timeout_ms: Some(timeout_ms),
        overall_timeout_ms: None,
    };
    let started = Instant::now();
    let result = sync.search_batch(sources, "测试", opts, &ctx);
    (result, started.elapsed().as_millis() as u64)
}

pub fn rss_kb() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let num = rest.split_whitespace().next()?;
            return num.parse().ok();
        }
    }
    None
}
