//! 源引擎错误归一化：网络/挑战/限流/规则/取消统一为 `SourceFailure`，不向 UI/库泄漏摘要。

use xy_reader_model::ports::{HttpFailure, HttpFailureKind};
use xy_reader_model::{
    truncate_snippet, RuleError, RuleErrorCause, SearchTimeoutStage, SourceErrorKind, SourceFailure,
};

const MAX_RULE_CHARS: usize = 512;

fn opt_text(value: &str, limit: usize) -> Option<String> {
    let t = value.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.chars().take(limit).collect())
    }
}

/// 去掉 query/fragment 的请求摘要（最多 512 字符）。
pub fn sanitize_request_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_fragment = trimmed.split('#').next().unwrap_or("");
    let without_query = without_fragment
        .split('?')
        .next()
        .unwrap_or(without_fragment);
    opt_text(without_query, 512)
}

pub fn cancelled_failure(stage: &str, source_key: &str, source_name: &str) -> SourceFailure {
    SourceFailure::new(
        SourceErrorKind::Cancelled,
        stage,
        source_key,
        source_name,
        "请求已取消",
    )
    .with_retryable(false)
    .with_timed_out(false)
}

pub fn timeout_failure(
    stage: &str,
    source_key: &str,
    source_name: &str,
    timeout_ms: u64,
) -> SourceFailure {
    SourceFailure::new(
        SourceErrorKind::Timeout,
        stage,
        source_key,
        source_name,
        format!("请求超时（{timeout_ms}ms）"),
    )
    .with_retryable(true)
    .with_timed_out(true)
}

pub fn network_status_failure(
    stage: &str,
    source_key: &str,
    source_name: &str,
    url: &str,
    status: u16,
) -> SourceFailure {
    SourceFailure::new(
        SourceErrorKind::Network,
        stage,
        source_key,
        source_name,
        format!("HTTP {status}"),
    )
    .with_request(sanitize_request_url(url))
    .with_retryable(true)
    .with_timed_out(matches!(status, 408 | 504))
}

/// 单次 `HttpFetcher::fetch` 失败 → `SourceFailure`；403/503（Challenge）与 429（RateLimited）
/// 保持独立分类，不降级为普通 Network。
pub fn map_http_failure(
    stage: &str,
    source_key: &str,
    source_name: &str,
    url: &str,
    error: &HttpFailure,
) -> SourceFailure {
    let (kind, retryable) = match error.kind {
        HttpFailureKind::Network => (SourceErrorKind::Network, true),
        HttpFailureKind::Timeout => (SourceErrorKind::Timeout, true),
        HttpFailureKind::Cancelled => (SourceErrorKind::Cancelled, false),
        HttpFailureKind::Challenge => (SourceErrorKind::Challenge, false),
        HttpFailureKind::RateLimited => (SourceErrorKind::RateLimited, true),
        HttpFailureKind::Unsupported => (SourceErrorKind::Unsupported, false),
    };
    let mut failure =
        SourceFailure::new(kind, stage, source_key, source_name, error.message.clone())
            .with_retryable(retryable)
            .with_timed_out(kind == SourceErrorKind::Timeout);
    if kind == SourceErrorKind::Timeout {
        let lower = error.message.to_ascii_lowercase();
        let timeout_stage =
            if lower.contains("connect_timeout") || lower.contains("connect timeout") {
                SearchTimeoutStage::Connect
            } else {
                SearchTimeoutStage::Call
            };
        failure = failure.with_timeout_stage(Some(timeout_stage));
    }
    if let Some(status) = error.status {
        failure = failure.with_field(Some(format!("http:{status}")));
    }
    failure.with_request(sanitize_request_url(url))
}

/// 规则执行错误 → `SourceFailure`；保留字段/规则/响应摘要（摘要由模型截断到 2048 字符）。
pub fn map_rule_error(
    stage: &str,
    source_key: &str,
    source_name: &str,
    error: &RuleError,
) -> SourceFailure {
    let (kind, retryable) = match error.cause {
        RuleErrorCause::Cancelled => (SourceErrorKind::Cancelled, false),
        RuleErrorCause::Timeout => (SourceErrorKind::Timeout, true),
        RuleErrorCause::Script => (SourceErrorKind::Script, false),
        RuleErrorCause::Unsupported | RuleErrorCause::JsUnavailable => {
            (SourceErrorKind::Unsupported, false)
        }
        RuleErrorCause::Rule | RuleErrorCause::BudgetExceeded => (SourceErrorKind::Rule, false),
    };
    let fragment = opt_text(&error.rule_fragment, MAX_RULE_CHARS);
    let mut failure = SourceFailure::new(
        kind,
        stage,
        source_key,
        source_name,
        truncate_snippet(&error.message),
    )
    .with_field(opt_text(&error.field, MAX_RULE_CHARS))
    .with_rule(fragment.clone())
    .with_rule_fragment(fragment)
    .with_response_snippet(opt_text(&error.response_snippet, 2048))
    .with_retryable(retryable)
    .with_timed_out(kind == SourceErrorKind::Timeout);
    if error.cause == RuleErrorCause::Timeout {
        let lower = error.message.to_ascii_lowercase();
        let timeout_stage = if lower.contains("webview")
            || lower.contains("browser")
            || error.message.contains("浏览器")
        {
            SearchTimeoutStage::Webview
        } else {
            SearchTimeoutStage::Js
        };
        failure = failure.with_timeout_stage(Some(timeout_stage));
    }
    failure
}
