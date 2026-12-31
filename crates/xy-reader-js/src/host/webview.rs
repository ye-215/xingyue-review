//! `java.webView*` / `startBrowser*` 页面执行（XY-ADR-0021）：仅通过 `WebPageFetcher` 端口；
//! `getVerificationCode`/`openUrl` 与 `sourceRegex` 属 W2/后置，显式不支持。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use serde_json::Value;
use xy_reader_model::ports::{WebPageError, WebPageFetcher, WebPageRequest};
use xy_reader_model::SourceCancel;

use super::args::arg_str;
use crate::job::JobState;

const WEB_TIMEOUT_MS: u64 = 10_000;

pub(super) fn run(
    env: &Rc<RefCell<JobState>>,
    name: &str,
    args: &[Value],
) -> Result<Value, String> {
    let a0 = arg_str(args, 0);
    env.borrow_mut().webview_calls.push(format!("{name}({a0})"));
    match name {
        "webview_verification_code" => {
            env.borrow_mut().note_missing("java.getVerificationCode");
            Err("unsupported_api: java.getVerificationCode".into())
        }
        "webview_open_url" => {
            env.borrow_mut().note_missing("java.openUrl");
            Err("unsupported_api: java.openUrl".into())
        }
        "webview_start_browser" | "webview_start_browser_await" => {
            let (html, url, script) = page_args(args, true);
            let page = fetch(env, &url, &html, "", 0)?;
            if !script.is_empty() {
                let _ = script;
            }
            Ok(Value::String(page.0))
        }
        "webview_load" | "webview_get_source" | "webview_get_override_url" => {
            let (html, url, script) = page_args(args, false);
            if name == "webview_get_source" {
                let source_regex = arg_str(args, 3);
                if !source_regex.trim().is_empty() {
                    env.borrow_mut()
                        .note_missing("java.webViewGetSource.sourceRegex");
                    return Err("webview_source_regex_unsupported".into());
                }
            }
            let (body, final_url, script_result) = fetch(env, &url, &html, &script, timeout(env))?;
            match name {
                "webview_get_override_url" => {
                    let regex = arg_str(args, 3);
                    let _ = regex;
                    Ok(Value::String(final_url))
                }
                "webview_get_source" => Ok(Value::String(
                    script_result
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or(body),
                )),
                _ => Ok(Value::String(
                    script_result
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or(body),
                )),
            }
        }
        _ => Err(format!("unknown_host_api: {name}")),
    }
}

fn timeout(env: &Rc<RefCell<JobState>>) -> u64 {
    let state = env.borrow();
    let remaining = state
        .deadline
        .saturating_duration_since(Instant::now())
        .as_millis() as u64;
    remaining
        .min(state.timeout_ms.max(1))
        .min(WEB_TIMEOUT_MS)
        .max(1)
}

/// 兼容两种调用约定：Legado 3 参 `(html, url, js)`，以及旧预置/语料中的 `(url, js)` 或 `(html)`。
/// `force_first_is_url` 用于 `startBrowser(url, title)`，首参固定按 URL 解释。
fn page_args(args: &[Value], force_first_is_url: bool) -> (String, String, String) {
    let a0 = arg_str(args, 0);
    let a1 = arg_str(args, 1);
    let a2 = arg_str(args, 2);
    if force_first_is_url {
        return (String::new(), a0, trim_null(a1));
    }
    if a0.starts_with("http://") || a0.starts_with("https://") {
        // 兼容 `webView(url)` / `webView(url, js)`（新预置固定传 3 参，此时 js 在第三位）。
        let script = if !trim_null(a1.clone()).is_empty() && args.len() == 2 {
            trim_null(a1)
        } else {
            trim_null(a2)
        };
        return (String::new(), a0, script);
    }
    if args.len() >= 3 {
        (a0, a1, a2)
    } else if args.len() == 2 {
        (a0, a1, String::new())
    } else {
        (a0, String::new(), String::new())
    }
}

fn trim_null(value: String) -> String {
    if value == "null" {
        String::new()
    } else {
        value
    }
}

fn fetch(
    env: &Rc<RefCell<JobState>>,
    url: &str,
    html: &str,
    script: &str,
    _hint_ms: u64,
) -> Result<(String, String, Option<String>), String> {
    let (port, cancel) = {
        let state = env.borrow();
        (
            state.web_page.clone(),
            state.cancel.clone().unwrap_or_default(),
        )
    };
    let Some(port) = port else {
        return Err(
            "webview_unavailable: 未注入 WebView 页面执行端口（仅 Windows 可选组件支持）".into(),
        );
    };
    if cancel.is_cancelled() {
        return Err("cancelled".into());
    }
    let effective = timeout(env);
    let wait_ms = effective.saturating_sub(500).clamp(500, WEB_TIMEOUT_MS);
    let request = WebPageRequest {
        url: url.trim().to_string(),
        html: html.trim().to_string(),
        wait_ms,
        script: script.trim().to_string(),
    };
    call_port(port.as_ref(), &request, &cancel)
}

fn call_port(
    port: &dyn WebPageFetcher,
    request: &WebPageRequest,
    cancel: &SourceCancel,
) -> Result<(String, String, Option<String>), String> {
    match port.fetch_page(request, cancel) {
        Ok(page) => Ok((page.body, page.final_url, page.script_result)),
        Err(WebPageError::Cancelled) => Err("cancelled".into()),
        Err(WebPageError::Timeout) => Err("webview_timeout".into()),
        Err(WebPageError::TooLarge) => Err("webview_page_too_large".into()),
        Err(WebPageError::Unsupported(r)) | Err(WebPageError::Unavailable(r)) => Err(r),
        Err(WebPageError::Protocol(r)) | Err(WebPageError::Failed(r)) => Err(r),
    }
}
