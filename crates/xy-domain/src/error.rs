use serde::{Deserialize, Serialize};
use std::fmt;

use crate::model::SourcePhase;

/// 响应摘要上限：与 S2 诊断口径一致（2048 字符，按字符边界截断）。
pub const RESPONSE_SNIPPET_LIMIT: usize = 2048;
/// `xy-js` 规则钩子把脚本失败包装为 `String` 错误返回给 `xy-rule` 时使用的前缀；
/// `XyError::rule` 识别该前缀后转成结构化 `XyError::Script`，避免 JS 异常被误归类为 Rule。
pub const JS_SCRIPT_ERROR_PREFIX: &str = "\u{1}xy-js-script\u{1}";

/// 统一错误模型（XY-SPEC-003 §3）；可序列化，跨 FFI 只传 JSON。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum XyError {
    #[error("network error: {message} ({url}, status={status:?})")]
    Network {
        status: Option<u16>,
        url: String,
        message: String,
        retryable: bool,
    },
    #[error("rule error at {stage:?}.{field}: {message}")]
    Rule {
        stage: SourcePhase,
        field: String,
        rule: String,
        message: String,
        response_snippet: String,
    },
    #[error("script error at {phase:?}: {message}")]
    Script {
        phase: SourcePhase,
        message: String,
        stack: String,
        #[serde(default)]
        rule: String,
        #[serde(default)]
        response_snippet: String,
    },
    #[error("parse error: {message}")]
    Parse { message: String },
    #[error("storage error: {message}")]
    Storage { message: String },
    #[error("platform error: {message}")]
    Platform { message: String },
    #[error("quota error: {message}")]
    Quota { message: String },
    #[error("cancelled")]
    Cancelled,
}

/// 按字符边界截取响应前 N 个字符（默认 2048）。
pub fn truncate_snippet(text: &str) -> String {
    text.chars().take(RESPONSE_SNIPPET_LIMIT).collect()
}

impl XyError {
    pub fn rule(
        stage: SourcePhase,
        field: impl Into<String>,
        rule: impl Into<String>,
        message: impl Into<String>,
        response_body: &str,
    ) -> Self {
        let rule = rule.into();
        let message = message.into();
        if let Some(script_message) = message.strip_prefix(JS_SCRIPT_ERROR_PREFIX) {
            return XyError::script(stage, script_message, "", rule, response_body);
        }
        XyError::Rule {
            stage,
            field: field.into(),
            rule,
            message,
            response_snippet: truncate_snippet(response_body),
        }
    }

    pub fn network(
        url: impl Into<String>,
        status: Option<u16>,
        message: impl Into<String>,
        retryable: bool,
    ) -> Self {
        XyError::Network {
            status,
            url: url.into(),
            message: message.into(),
            retryable,
        }
    }

    pub fn script(
        phase: SourcePhase,
        message: impl Into<String>,
        stack: impl Into<String>,
        rule: impl Into<String>,
        response_body: &str,
    ) -> Self {
        XyError::Script {
            phase,
            message: message.into(),
            stack: stack.into(),
            rule: rule.into(),
            response_snippet: truncate_snippet(response_body),
        }
    }

    pub fn parse(message: impl Into<String>) -> Self {
        XyError::Parse {
            message: message.into(),
        }
    }

    pub fn storage(message: impl Into<String>) -> Self {
        XyError::Storage {
            message: message.into(),
        }
    }

    pub fn platform(message: impl Into<String>) -> Self {
        XyError::Platform {
            message: message.into(),
        }
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self, XyError::Cancelled)
    }

    /// 供 UI / 日志使用的结构化诊断 JSON。
    pub fn to_diagnostic_json(&self) -> String {
        serde_json::to_string(self)
            .unwrap_or_else(|_| format!("{{\"kind\":\"unknown\",\"message\":\"{}\"}}", self))
    }
}

impl fmt::Display for SourcePhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            SourcePhase::Search => "search",
            SourcePhase::Explore => "explore",
            SourcePhase::Detail => "detail",
            SourcePhase::Toc => "toc",
            SourcePhase::Content => "content",
        };
        f.write_str(s)
    }
}
