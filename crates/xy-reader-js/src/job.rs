//! 单个 JS job 的 host 侧状态与作用域（`put/get`、内容、变量、端口）。

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use xy_reader_model::ports::{
    CookieStore, HttpFetcher, JsEvalRequest, RuleBridge, RuleContentKind, RuleEvalRequest,
    WebPageFetcher,
};
use xy_reader_model::{RuleStage, SourceCancel};

pub const DEFAULT_TIMEOUT_MS: u64 = 3000;
pub const MEMORY_LIMIT_BYTES: usize = 64 * 1024 * 1024;
/// 单次 `java.ajax` 请求上限；实际取 `min(剩余 JS 预算, 该值)`。
pub const AJAX_REQUEST_TIMEOUT_MS: u64 = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentKind {
    Html,
    Json,
}

impl ContentKind {
    pub fn detect(s: &str) -> Self {
        let t = s.trim_start();
        if t.starts_with('{') || t.starts_with('[') {
            Self::Json
        } else {
            Self::Html
        }
    }
    pub fn as_port(self) -> RuleContentKind {
        match self {
            Self::Html => RuleContentKind::Html,
            Self::Json => RuleContentKind::Json,
        }
    }
}

pub struct JobState {
    pub vars: HashMap<String, String>,
    pub cache: HashMap<String, String>,
    pub content: String,
    pub content_kind: ContentKind,
    pub base_url: String,
    pub search_key: String,
    pub page: i64,
    pub source_url: String,
    pub source_name: String,
    pub source_json: Value,
    pub book: Value,
    pub chapter: Value,
    pub headers: Vec<(String, String)>,
    pub logs: Vec<String>,
    pub missing: Vec<String>,
    pub refresh_toc: bool,
    pub webview_calls: Vec<String>,
    pub js_lib: String,
    pub cookie_jar_enabled: bool,
    pub stage: RuleStage,
    pub field: String,
    pub deadline: Instant,
    pub timeout_ms: u64,
    pub cancel: Option<SourceCancel>,
    pub http: Option<std::sync::Arc<dyn HttpFetcher>>,
    pub cookies: Option<std::sync::Arc<dyn CookieStore>>,
    pub rule: Option<std::sync::Arc<dyn RuleBridge>>,
    pub web_page: Option<std::sync::Arc<dyn WebPageFetcher>>,
}

