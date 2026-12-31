//! XY-ADR-0021 WebView 页面执行接入：webView:true / webJs / 缺失端口 / 超时映射。

mod harness;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use xy_reader_model::ports::{
    MemorySourceCache, SourceCache, WebPageError, WebPageFetcher, WebPageRequest, WebPageResponse,
};
use xy_reader_model::{SearchTimeoutStage, SourceCancel};
use xy_reader_source::*;

use harness::*;

struct MockPage {
    requests: Mutex<Vec<WebPageRequest>>,
    calls: AtomicUsize,
    reply: Box<dyn Fn(&WebPageRequest) -> Result<WebPageResponse, WebPageError> + Send + Sync>,
}

impl MockPage {
    fn ok(reply: impl Fn(&WebPageRequest) -> WebPageResponse + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            calls: AtomicUsize::new(0),
            reply: Box::new(move |r| Ok(reply(r))),
        })
    }
}

impl WebPageFetcher for MockPage {
    fn fetch_page(
        &self,
        request: &WebPageRequest,
        cancel: &SourceCancel,
    ) -> Result<WebPageResponse, WebPageError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.requests.lock().unwrap().push(request.clone());
        if cancel.is_cancelled() {
            return Err(WebPageError::Cancelled);
        }
        (self.reply)(request)
    }
}

fn engine_with_page(
    http: Arc<MockFetcher>,
    page: Option<Arc<dyn WebPageFetcher>>,
) -> Arc<SourceEngine> {
    let config = EngineConfig::default();
    let scheduler = SourceScheduler::new(SchedulerConfig::from_engine(&config));
    let gated = scheduler.scheduled_fetcher(http.clone());
    let cache: Arc<dyn SourceCache> = Arc::new(MemorySourceCache::new());
    SourceEngine::with_parts_and_raw_http_web_page(
        config,
        scheduler,
        gated,
        http,
        None,
        Some(cache),
        Arc::new(AppScope::new()),
        page,
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_webview_true_uses_page_port_and_skips_http() {
    let http = MockFetcher::new(|_| {
        Err(xy_reader_model::ports::HttpFailure::new(
            xy_reader_model::ports::HttpFailureKind::Network,
            "http must not be called",
        ))
    });
    let page = MockPage::ok(|req| {
        WebPageResponse {
        final_url: req.url.clone(),
        body: r#"<html><body><div class="book"><a href="/book/1"><h3 class="name">页面渲染结果</h3></a><span class="author">作者</span></div></body></html>"#.into(),
        script_result: None,
        cookies: vec![],
        user_agent: "UA".into(),
    }
    });
    let engine = engine_with_page(http.clone(), Some(page.clone()));
    let mut s = source("渲染源", "http://mock.local");
    s.search_url = r#"http://mock.local/s?q={{key}},{"webView":true}"#.into();
    let outcome = engine
        .search_batch(
            &[s],
            "剑来",
            SearchBatchOptions::default(),
            &SourceCancel::new(),
        )
        .await
        .unwrap();
    assert!(
        outcome.failures.is_empty(),
        "failures={:?}",
        outcome.failures
    );
    assert_eq!(outcome.items[0].name, "页面渲染结果");
    assert_eq!(http.request_count(), 0);
    assert_eq!(page.calls.load(Ordering::SeqCst), 1);
    assert!(page.requests.lock().unwrap()[0].url.contains("q=剑来"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn content_web_js_runs_script_in_page_and_uses_result() {
    let http = MockFetcher::new(|_| {
        Err(xy_reader_model::ports::HttpFailure::new(
            xy_reader_model::ports::HttpFailureKind::Network,
            "http must not be called",
        ))
    });
    let page = MockPage::ok(|req| WebPageResponse {
        final_url: req.url.clone(),
        body: "<html><body>忽略</body></html>".into(),
        script_result: Some(format!(
            r#"<div id="content">{}</div>"#,
            long_para("webJs正文")
        )),
        cookies: vec![],
        user_agent: "UA".into(),
    });
    let engine = engine_with_page(http.clone(), Some(page.clone()));
    let mut s = source("脚本源", "http://mock.local");
    s.rule_content_json = Some(
        json!({
            "title": "class.ctitle@text",
            "content": "id.content@text",
            "webJs": "return document.body.innerHTML"
        })
        .to_string(),
    );
    let entry = engine.compiled_for(&s);
    let content = engine
        .load_content(
            entry,
            "http://mock.local/book/1",
            "第一章",
            "http://mock.local/c/1",
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert!(content.content.contains("webJs正文"), "{}", content.content);
    assert_eq!(http.request_count(), 0);
    let req = &page.requests.lock().unwrap()[0];
    assert_eq!(req.script, "return document.body.innerHTML");
    assert_eq!(req.url, "http://mock.local/c/1");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_page_port_is_explicit_unsupported_without_http_fallback() {
    let http = MockFetcher::new(|_| {
        Err(xy_reader_model::ports::HttpFailure::new(
            xy_reader_model::ports::HttpFailureKind::Network,
            "http must not be called",
        ))
    });
    let engine = engine_with_page(http.clone(), None);
    let mut s = source("无端口源", "http://mock.local");
    s.search_url = r#"http://mock.local/s?q={{key}},{"webView":true}"#.into();
    let outcome = engine
        .search_batch(
            &[s],
            "剑来",
            SearchBatchOptions::default(),
            &SourceCancel::new(),
        )
        .await
        .unwrap();
    assert_eq!(outcome.items.len(), 0);
    assert_eq!(outcome.failures.len(), 1);
    assert!(
        outcome.failures[0].message.contains("webview_unavailable"),
        "{:?}",
        outcome.failures[0]
    );
    assert_eq!(http.request_count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn page_timeout_maps_to_webview_stage() {
    let http = MockFetcher::new(|_| Ok(response("<html></html>")));
    struct SlowPage;
    impl WebPageFetcher for SlowPage {
        fn fetch_page(
            &self,
            _request: &WebPageRequest,
            _cancel: &SourceCancel,
        ) -> Result<WebPageResponse, WebPageError> {
            std::thread::sleep(Duration::from_millis(600));
            Err(WebPageError::Timeout)
        }
    }
    let engine = engine_with_page(http, Some(Arc::new(SlowPage)));
    let mut s = source("超时源", "http://mock.local");
    s.extra_json = Some(json!({"x":1}).to_string());
    let entry = engine.compiled_for(&s);
    let err = engine
        .load_content(
            entry,
            "http://mock.local/book/1",
            "第一章",
            r#"http://mock.local/c/1,{"webView":true}"#,
            &SourceCancel::new(),
            250,
        )
        .await
        .unwrap_err();
    assert_eq!(err.kind, xy_reader_model::SourceErrorKind::Timeout);
    assert_eq!(err.timeout_stage, Some(SearchTimeoutStage::Webview));
}
