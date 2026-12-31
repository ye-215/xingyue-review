use std::fmt;

use serde::{Deserialize, Serialize};

use crate::search::{BookSearchResult, SearchTimeoutStage};

/// 真实源/规则执行失败的分类（不得出现旧 `XyError`/HTTP 库类型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceErrorKind {
    Network,
    Timeout,
    Parse,
    Rule,
    Script,
    Cancelled,
    Unsupported,
    Platform,
    Challenge,
    RateLimited,
}

impl SourceErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::Parse => "parse",
            Self::Rule => "rule",
            Self::Script => "script",
            Self::Cancelled => "cancelled",
            Self::Unsupported => "unsupported",
            Self::Platform => "platform",
            Self::Challenge => "challenge",
            Self::RateLimited => "rate_limited",
        }
    }
}

impl fmt::Display for SourceErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 诊断摘要最大字符数（`XY-ARCH-010 §4.3`：不得持久化整页正文或超长日志）。
pub const MAX_SOURCE_SNIPPET_CHARS: usize = 2048;

/// 结构化源失败：来源、阶段、字段、规则、请求与截断摘要，用于定位与 UI 降级。
///
/// 不得包含 Cookie、Token 或正文全文；`message` 只放可读摘要，`response_snippet` 只供诊断。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFailure {
    pub kind: SourceErrorKind,
    /// 稳定小写阶段标记：search / explore / detail / toc / content / dictionary 等。
    pub stage: String,
    pub field: Option<String>,
    pub rule: Option<String>,
    pub source_key: String,
    pub source_name: String,
    pub request: Option<String>,
    pub message: String,
    pub retryable: bool,
    pub timed_out: bool,
    pub response_snippet: Option<String>,
    /// 超时/预算耗尽所在阶段；旧 JSON 缺省为 `None`（`XY-ADR-0020 §3.11`）。
    #[serde(default)]
    pub timeout_stage: Option<SearchTimeoutStage>,
    /// 单源从开始到失败的耗时毫秒；旧 JSON 缺省为 `None`。
    #[serde(default)]
    pub elapsed_ms: Option<u64>,
    /// 命中的规则片段（最多 512 字符）；旧 JSON 缺省为 `None`。
    #[serde(default)]
    pub rule_fragment: Option<String>,
}

impl SourceFailure {
    pub fn new(
        kind: SourceErrorKind,
        stage: impl Into<String>,
        source_key: impl Into<String>,
        source_name: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            stage: stage.into(),
            field: None,
            rule: None,
            source_key: source_key.into(),
            source_name: source_name.into(),
            request: None,
            message: message.into(),
            retryable: matches!(
                kind,
                SourceErrorKind::Network
                    | SourceErrorKind::Timeout
                    | SourceErrorKind::Platform
                    | SourceErrorKind::RateLimited
            ),
            timed_out: matches!(kind, SourceErrorKind::Timeout),
            response_snippet: None,
            timeout_stage: None,
            elapsed_ms: None,
            rule_fragment: None,
        }
    }

    pub fn with_field(mut self, field: Option<String>) -> Self {
        self.field = field;
        self
    }

    pub fn with_rule(mut self, rule: Option<String>) -> Self {
        self.rule = rule;
        self
    }

    pub fn with_request(mut self, request: Option<String>) -> Self {
        self.request = request.map(|value| sanitize_request(&value));
        self
    }

    pub fn with_retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }

    pub fn with_timed_out(mut self, timed_out: bool) -> Self {
        self.timed_out = timed_out;
        self
    }

    pub fn with_response_snippet(mut self, snippet: Option<String>) -> Self {
        self.response_snippet = snippet.map(|value| truncate_snippet(&value));
        self
    }

    pub fn with_timeout_stage(mut self, stage: Option<SearchTimeoutStage>) -> Self {
        self.timeout_stage = stage;
        self
    }

    pub fn with_elapsed_ms(mut self, elapsed_ms: Option<u64>) -> Self {
        self.elapsed_ms = elapsed_ms;
        self
    }

    pub fn with_rule_fragment(mut self, fragment: Option<String>) -> Self {
        self.rule_fragment = fragment.map(|value| truncate_rule_fragment(&value));
        self
    }

    /// 面向用户/Toast 的友好文案：只按 `kind` 与来源名提示，不包含阶段、规则、请求或原始响应摘要。
    pub fn user_message(&self) -> String {
        let source = if self.source_name.trim().is_empty() {
            "书源"
        } else {
            self.source_name.trim()
        };
        let reason = match self.kind {
            SourceErrorKind::Network => "网络连接失败",
            SourceErrorKind::Timeout => "请求超时",
            SourceErrorKind::Parse => "页面解析失败",
            SourceErrorKind::Rule => "书源规则未匹配",
            SourceErrorKind::Script => "书源脚本执行失败",
            SourceErrorKind::Cancelled => "请求已取消",
            SourceErrorKind::Unsupported => "暂不支持该类型",
            SourceErrorKind::Platform => "平台能力异常",
            SourceErrorKind::Challenge => {
                "站点要求浏览器验证，当前版本不支持自动验证，请稍后重试或切换书源"
            }
            SourceErrorKind::RateLimited => "请求过于频繁，请稍后再试",
        };
        format!("{source}：{reason}")
    }
}