impl JobState {
    pub fn new(
        request: &JsEvalRequest,
        deadline: Instant,
        timeout_ms: u64,
        http: Option<std::sync::Arc<dyn HttpFetcher>>,
        cookies: Option<std::sync::Arc<dyn CookieStore>>,
        rule: Option<std::sync::Arc<dyn RuleBridge>>,
        web_page: Option<std::sync::Arc<dyn WebPageFetcher>>,
    ) -> Self {
        let b = &request.bindings;
        let source = b.get("source").cloned().unwrap_or(Value::Null);
        let source_url = source
            .get("bookSourceUrl")
            .and_then(|v| v.as_str())
            .or_else(|| b.get("source_url").and_then(|v| v.as_str()))
            .unwrap_or("")
            .trim()
            .to_string();
        let source_name = source
            .get("bookSourceName")
            .and_then(|v| v.as_str())
            .or_else(|| b.get("source_name").and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string();
        let cookie_jar_enabled = source
            .get("enabledCookieJar")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let mut headers = parse_headers(source.get("header"));
        if let Some(extra) = b.get("headers").and_then(|v| v.as_object()) {
            for (k, v) in extra {
                if let Some(s) = v.as_str() {
                    headers.retain(|(ek, _)| !ek.eq_ignore_ascii_case(k));
                    headers.push((k.clone(), s.to_string()));
                }
            }
        }
        let mut vars = HashMap::new();
        if let Some(obj) = b.get("variables").and_then(|v| v.as_object()) {
            for (k, v) in obj {
                vars.insert(k.clone(), value_to_string(v));
            }
        }
        let content_kind = match b.get("content_kind").and_then(|v| v.as_str()) {
            Some(v) if v.eq_ignore_ascii_case("json") => ContentKind::Json,
            _ => ContentKind::Html,
        };
        Self {
            vars,
            cache: HashMap::new(),
            content: b
                .get("content")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            content_kind,
            base_url: b
                .get("base_url")
                .and_then(|v| v.as_str())
                .unwrap_or(&source_url)
                .to_string(),
            search_key: b
                .get("search_key")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            page: b.get("page").and_then(|v| v.as_i64()).unwrap_or(1),
            source_url,
            source_name,
            source_json: source,
            book: b.get("book").cloned().unwrap_or(Value::Null),
            chapter: b.get("chapter").cloned().unwrap_or(Value::Null),
            headers,
            logs: Vec::new(),
            missing: Vec::new(),
            refresh_toc: false,
            webview_calls: Vec::new(),
            js_lib: b
                .get("js_lib")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            cookie_jar_enabled,
            stage: request.stage,
            field: request.field.clone(),
            deadline,
            timeout_ms,
            cancel: request.cancel.clone(),
            http,
            cookies,
            rule,
            web_page,
        }
    }

    pub fn note_missing(&mut self, api: &str) {
        if !self.missing.iter().any(|x| x == api) {
            self.missing.push(api.to_string());
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel
            .as_ref()
            .map(|c| c.is_cancelled())
            .unwrap_or(false)
    }

    pub fn remaining_ms(&self) -> u64 {
        self.deadline
            .saturating_duration_since(Instant::now())
            .as_millis() as u64
    }

    /// `java.ajax` 有效超时：`min(剩余 JS 预算, 单请求上限)`。
    pub fn ajax_timeout_ms(&self, single_limit_ms: u64) -> u64 {
        self.remaining_ms().min(single_limit_ms.max(1))
    }

    pub fn resolve_url(&self, base: &str, url: &str) -> String {
        resolve_url(base, url)
    }

    pub fn headers_json(&self) -> Value {
        let mut m = serde_json::Map::new();
        for (k, v) in &self.headers {
            m.insert(k.clone(), Value::String(v.clone()));
        }
        Value::Object(m)
    }

    pub fn rule_request(
        &self,
        rule: &str,
        content: String,
        kind: ContentKind,
        base: String,
    ) -> RuleEvalRequest {
        let vars: BTreeMap<String, String> = self
            .vars
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        RuleEvalRequest {
            rule: rule.to_string(),
            content,
            kind: kind.as_port(),
            base_url: base,
            stage: self.stage,
            field: self.field.clone(),
            source: self.source_json.clone(),
            source_url: self.source_url.clone(),
            source_name: self.source_name.clone(),
            headers: self.headers_json(),
            book: self.book.clone(),
            chapter: self.chapter.clone(),
            search_key: self.search_key.clone(),
            page: self.page,
            js_lib: self.js_lib.clone(),
            vars,
        }
    }
}

pub fn deadline_after(timeout_ms: u64) -> Instant {
    Instant::now() + Duration::from_millis(timeout_ms.max(1))
}

pub fn parse_headers(v: Option<&Value>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    match v {
        Some(Value::String(s)) => {
            let s = s.trim();
            if s.is_empty() {
                return out;
            }
            let parsed = serde_json::from_str::<Value>(s)
                .ok()
                .or_else(|| serde_json::from_str::<Value>(&s.replace('\'', "\"")).ok());
            if let Some(Value::Object(map)) = parsed {
                for (k, v) in map {
                    if let Some(vs) = v.as_str() {
                        out.push((k, vs.to_string()));
                    }
                }
            }
        }
        Some(Value::Object(map)) => {
            for (k, v) in map {
                if let Some(vs) = v.as_str() {
                    out.push((k.clone(), vs.to_string()));
                }
            }
        }
        _ => {}
    }
    out
}

pub fn value_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

pub fn resolve_url(base: &str, url: &str) -> String {
    let url = url.trim();
    if url.is_empty() {
        return base.to_string();
    }
    if let Ok(u) = url::Url::parse(url) {
        return u.to_string();
    }
    if let Ok(b) = url::Url::parse(base) {
        if let Ok(joined) = b.join(url) {
            return joined.to_string();
        }
    }
    url.to_string()
}

pub type JobRef<'a> = &'a Rc<RefCell<JobState>>;

pub fn empty_request_for_tests(stage: RuleStage) -> JsEvalRequest {
    JsEvalRequest::new("", stage, json!({}))
}
