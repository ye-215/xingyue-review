#![allow(dead_code)]
//! E5 `xy-reader-source` 集成测试公共夹具与模拟网络端口。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::json;
use xy_reader_model::ports::{
    BoxFuture, HttpFailure, HttpFailureKind, HttpFetcher, JsHttpRequest, JsHttpResponse,
    MemorySourceCache, SourceCache,
};
use xy_reader_model::{BookSource, BookSourceType, SourceCancel};
use xy_reader_source::*;

#[derive(Clone)]
pub struct MockFetcher {
    handler: Arc<dyn Fn(&JsHttpRequest) -> Result<JsHttpResponse, HttpFailure> + Send + Sync>,
    requests: Arc<Mutex<Vec<JsHttpRequest>>>,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
}

impl MockFetcher {
    pub fn new(
        handler: impl Fn(&JsHttpRequest) -> Result<JsHttpResponse, HttpFailure> + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            handler: Arc::new(handler),
            requests: Arc::new(Mutex::new(Vec::new())),
            active: Arc::new(AtomicUsize::new(0)),
            peak: Arc::new(AtomicUsize::new(0)),
        })
    }
    pub fn request_count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
    pub fn last_request(&self) -> Option<JsHttpRequest> {
        self.requests.lock().unwrap().last().cloned()
    }
    pub fn peak(&self) -> usize {
        self.peak.load(Ordering::SeqCst)
    }
}

impl HttpFetcher for MockFetcher {
    /// 测试用模拟端口：与真实 `NetHttpFetcher` 一样把阻塞的模拟 sleep 交给阻塞任务池，
    /// 避免同步 handler 占住 async runtime worker，导致取消/软截止无法及时响应。
    fn fetch_async<'a>(
        &'a self,
        request: &'a JsHttpRequest,
        cancel: &'a SourceCancel,
    ) -> BoxFuture<'a, Result<JsHttpResponse, HttpFailure>> {
        let handler = self.handler.clone();
        let requests = self.requests.clone();
        let active = self.active.clone();
        let peak = self.peak.clone();
        let request = request.clone();
        let _ = cancel;
        Box::pin(async move {
            let url_for_handler = request.clone();
            tokio::task::spawn_blocking(move || {
                let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(now, Ordering::SeqCst);
                requests.lock().unwrap().push(url_for_handler.clone());
                let out = handler(&url_for_handler);
                active.fetch_sub(1, Ordering::SeqCst);
                out
            })
            .await
            .map_err(|_| HttpFailure::new(HttpFailureKind::Network, "mock blocking task failed"))?
        })
    }

    fn fetch(
        &self,
        request: &JsHttpRequest,
        _cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        let now = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(now, Ordering::SeqCst);
        self.requests.lock().unwrap().push(request.clone());
        let out = (self.handler)(request);
        self.active.fetch_sub(1, Ordering::SeqCst);
        out
    }
}

pub fn response(text: &str) -> JsHttpResponse {
    JsHttpResponse {
        status: 200,
        final_url: "http://mock.local/final".into(),
        text: text.to_string(),
        headers: vec![],
        content_type: "text/html; charset=utf-8".into(),
    }
}

pub fn source(name: &str, base: &str) -> BookSource {
    BookSource {
        id: String::new(),
        source_url: base.to_string(),
        name: name.to_string(),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: false,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: 0,
        book_url_pattern: String::new(),
        explore_url: String::new(),
        search_url: format!("{base}/s?q={{{{key}}}}&page={{{{page}}}}"),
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
        rule_book_info_json: Some(
            json!({
                "name": "class.title@text",
                "author": "class.author@text",
                "intro": "class.intro@text",
                "tocUrl": "class.toc@href"
            })
            .to_string(),
        ),
        rule_toc_json: Some(
            json!({
                "chapterList": "class.chapter",
                "chapterName": "tag.a@text",
                "chapterUrl": "tag.a@href"
            })
            .to_string(),
        ),
        rule_content_json: Some(
            json!({
                "title": "class.ctitle@text",
                "content": "class.content@html"
            })
            .to_string(),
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

pub fn long_para(prefix: &str) -> String {
    format!(
        "{prefix}，晨雾散尽，少年推开木门，远远望见山道尽头的灯火与长街。这一段正文用于验证源引擎五段管线的清洗与有效字数校验，长度必须足够通过最小五十个有效字符的阈值。"
    )
}

pub fn roundtrip_mock() -> Arc<MockFetcher> {
    MockFetcher::new(|req| {
        let url = req.url.as_str();
        if url.contains("/s?") {
            Ok(response(
                r#"<html><body><div class="book"><a href="/book/1"><h3 class="name">剑来</h3></a><span class="author">烽火戏诸侯</span></div></body></html>"#,
            ))
        } else if url.ends_with("/book/1") {
            Ok(response(
                r#"<html><body><h1 class="title">剑来</h1><span class="author">烽火戏诸侯</span><span class="intro">大千世界，无奇不有。</span><a class="toc" href="/toc/1">目录</a></body></html>"#,
            ))
        } else if url.ends_with("/toc/1") {
            Ok(response(
                r#"<html><body><div class="chapter"><a href="/c/1">第一章 惊蛰</a></div><div class="chapter"><a href="/c/2">第二章 开门</a></div></body></html>"#,
            ))
        } else if url.ends_with("/c/1") {
            Ok(response(&format!(
                r#"<html><body><div class="ctitle">第一章 惊蛰</div><div class="content"><p>{}</p><p>广告位</p></div></body></html>"#,
                long_para("第一章 惊蛰")
            )))
        } else if url.ends_with("/c/2") {
            Ok(response(&format!(
                r#"<html><body><div class="ctitle">第二章 开门</div><div class="content"><p>{}</p></div></body></html>"#,
                long_para("第二章 开门")
            )))
        } else {
            Ok(JsHttpResponse {
                status: 404,
                final_url: url.to_string(),
                text: "not found".into(),
                headers: vec![],
                content_type: String::new(),
            })
        }
    })
}

pub fn engine_with(
    mock: Arc<MockFetcher>,
    config: EngineConfig,
    js: Option<Arc<dyn xy_reader_model::JsEvaluator>>,
) -> Arc<SourceEngine> {
    let cache: Arc<dyn SourceCache> = Arc::new(MemorySourceCache::new());
    SourceEngine::new(config, mock, js, Some(cache))
}
