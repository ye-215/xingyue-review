//! 测试替身：可控 HttpFetcher / CookieStore / RuleBridge 与请求构造辅助。

#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use xy_reader_model::ports::{
    CookieStore, HttpFailure, HttpFetcher, JsEvalRequest, JsHttpRequest, JsHttpResponse,
    RuleBridge, RuleEvalRequest, RuleItem,
};
use xy_reader_model::{RuleError, RuleStage, SourceCancel};

pub type HttpHandler =
    Box<dyn Fn(&JsHttpRequest, &SourceCancel) -> Result<JsHttpResponse, HttpFailure> + Send + Sync>;

pub struct FakeHttp {
    pub calls: Mutex<Vec<JsHttpRequest>>,
    handler: HttpHandler,
}

impl FakeHttp {
    pub fn new(handler: HttpHandler) -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
            handler,
        })
    }
    pub fn calls(&self) -> Vec<JsHttpRequest> {
        self.calls.lock().unwrap().clone()
    }
}

impl HttpFetcher for FakeHttp {
    fn fetch(
        &self,
        request: &JsHttpRequest,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        self.calls.lock().unwrap().push(request.clone());
        (self.handler)(request, cancel)
    }
}

#[derive(Default)]
pub struct FakeCookies {
    pub map: Mutex<HashMap<String, String>>,
}

impl CookieStore for FakeCookies {
    fn cookie_for(&self, url: &str) -> String {
        let host = url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
            .unwrap_or_default();
        self.map
            .lock()
            .unwrap()
            .iter()
            .filter(|(k, _)| {
                *k == &host || host.ends_with(&format!(".{}", k.trim_start_matches('.')))
            })
            .map(|(_, v)| v.clone())
            .collect::<Vec<_>>()
            .join("; ")
    }
    fn set_cookie(&self, url: &str, value: &str) {
        let host = url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
            .unwrap_or_default();
        let first = value.split(';').next().unwrap_or("").trim();
        if let Some((k, v)) = first.split_once('=') {
            let _ = k;
            self.map
                .lock()
                .unwrap()
                .insert(host, format!("{}={}", k.trim(), v.trim()));
        }
    }
    fn remove_cookie(&self, url: &str) {
        let host = url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
            .unwrap_or_default();
        self.map.lock().unwrap().remove(&host);
    }
}

pub struct FakeRuleBridge {
    pub calls: Mutex<Vec<RuleEvalRequest>>,
}

impl FakeRuleBridge {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
        })
    }
    pub fn requests(&self) -> Vec<RuleEvalRequest> {
        self.calls.lock().unwrap().clone()
    }
}

impl RuleBridge for FakeRuleBridge {
    fn eval_string(&self, request: RuleEvalRequest) -> Result<String, RuleError> {
        let vars = request.vars.get("k").cloned().unwrap_or_default();
        self.calls.lock().unwrap().push(request.clone());
        Ok(format!(
            "rule={}|vars={}|base={}|kind={:?}|content={}",
            request.rule, vars, request.base_url, request.kind, request.content
        ))
    }
    fn eval_list(&self, request: RuleEvalRequest) -> Result<Vec<RuleItem>, RuleError> {
        self.calls.lock().unwrap().push(request.clone());
        Ok(vec![
            RuleItem::Html("<p>a <b>b</b></p>".into()),
            RuleItem::Json(json!({"x": 1})),
        ])
    }
}

pub fn request(script: &str, bindings: Value) -> JsEvalRequest {
    let mut req = JsEvalRequest::new(script, RuleStage::Content, bindings);
    req.field = "content".into();
    req
}

pub fn simple(script: &str) -> JsEvalRequest {
    request(
        script,
        json!({
            "content": "<html><body><p>hello</p></body></html>",
            "content_kind": "html",
            "base_url": "https://example.test/book/1",
            "source_url": "https://example.test",
            "source_name": "测试源",
            "variables": {},
            "result": null,
            "page": 2,
            "search_key": "k",
            "book": {"name": "书"},
            "chapter": {"title": "章"},
        }),
    )
}
