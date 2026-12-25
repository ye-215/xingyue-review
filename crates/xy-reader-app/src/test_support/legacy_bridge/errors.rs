//! 旧 `XyError`/取消令牌与 Core `SourceFailure`/`SourceRequestContext` 的桥接。
//!
//! 只在本模块内处理旧错误类型；结构化结果可安全返回 Core/Data/Feature。

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use xy_domain::{CancelToken, SourcePhase, XyError};
use xy_reader_model::{
    truncate_snippet, ReadingError, SourceErrorKind, SourceFailure, SourceRequestContext,
    MAX_SOURCE_SNIPPET_CHARS,
};
use xy_reader_store::DataError;

/// 旧引擎默认单源超时（与 `xy_source::DEFAULT_SEARCH_SOURCE_TIMEOUT` 对齐）。
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
/// 请求 URL 摘要最多保留字符数。
const MAX_REQUEST_URL_CHARS: usize = 512;
/// 规则文本摘要最多保留字符数。
const MAX_RULE_TEXT_CHARS: usize = 512;

/// 把 Core 取消句柄映射为旧 `CancelToken`：注册回调同步置位，无需轮询线程。
pub(crate) fn legacy_cancel(ctx: &SourceRequestContext) -> CancelToken {
    let token = CancelToken::new();
    let token_for_listener = token.clone();
    ctx.cancel
        .on_cancel(Box::new(move || token_for_listener.cancel()));
    token
}

pub(crate) fn effective_timeout_ms(requested: u64, default_timeout_ms: u64) -> u64 {
    if requested > 0 {
        requested
    } else if default_timeout_ms > 0 {
        default_timeout_ms
    } else {
        DEFAULT_TIMEOUT_MS
    }
}

/// 脱敏请求 URL：去掉 query/fragment，按字符截断；空串返回 `None`。
pub(crate) fn sanitize_request_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_fragment = trimmed.split('#').next().unwrap_or("");
    let without_query = without_fragment.split('?').next().unwrap_or("");
    let base = if without_query.is_empty() {
        without_fragment
    } else {
        without_query
    };
    Some(base.chars().take(MAX_REQUEST_URL_CHARS).collect())
}

fn opt_truncated(value: &str, limit: usize) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.chars().take(limit).collect())
    }
}

fn opt_snippet(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(truncate_snippet(trimmed))
    }
}

fn is_timeout_message(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("timeout")
        || lower.contains("timed out")
        || lower.contains("time out")
        || message.contains("超时")
}

fn phase_stage(phase: SourcePhase) -> &'static str {
    match phase {
        SourcePhase::Search => "search",
        SourcePhase::Explore => "explore",
        SourcePhase::Detail => "detail",
        SourcePhase::Toc => "toc",
        SourcePhase::Content => "content",
    }
}

