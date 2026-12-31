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
        self.request = request;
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

fn truncate_rule_fragment(raw: &str) -> String {
    raw.chars().take(MAX_RULE_FRAGMENT_CHARS).collect()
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
mod tests {
    use super::*;

    #[test]
    fn truncates_snippet_by_chars_not_bytes() {
        let raw = "剑".repeat(MAX_SOURCE_SNIPPET_CHARS + 5);
        let truncated = truncate_snippet(&raw);
        assert_eq!(truncated.chars().count(), MAX_SOURCE_SNIPPET_CHARS);
        assert!(truncated.chars().all(|ch| ch == '剑'));
    }

    #[test]
    fn failure_defaults_and_display_keep_source_and_stage() {
        let network = SourceFailure::new(
            SourceErrorKind::Network,
            "search",
            "https://example.test",
            "示例源",
            "连接失败",
        );
        assert!(network.retryable);
        assert!(!network.timed_out);
        assert_eq!(network.to_string(), "示例源（search）：连接失败");

        let rule = SourceFailure::new(
            SourceErrorKind::Rule,
            "toc",
            "https://example.test",
            "",
            "目录规则无结果",
        );
        assert!(!rule.retryable);
        assert_eq!(
            rule.to_string(),
            "https://example.test（toc）：目录规则无结果"
        );

        let timeout = SourceFailure::new(
            SourceErrorKind::Timeout,
            "content",
            "https://example.test",
            "示例源",
            "请求超时",
        );
        assert!(timeout.retryable);
        assert!(timeout.timed_out);
    }

    #[test]
    fn legacy_failure_json_defaults_diagnostic_fields() {
        let json = r#"{
            "kind":"timeout","stage":"search","field":null,"rule":null,
            "source_key":"https://example.test","source_name":"示例源",
            "request":null,"message":"请求超时","retryable":true,
            "timed_out":true,"response_snippet":null
        }"#;
        let failure: SourceFailure = serde_json::from_str(json).expect("legacy failure");
        assert_eq!(failure.timeout_stage, None);
        assert_eq!(failure.elapsed_ms, None);
        assert_eq!(failure.rule_fragment, None);
    }

    #[test]
    fn diagnostic_builders_keep_timeout_stage_elapsed_and_truncated_rule_fragment() {
        let long_rule = "规".repeat(MAX_RULE_FRAGMENT_CHARS + 3);
        let failure = SourceFailure::new(
            SourceErrorKind::Timeout,
            "search",
            "https://example.test",
            "示例源",
            "请求超时",
        )
        .with_timeout_stage(Some(SearchTimeoutStage::SourceBudget))
        .with_elapsed_ms(Some(60_000))
        .with_rule_fragment(Some(long_rule));
        assert_eq!(
            failure.timeout_stage,
            Some(SearchTimeoutStage::SourceBudget)
        );
        assert_eq!(failure.elapsed_ms, Some(60_000));
        assert_eq!(
            failure
                .rule_fragment
                .as_deref()
                .map(str::chars)
                .map(|c| c.count()),
            Some(MAX_RULE_FRAGMENT_CHARS)
        );
    }

    #[test]
    fn user_message_is_kind_friendly_and_never_leaks_snippet_or_raw_message() {
        let mut failure = SourceFailure::new(
            SourceErrorKind::Script,
            "content",
            "https://example.test",
            "示例源",
            "TypeError: secret-token=abc",
        )
        .with_response_snippet(Some("<html>SECRET_BODY</html>".into()));
        let text = failure.user_message();
        assert!(text.contains("示例源"));
        assert!(text.contains("书源脚本执行失败"));
        assert!(!text.contains("正文"));
        assert!(!text.contains("SECRET_BODY"));
        assert!(!text.contains("secret-token"));
        failure.kind = SourceErrorKind::Timeout;
        assert!(failure.user_message().contains("请求超时"));
        failure.kind = SourceErrorKind::Network;
        assert!(failure.user_message().contains("网络连接失败"));
    }

    #[test]
    fn challenge_and_rate_limited_have_stable_kinds_retryability_and_friendly_messages() {
        assert_eq!(SourceErrorKind::Challenge.as_str(), "challenge");
        assert_eq!(SourceErrorKind::RateLimited.as_str(), "rate_limited");
        let challenge = SourceFailure::new(
            SourceErrorKind::Challenge,
            "search",
            "https://example.test",
            "示例源",
            "http_challenge: status 403 secret",
        );
        assert!(!challenge.retryable);
        assert!(!challenge.timed_out);
        let text = challenge.user_message();
        assert!(text.contains("示例源"));
        assert!(text.contains("验证"));
        assert!(!text.contains("secret"));
        let limited = SourceFailure::new(
            SourceErrorKind::RateLimited,
            "search",
            "https://example.test",
            "示例源",
            "Retry-After: 3",
        );
        assert!(limited.retryable);
        let text = limited.user_message();
        assert!(text.contains("请求过于频繁"));
        assert!(!text.contains("Retry-After"));
        // 序列化名遵循 snake_case 稳定契约
        assert_eq!(
            serde_json::to_string(&SourceErrorKind::RateLimited).unwrap(),
            "\"rate_limited\""
        );
    }
}