/// 规则片段上限（与规则错误归一化保持同口径）。
pub const MAX_RULE_FRAGMENT_CHARS: usize = 512;

/// 请求摘要最大字符数（`XY-ARCH-010 §4.3`）。
pub const MAX_REQUEST_FRAGMENT_CHARS: usize = 512;

fn truncate_rule_fragment(raw: &str) -> String {
    raw.chars().take(MAX_RULE_FRAGMENT_CHARS).collect()
}

/// 诊断请求摘要：去掉 query/fragment 与 userinfo，按字符截断到 512，避免凭证落盘/入日志。
fn sanitize_request(raw: &str) -> String {
    let trimmed = raw.trim();
    let no_fragment = trimmed.split('#').next().unwrap_or("");
    let no_query = no_fragment.split('?').next().unwrap_or(no_fragment);
    let redacted = match no_query.find("://") {
        Some(scheme_end) => {
            let rest = &no_query[scheme_end + 3..];
            match rest.find('@') {
                Some(at) => format!("{}://***@{}", &no_query[..scheme_end], &rest[at + 1..]),
                None => no_query.to_string(),
            }
        }
        None => no_query.to_string(),
    };
    redacted.chars().take(MAX_REQUEST_FRAGMENT_CHARS).collect()
}

/// 按字符截断到 `MAX_SOURCE_SNIPPET_CHARS`，避免按字节截断破坏 UTF-8。
pub fn truncate_snippet(raw: &str) -> String {
    if raw.chars().count() <= MAX_SOURCE_SNIPPET_CHARS {
        return raw.to_string();
    }
    raw.chars().take(MAX_SOURCE_SNIPPET_CHARS).collect()
}

impl fmt::Display for SourceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let source = if self.source_name.trim().is_empty() {
            self.source_key.as_str()
        } else {
            self.source_name.as_str()
        };
        write!(f, "{}（{}）：{}", source, self.stage, self.message)
    }
}

/// 流式搜索批次进度：源引擎增量批次经应用层映射为面向 UI/Feature 的通用契约。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchProgressBatch {
    pub items: Vec<BookSearchResult>,
    pub completed_sources: usize,
    pub total_sources: usize,
    pub final_batch: bool,
}

/// 搜索聚合结果：允许部分源成功；`items` 为空且 `failures` 非空表示全部源失败。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchBooksResult {
    pub items: Vec<BookSearchResult>,
    #[serde(default)]
    pub failures: Vec<SourceFailure>,
}

#[cfg(test)]
mod tests;
