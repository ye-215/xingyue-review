//! WebView 页面执行取回（XY-ADR-0021）：仅在 `webView:true` 或 `ruleContent.webJs` 存在时使用；
//! 端口缺失/组件不可用显式 Unsupported，不静默回退 HTTP。

use std::sync::Arc;
use std::time::Duration;

use xy_reader_model::ports::{JsHttpResponse, WebPageError, WebPageRequest};
use xy_reader_model::{SearchTimeoutStage, SourceCancel, SourceErrorKind, SourceFailure};

use crate::cache::CompiledSourceEntry;
use crate::engine::SourceEngine;
use crate::failure::{cancelled_failure, sanitize_request_url, timeout_failure};
use crate::pipeline::request::RequestSpec;

/// 页面执行单页超时上限（与 `XY-ARCH-010 §3.2.2` WebView 10s 一致）。
const WEB_PAGE_MAX_TIMEOUT_MS: u64 = 10_000;

/// 从 `webJs` 编译结果还原页面脚本原文（`compile_source` 包装为 `@js:`）。
pub(crate) fn strip_web_js_prefix(source: &str) -> String {
    let trimmed = source.trim();
    if let Some(rest) = trimmed.strip_prefix("@js:") {
        rest.to_string()
    } else if trimmed.starts_with("<js>") && trimmed.ends_with("</js>") {
        trimmed[4..trimmed.len() - 5].to_string()
    } else {
        trimmed.to_string()
    }
}

impl SourceEngine {
    pub(crate) async fn fetch_web_page(
        &self,
        entry: &Arc<CompiledSourceEntry>,
        stage: &str,
        spec: RequestSpec,
        timeout_ms: u64,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, SourceFailure> {
        if cancel.is_cancelled() {
            return Err(cancelled_failure(
                stage,
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        let Some(port) = self.web_page.clone() else {
            return Err(SourceFailure::new(
                SourceErrorKind::Unsupported,
                stage,
                &entry.source.source_url,
                &entry.source.name,
                "webview_unavailable: 未注入 WebView 页面执行端口（仅 Windows 可选组件支持）",
            )
            .with_request(sanitize_request_url(&spec.url)));
        };
        let effective_ms = timeout_ms.min(WEB_PAGE_MAX_TIMEOUT_MS).max(1);
        let script = spec.web_js.clone().unwrap_or_default();
        let request = WebPageRequest {
            url: spec.url.clone(),
            html: String::new(),
            wait_ms: effective_ms
                .saturating_sub(500)
                .clamp(500, WEB_PAGE_MAX_TIMEOUT_MS),
            script,
        };
        let cancel_inner = cancel.clone();
        let joined = tokio::time::timeout(
            Duration::from_millis(effective_ms),
            tokio::task::spawn_blocking(move || port.fetch_page(&request, &cancel_inner)),
        )
        .await;
        let response = match joined {
            Ok(Ok(Ok(page))) => page,
            Ok(Ok(Err(WebPageError::Cancelled))) => {
                return Err(cancelled_failure(
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                ))
            }
            Ok(Err(_)) => {
                return Err(SourceFailure::new(
                    SourceErrorKind::Network,
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    "webview_task_failed",
                )
                .with_request(sanitize_request_url(&spec.url)));
            }
            Ok(Ok(Err(WebPageError::Timeout))) | Err(_) => {
                return Err(timeout_failure(
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    effective_ms,
                )
                .with_timeout_stage(Some(SearchTimeoutStage::Webview)))
            }
            Ok(Ok(Err(WebPageError::Unsupported(reason))))
            | Ok(Ok(Err(WebPageError::Unavailable(reason)))) => {
                return Err(SourceFailure::new(
                    SourceErrorKind::Unsupported,
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    reason,
                )
                .with_request(sanitize_request_url(&spec.url)));
            }
            Ok(Ok(Err(WebPageError::TooLarge))) => {
                return Err(SourceFailure::new(
                    SourceErrorKind::Parse,
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    "webview_page_too_large",
                )
                .with_request(sanitize_request_url(&spec.url)));
            }
            Ok(Ok(Err(WebPageError::Protocol(reason))))
            | Ok(Ok(Err(WebPageError::Failed(reason)))) => {
                return Err(SourceFailure::new(
                    SourceErrorKind::Network,
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    reason,
                )
                .with_request(sanitize_request_url(&spec.url)));
            }
        };
        if cancel.is_cancelled() {
            return Err(cancelled_failure(
                stage,
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        let text = response
            .script_result
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(response.body);
        if text.trim().is_empty() {
            return Err(SourceFailure::new(
                SourceErrorKind::Parse,
                stage,
                &entry.source.source_url,
                &entry.source.name,
                "WebView 页面内容为空",
            )
            .with_request(sanitize_request_url(&spec.url)));
        }
        Ok(JsHttpResponse {
            status: 200,
            final_url: if response.final_url.trim().is_empty() {
                spec.url
            } else {
                response.final_url
            },
            text,
            headers: vec![],
            content_type: "text/html".into(),
        })
    }
}
