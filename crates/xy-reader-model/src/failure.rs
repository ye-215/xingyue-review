//! 规则诊断与运行期规则错误（XY-SPEC-005 v0.2 §3.2/§5）。
//! 编译期诊断（`RuleDiagnostic`）带字段、规则片段与字节 Span；运行期错误（`RuleError`）
//! 映射到 `XY-SPEC-003 v1.5` 的 `SourceFailure`（由调用方完成映射，本层不做 I/O）。

use serde::{Deserialize, Serialize};
use std::fmt;

/// 规则五个执行阶段（与 `SourcePhase` 同构，模型层不依赖旧 xy-domain）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleStage {
    Search,
    Explore,
    Detail,
    Toc,
    Content,
}

impl RuleStage {
    pub fn as_str(self) -> &'static str {
        match self {
            RuleStage::Search => "search",
            RuleStage::Explore => "explore",
            RuleStage::Detail => "detail",
            RuleStage::Toc => "toc",
            RuleStage::Content => "content",
        }
    }
}

/// 规则片段内的字节区间（`[start, end)`，相对传入的规则字符串）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RuleSpan {
    pub start: usize,
    pub end: usize,
}

impl RuleSpan {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
}

/// 编译/静态校验诊断；`code` 为稳定错误码（如 `unclosed_quote`、`regex_unsupported`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleDiagnostic {
    pub code: String,
    pub message: String,
    pub field: String,
    pub fragment: String,
    pub span: RuleSpan,
    pub severity: DiagnosticSeverity,
}

impl RuleDiagnostic {
    pub fn error(
        code: impl Into<String>,
        message: impl Into<String>,
        field: impl Into<String>,
        fragment: impl Into<String>,
        span: RuleSpan,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            field: field.into(),
            fragment: fragment.into(),
            span,
            severity: DiagnosticSeverity::Error,
        }
    }

    pub fn warning(
        code: impl Into<String>,
        message: impl Into<String>,
        field: impl Into<String>,
        fragment: impl Into<String>,
        span: RuleSpan,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            field: field.into(),
            fragment: fragment.into(),
            span,
            severity: DiagnosticSeverity::Warning,
        }
    }
}

impl fmt::Display for RuleDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}..{}] field={} code={}: {}",
            self.fragment, self.span.start, self.span.end, self.field, self.code, self.message
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleErrorCause {
    Rule,
    Script,
    Timeout,
    Cancelled,
    Unsupported,
    BudgetExceeded,
    JsUnavailable,
}

/// 运行期规则错误；`response_snippet` 只保留响应前部摘要（≤2048 字符）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleError {
    pub stage: RuleStage,
    pub field: String,
    pub rule_fragment: String,
    pub span: Option<RuleSpan>,
    pub response_snippet: String,
    pub cause: RuleErrorCause,
    pub message: String,
}

impl RuleError {
    pub fn new(
        stage: RuleStage,
        field: impl Into<String>,
        rule_fragment: impl Into<String>,
        cause: RuleErrorCause,
        message: impl Into<String>,
        response_snippet: &str,
    ) -> Self {
        Self {
            stage,
            field: field.into(),
            rule_fragment: rule_fragment.into(),
            span: None,
            response_snippet: truncate_response_snippet(response_snippet),
            cause,
            message: message.into(),
        }
    }

    pub fn script(
        stage: RuleStage,
        field: impl Into<String>,
        rule_fragment: impl Into<String>,
        message: impl Into<String>,
        response_snippet: &str,
    ) -> Self {
        Self::new(
            stage,
            field,
            rule_fragment,
            RuleErrorCause::Script,
            message,
            response_snippet,
        )
    }

    pub fn rule(
        stage: RuleStage,
        field: impl Into<String>,
        rule_fragment: impl Into<String>,
        message: impl Into<String>,
        response_snippet: &str,
    ) -> Self {
        Self::new(
            stage,
            field,
            rule_fragment,
            RuleErrorCause::Rule,
            message,
            response_snippet,
        )
    }
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "rule error at stage={} field={} cause={:?}: {} (rule={})",
            self.stage.as_str(),
            self.field,
            self.cause,
            self.message,
            self.rule_fragment
        )
    }
}

impl std::error::Error for RuleError {}

/// 响应摘要按字符截断到 ≤2048（与 `XY-SPEC-003 v1.5` `MAX_SOURCE_SNIPPET_CHARS` 口径一致）。
pub fn truncate_response_snippet(s: &str) -> String {
    const MAX: usize = 2048;
    if s.chars().count() <= MAX {
        return s.to_string();
    }
    s.chars().take(MAX).collect()
}