/// 将旧错误映射为结构化 `SourceFailure`。
///
/// `forced_timeout` 用于 `search_batch` 报告中 `timed_out == true` 但底层错误为
/// `XyError::Network { message: "source_timeout_..." }` 的情况。
pub(crate) fn map_xy_error(
    error: &XyError,
    source_key: &str,
    source_name: &str,
    fallback_stage: &str,
    forced_timeout: bool,
) -> SourceFailure {
    match error {
        XyError::Network {
            status,
            url,
            message,
            retryable,
        } => {
            let status_timeout = matches!(status, Some(408) | Some(504));
            let timed_out = forced_timeout || status_timeout || is_timeout_message(message);
            let kind = if timed_out {
                SourceErrorKind::Timeout
            } else {
                SourceErrorKind::Network
            };
            SourceFailure::new(
                kind,
                fallback_stage,
                source_key,
                source_name,
                message.clone(),
            )
            .with_request(sanitize_request_url(url))
            .with_retryable(*retryable || timed_out)
            .with_timed_out(timed_out)
        }
        XyError::Rule {
            stage,
            field,
            rule,
            message,
            response_snippet,
        } => SourceFailure::new(
            SourceErrorKind::Rule,
            phase_stage(*stage),
            source_key,
            source_name,
            message.clone(),
        )
        .with_field(opt_truncated(field, MAX_RULE_TEXT_CHARS))
        .with_rule(opt_truncated(rule, MAX_RULE_TEXT_CHARS))
        .with_response_snippet(opt_snippet(response_snippet))
        .with_retryable(false)
        .with_timed_out(false),
        XyError::Script {
            phase,
            message,
            stack,
            rule,
            response_snippet,
        } => {
            let message = if stack.trim().is_empty() {
                message.clone()
            } else {
                format!(
                    "{}（{}）",
                    message,
                    stack
                        .chars()
                        .take(MAX_SOURCE_SNIPPET_CHARS)
                        .collect::<String>()
                )
            };
            SourceFailure::new(
                SourceErrorKind::Script,
                phase_stage(*phase),
                source_key,
                source_name,
                truncate_snippet(&message),
            )
            .with_rule(opt_truncated(rule, MAX_RULE_TEXT_CHARS))
            .with_response_snippet(opt_snippet(response_snippet))
            .with_retryable(false)
            .with_timed_out(false)
        }
        XyError::Parse { message } => SourceFailure::new(
            SourceErrorKind::Parse,
            fallback_stage,
            source_key,
            source_name,
            message.clone(),
        )
        .with_retryable(false)
        .with_timed_out(false),
        XyError::Storage { message } | XyError::Platform { message } => SourceFailure::new(
            SourceErrorKind::Platform,
            fallback_stage,
            source_key,
            source_name,
            message.clone(),
        )
        .with_retryable(matches!(error, XyError::Platform { .. }))
        .with_timed_out(false),
        XyError::Quota { message } => SourceFailure::new(
            SourceErrorKind::Platform,
            fallback_stage,
            source_key,
            source_name,
            message.clone(),
        )
        .with_field(Some("quota".to_string()))
        .with_retryable(false)
        .with_timed_out(false),
        XyError::Cancelled => SourceFailure::new(
            SourceErrorKind::Cancelled,
            fallback_stage,
            source_key,
            source_name,
            "请求已取消",
        )
        .with_retryable(false)
        .with_timed_out(false),
    }
}

