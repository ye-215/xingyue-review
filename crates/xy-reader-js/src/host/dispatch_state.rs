//! Host API：网络、变量/缓存、Cookie、jsoup（`env` 为单 job 状态）。

use std::rc::Rc;

use serde_json::{json, Value};
use xy_reader_model::ports::{HttpFailureKind, JsHttpRequest};

use super::args::{arg_opt, arg_str, value_to_js_string};
use crate::job::{ContentKind, JobState};

pub const DEFAULT_UA: &str = "Mozilla/5.0 (Linux; Android 12; Pixel 6) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36";

pub struct SimpleResp {
    pub status: u16,
    pub url: String,
    pub text: String,
    pub headers: Vec<(String, String)>,
    pub content_type: String,
}

fn merged_headers(
    env: &Rc<std::cell::RefCell<JobState>>,
    extra: Option<&Value>,
) -> Vec<(String, String)> {
    let mut out = env.borrow().headers.clone();
    if let Some(v) = extra {
        for (k, val) in crate::job::parse_headers(Some(v)) {
            out.retain(|(ek, _)| !ek.eq_ignore_ascii_case(&k));
            out.push((k, val));
        }
    }
    out
}

pub fn body_bytes_from_value(v: Option<&Value>) -> Option<Vec<u8>> {
    match v {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.as_bytes().to_vec()),
        Some(other) => Some(other.to_string().into_bytes()),
    }
}

/// 执行一次 `java.*` HTTP 请求：每个调用只触发一次 `HttpFetcher::fetch`（不在此重试）。
/// 超时取 `min(剩余 JS 预算, 单请求上限)`；取消透传；Cookie 与共享 `CookieStore` 互通。
pub fn do_http(
    env: &Rc<std::cell::RefCell<JobState>>,
    method: &str,
    url: &str,
    body: Option<Vec<u8>>,
    extra_headers: Option<&Value>,
    charset: Option<&str>,
) -> Result<SimpleResp, String> {
    let (full, mut headers, timeout_ms, cancel, http, cookies, jar_enabled) = {
        let g = env.borrow();
        if g.is_cancelled() {
            return Err("http_cancelled: job cancelled".into());
        }
        let full = g.resolve_url(&g.base_url, url);
        let mut h = merged_headers(env, extra_headers);
        let jar_enabled = g.cookie_jar_enabled;
        let has_cookie = h.iter().any(|(k, _)| k.eq_ignore_ascii_case("cookie"));
        if jar_enabled && !has_cookie {
            if let Some(store) = &g.cookies {
                let c = store.cookie_for(&full);
                if !c.is_empty() {
                    h.push(("Cookie".into(), c));
                }
            }
        }
        let timeout = g.ajax_timeout_ms(crate::job::AJAX_REQUEST_TIMEOUT_MS);
        (
            full,
            h,
            timeout,
            g.cancel.clone().unwrap_or_default(),
            g.http.clone(),
            g.cookies.clone(),
            jar_enabled,
        )
    };
    if timeout_ms == 0 {
        return Err("http_timeout: js time budget exhausted".into());
    }
    let Some(http) = http else {
        return Err("http_unavailable: no HttpFetcher port".into());
    };
    let req = JsHttpRequest {
        method: method.to_string(),
        url: full,
        headers: std::mem::take(&mut headers),
        body,
        timeout_ms,
        charset_hint: charset.map(|s| s.to_string()),
        enabled_cookie_jar: jar_enabled,
    };
    let resp = match http.fetch(&req, &cancel) {
        Ok(r) => r,
        Err(e) => {
            return Err(match e.kind {
                HttpFailureKind::Cancelled => format!("http_cancelled: {e}"),
                HttpFailureKind::Timeout => format!("http_timeout: {e}"),
                HttpFailureKind::Challenge => format!("http_challenge: {e}"),
                HttpFailureKind::RateLimited => format!("http_rate_limited: {e}"),
                HttpFailureKind::Unsupported => format!("http_unsupported: {e}"),
                HttpFailureKind::Network => format!("http_error: {e}"),
            })
        }
    };
    if jar_enabled {
        if let Some(store) = cookies {
            for (k, v) in &resp.headers {
                if k.eq_ignore_ascii_case("set-cookie") {
                    store.set_cookie(&resp.final_url, v);
                }
            }
            if matches!(resp.status, 403 | 429 | 503) {
                store.remove_cookie(&resp.final_url);
            }
        }
    }
    Ok(SimpleResp {
        status: resp.status,
        url: resp.final_url,
        text: resp.text,
        headers: resp.headers,
        content_type: resp.content_type,
    })
}

