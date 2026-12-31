//! JS 宿主桥接端口（XY-ARCH-010/013，E3）：HTTP、Cookie 与规则回调。
//! 实现放 `xy-reader-js` / Host 过渡适配；模型层只定义纯类型与 trait。

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::failure::{RuleError, RuleStage};
use crate::search::SourceCancel;

use super::js_evaluator::BoxFuture;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleContentKind {
    Html,
    Json,
}

/// JS 宿主 `java.getString`/`java.getElements` 回调规则执行器时传入的完整 job 快照。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleEvalRequest {
    pub rule: String,
    pub content: String,
    pub kind: RuleContentKind,
    pub base_url: String,
    pub stage: RuleStage,
    pub field: String,
    pub source: Value,
    pub source_url: String,
    pub source_name: String,
    pub headers: Value,
    pub book: Value,
    pub chapter: Value,
    pub search_key: String,
    pub page: i64,
    pub js_lib: String,
    pub vars: BTreeMap<String, String>,
}

/// 规则列表项（HTML outer 或 JSON 值）；`xy-reader-rule` 的 `Item` 由 Host 桥映射。
#[derive(Debug, Clone, PartialEq)]
pub enum RuleItem {
    Html(String),
    Json(Value),
}

/// JS 宿主回调规则引擎的端口（`java.*` / `Parser.*`）。
pub trait RuleBridge: Send + Sync {
    fn eval_string(&self, request: RuleEvalRequest) -> Result<String, RuleError>;
    fn eval_list(&self, request: RuleEvalRequest) -> Result<Vec<RuleItem>, RuleError>;
}

/// `java.ajax` 一类请求的失败分类（Challenge 不自动重试、不触发交互验证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpFailureKind {
    Network,
    Timeout,
    Cancelled,
    Challenge,
    RateLimited,
    Unsupported,
}

impl HttpFailureKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::Cancelled => "cancelled",
            Self::Challenge => "challenge",
            Self::RateLimited => "rate_limited",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpFailure {
    pub kind: HttpFailureKind,
    pub message: String,
    pub status: Option<u16>,
}

impl HttpFailure {
    pub fn new(kind: HttpFailureKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            status: None,
        }
    }

    pub fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }
}

impl fmt::Display for HttpFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.status {
            Some(s) => write!(f, "{} (status={}): {}", self.kind.as_str(), s, self.message),
            None => write!(f, "{}: {}", self.kind.as_str(), self.message),
        }
    }
}

#[derive(Debug, Clone)]
pub struct JsHttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub timeout_ms: u64,
    pub charset_hint: Option<String>,
    /// 按书源 `enabledCookieJar` 联动；false 时不注入、不回写 Set-Cookie（显式 Cookie 头仍保留）。
    pub enabled_cookie_jar: bool,
}

#[derive(Debug, Clone)]
pub struct JsHttpResponse {
    pub status: u16,
    pub final_url: String,
    pub text: String,
    pub headers: Vec<(String, String)>,
    pub content_type: String,
}

/// 单次请求端口：每个 `java.ajax`/`get`/`post` 只调用一次，不在此层循环重试。
/// E3 由 Host 适配旧 `xy-net`；E4 由 `xy-reader-net` 实现并接入限流/挑战分类。
pub trait HttpFetcher: Send + Sync {
    fn fetch(
        &self,
        request: &JsHttpRequest,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure>;

    /// 异步单次请求端口（`XY-PLAN-032` P6-01 方案 B）：搜索/换源/校验的异步管线直接 await 此方法，
    /// 用异步请求许可替代“占用 OS 阻塞线程等待”。默认实现直接委托同步 `fetch`，仅适合内存/测试实现；
    /// 真实网络适配器（如 `NetHttpFetcher`）必须覆盖，避免在 tokio worker 上阻塞。
    fn fetch_async<'a>(
        &'a self,
        request: &'a JsHttpRequest,
        cancel: &'a SourceCancel,
    ) -> BoxFuture<'a, Result<JsHttpResponse, HttpFailure>> {
        let result = self.fetch(request, cancel);
        Box::pin(async move { result })
    }
}

/// 进程内 Cookie 端口（仅内存，不落盘；与主客户端/JS 共用实现）。
pub trait CookieStore: Send + Sync {
    fn cookie_for(&self, url: &str) -> String;
    fn set_cookie(&self, url: &str, value: &str);
    fn remove_cookie(&self, url: &str);
}