pub(crate) fn timeout_failure(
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

pub(crate) fn cancelled_failure(stage: &str, source_key: &str, source_name: &str) -> SourceFailure {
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

/// 端口直连调用（详情/目录/正文）错误映射：`Storage` 保留为存储错误，其余保持结构化源失败。
pub(crate) fn to_reading_error(
    error: XyError,
    source_key: &str,
    source_name: &str,
    stage: &str,
) -> ReadingError {
    match error {
        XyError::Storage { message } => ReadingError::Storage(message),
        other => ReadingError::SourceFailed {
            failure: map_xy_error(&other, source_key, source_name, stage, false),
        },
    }
}

/// 正文适配器错误映射：`Storage` 保留存储错误，其余为 `DataError::SourceFailure`。
pub(crate) fn to_data_error(
    error: XyError,
    source_key: &str,
    source_name: &str,
    stage: &str,
) -> DataError {
    match error {
        XyError::Storage { message } => DataError::Storage(message),
        other => {
            DataError::SourceFailure(map_xy_error(&other, source_key, source_name, stage, false))
        }
    }
}

/// 单次调用在受控工作线程中执行，支持父取消与超时（旧引擎同步阻塞，不占调用线程等待超时）。
pub(crate) enum CallFailure {
    Cancelled,
    Timeout { timeout_ms: u64 },
    Xy(XyError),
}

pub(crate) fn call_with_timeout<T, F>(
    ctx: &SourceRequestContext,
    default_timeout_ms: u64,
    task: F,
) -> Result<T, CallFailure>
where
    T: Send + 'static,
    F: FnOnce(CancelToken) -> Result<T, XyError> + Send + 'static,
{
    if ctx.cancel.is_cancelled() {
        return Err(CallFailure::Cancelled);
    }
    let timeout_ms = effective_timeout_ms(ctx.timeout_ms, default_timeout_ms);
    let parent = legacy_cancel(ctx);
    let task_token = parent.child();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(task(task_token));
    });
    let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(1));
    loop {
        if ctx.cancel.is_cancelled() {
            parent.cancel();
            return Err(CallFailure::Cancelled);
        }
        let now = Instant::now();
        if now >= deadline {
            parent.cancel();
            return Err(CallFailure::Timeout { timeout_ms });
        }
        let wait = (deadline - now).min(Duration::from_millis(20));
        match rx.recv_timeout(wait) {
            Ok(Ok(value)) => return Ok(value),
            Ok(Err(error)) => {
                // 外层取消/超时优先：取消令牌会同时中断内部 JS（返回 Script）；此时应按 Cancelled/Timeout 归类。
                if ctx.cancel.is_cancelled() {
                    parent.cancel();
                    return Err(CallFailure::Cancelled);
                }
                if Instant::now() >= deadline {
                    parent.cancel();
                    return Err(CallFailure::Timeout { timeout_ms });
                }
                if matches!(error, XyError::Cancelled) && ctx.cancel.is_cancelled() {
                    return Err(CallFailure::Cancelled);
                }
                return Err(CallFailure::Xy(error));
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => {
                return Err(CallFailure::Xy(XyError::platform("源执行线程异常退出")))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    #[test]
    fn maps_rule_and_script_and_network_with_context_and_bounds() {
        let rule = XyError::Rule {
            stage: SourcePhase::Toc,
            field: "chapterList".into(),
            rule: "r".repeat(1000),
            message: "目录为空".into(),
            response_snippet: "x".repeat(3000),
        };
        let failure = map_xy_error(&rule, "https://example.test", "示例源", "toc", false);
        assert_eq!(failure.kind, SourceErrorKind::Rule);
        assert_eq!(failure.stage, "toc");
        assert_eq!(failure.field.as_deref(), Some("chapterList"));
        assert_eq!(
            failure.rule.as_ref().unwrap().chars().count(),
            MAX_RULE_TEXT_CHARS
        );
        assert_eq!(
            failure.response_snippet.as_ref().unwrap().chars().count(),
            MAX_SOURCE_SNIPPET_CHARS
        );
        assert!(!failure.retryable);

        let script = XyError::Script {
            phase: SourcePhase::Search,
            message: "boom".into(),
            stack: "line 1".into(),
            rule: "@js:".into(),
            response_snippet: "body".into(),
        };
        let failure = map_xy_error(&script, "k", "n", "search", false);
        assert_eq!(failure.kind, SourceErrorKind::Script);
        assert!(failure.message.contains("boom") && failure.message.contains("line 1"));

        let network = XyError::network(
            "https://example.test/path?token=secret#frag",
            Some(500),
            "500",
            true,
        );
        let failure = map_xy_error(&network, "k", "n", "search", false);
        assert_eq!(failure.kind, SourceErrorKind::Network);
        assert_eq!(
            failure.request.as_deref(),
            Some("https://example.test/path")
        );
        assert!(failure.retryable);
        assert!(!failure.timed_out);

        let timeout = XyError::network("https://example.test/s", None, "source_timeout_20ms", true);
        let failure = map_xy_error(&timeout, "k", "n", "search", true);
        assert_eq!(failure.kind, SourceErrorKind::Timeout);
        assert!(failure.timed_out);
    }

    #[test]
    fn cancel_listener_sets_legacy_token_synchronously() {
        let ctx = SourceRequestContext::default();
        let token = legacy_cancel(&ctx);
        assert!(!token.is_cancelled());
        ctx.cancel.cancel();
        assert!(token.is_cancelled());
    }

    #[test]
    fn call_with_timeout_reports_timeout_and_cancelled() {
        let ctx = SourceRequestContext::new(25);
        let started = Instant::now();
        let timed = call_with_timeout(&ctx, DEFAULT_TIMEOUT_MS, |_token| {
            thread::sleep(Duration::from_millis(150));
            Ok::<_, XyError>(())
        });
        assert!(matches!(
            timed,
            Err(CallFailure::Timeout { timeout_ms: 25 })
        ));
        assert!(started.elapsed() < Duration::from_millis(120));

        let ctx = SourceRequestContext::default();
        let cancel = ctx.cancel.clone();
        let flag = Arc::new(AtomicBool::new(false));
        let flag_for_task = flag.clone();
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(20));
            cancel.cancel();
        });
        let task_flag = flag_for_task.clone();
        let cancelled = call_with_timeout(&ctx, DEFAULT_TIMEOUT_MS, move |_token| {
            task_flag.store(true, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(100));
            Ok::<_, XyError>(())
        });
        handle.join().unwrap();
        assert!(matches!(cancelled, Err(CallFailure::Cancelled)));
    }
}