pub fn dispatch(
    env: &Rc<std::cell::RefCell<JobState>>,
    name: &str,
    args: &[Value],
) -> Option<Result<Value, String>> {
    Some(match name {
        "ajax" => (|| {
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            Ok(Value::String(
                do_http(env, "GET", &url, None, h, None)?.text,
            ))
        })(),
        "ajax_all" => (|| {
            let mut out = Vec::new();
            if let Some(Value::Array(arr)) = args.first() {
                let h = arg_opt(args, 1);
                for u in arr {
                    let url = value_to_js_string(u);
                    match do_http(env, "GET", &url, None, h, None) {
                        Ok(r) => out.push(Value::String(r.text)),
                        Err(e) => out.push(Value::String(format!("ERROR: {e}"))),
                    }
                }
            }
            Ok(Value::Array(out))
        })(),
        "connect" => (|| {
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            let r = do_http(env, "GET", &url, None, h, None)?;
            let mut headers = serde_json::Map::new();
            for (k, v) in &r.headers {
                headers.insert(k.to_lowercase(), Value::String(v.clone()));
            }
            Ok(json!({
                "code": r.status,
                "url": r.url,
                "body": r.text,
                "headers": Value::Object(headers),
                "contentType": r.content_type,
            }))
        })(),
        "get" => (|| {
            // MD3 `JsExtensions.get(urlStr, headers)` 返回 Jsoup `Connection.Response`；
            // 这里返回与 `connect` 一致的响应对象，供脚本读取 statusCode/body/headers(Location)。
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            let r = do_http(env, "GET", &url, None, h, None)?;
            let mut headers = serde_json::Map::new();
            for (k, v) in &r.headers {
                headers.insert(k.to_lowercase(), Value::String(v.clone()));
            }
            Ok(json!({
                "code": r.status,
                "url": r.url,
                "body": r.text,
                "headers": Value::Object(headers),
                "contentType": r.content_type,
            }))
        })(),
        "head" => (|| {
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            let r = do_http(env, "HEAD", &url, None, h, None)?;
            let mut headers = serde_json::Map::new();
            for (k, v) in &r.headers {
                headers.insert(k.to_lowercase(), Value::String(v.clone()));
            }
            Ok(json!({"code": r.status, "url": r.url, "headers": Value::Object(headers)}))
        })(),
        "post" => (|| {
            let url = arg_str(args, 0);
            let body = body_bytes_from_value(arg_opt(args, 1));
            let h = arg_opt(args, 2);
            Ok(Value::String(
                do_http(env, "POST", &url, body, h, None)?.text,
            ))
        })(),
        "put" => (|| {
            let k = arg_str(args, 0);
            let v = args.get(1).cloned().unwrap_or(Value::Null);
            let vs = value_to_js_string(&v);
            env.borrow_mut().vars.insert(k, vs);
            Ok(v)
        })(),
        "var_get" => (|| {
            let k = arg_str(args, 0);
            let g = env.borrow();
            if k == "bookName" {
                let n = g
                    .book
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !n.is_empty() {
                    return Ok(Value::String(n));
                }
            }
            Ok(Value::String(g.vars.get(&k).cloned().unwrap_or_default()))
        })(),
        "cache_get" => (|| {
            let g = env.borrow();
            Ok(Value::String(
                g.cache.get(&arg_str(args, 0)).cloned().unwrap_or_default(),
            ))
        })(),
        "cache_put" => (|| {
            let k = arg_str(args, 0);
            let v = value_to_js_string(args.get(1).unwrap_or(&Value::Null));
            env.borrow_mut().cache.insert(k, v.clone());
            Ok(Value::String(v))
        })(),
        "cache_delete" => (|| {
            env.borrow_mut().cache.remove(&arg_str(args, 0));
            Ok(Value::Null)
        })(),
        "get_cookie" => (|| {
            let url = arg_str(args, 0);
            let g = env.borrow();
            let full = if url.is_empty() {
                g.base_url.clone()
            } else {
                g.resolve_url(&g.base_url, &url)
            };
            if let Some(store) = &g.cookies {
                return Ok(Value::String(store.cookie_for(&full)));
            }
            let mut found = String::new();
            for (k, v) in &g.headers {
                if k.eq_ignore_ascii_case("cookie") {
                    found = v.clone();
                }
            }
            Ok(Value::String(found))
        })(),
        "cookie_remove" => (|| {
            let url = arg_str(args, 0);
            let g = env.borrow();
            let full = if url.is_empty() {
                g.base_url.clone()
            } else {
                g.resolve_url(&g.base_url, &url)
            };
            if let Some(store) = &g.cookies {
                store.remove_cookie(&full);
            }
            Ok(Value::Null)
        })(),
        "jsoup_select" => (|| {
            let html = arg_str(args, 0);
            let css = arg_str(args, 1);
            let base = arg_str(args, 2);
            let v = crate::html::jsoup_select(&html, &css, &base)?;
            Ok(Value::String(
                serde_json::to_string(&v).unwrap_or_else(|_| "[]".to_string()),
            ))
        })(),
        "jsoup_text" => Ok(Value::String(crate::html::jsoup_text(&arg_str(args, 0)))),
        "jsoup_attr" => Ok(Value::String(crate::html::jsoup_attr(
            &arg_str(args, 0),
            &arg_str(args, 1),
            &arg_str(args, 2),
        ))),
        "webview_ua" => Ok(Value::String(DEFAULT_UA.to_string())),
        _ => return None,
    })
}

pub fn kind_for(content: &str) -> ContentKind {
    ContentKind::detect(content)
}
