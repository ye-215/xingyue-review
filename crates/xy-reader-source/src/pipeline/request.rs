//! URL options 与书源 header → 单次 HTTP 请求规格；不解析/不执行平台能力。

use serde_json::Value;
use xy_reader_model::ports::JsHttpRequest;
use xy_reader_model::BookSource;
use xy_reader_rule::exec::resolve_url;
use xy_reader_rule::exec::template::UrlOptions;

#[derive(Debug, Clone)]
pub struct RequestSpec {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub charset_hint: Option<String>,
    /// URL options `webView:true`：由 WebPageFetcher 加载页面（XY-ADR-0021）。
    pub web_view: bool,
    /// `ruleContent.webJs` 页面脚本；存在时同样走 WebPageFetcher。
    pub web_js: Option<String>,
}

fn push_header(headers: &mut Vec<(String, String)>, name: &str, value: &str) {
    headers.retain(|(k, _)| !k.eq_ignore_ascii_case(name));
    headers.push((name.to_string(), value.to_string()));
}

pub fn headers_from_value(value: Option<&Value>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(value) = value else {
        return out;
    };
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if let Some(s) = v.as_str() {
                    push_header(&mut out, k, s);
                }
            }
        }
        Value::String(text) => {
            let t = text.trim();
            if !t.is_empty() {
                if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(t) {
                    for (k, v) in map {
                        if let Some(s) = v.as_str() {
                            push_header(&mut out, &k, s);
                        }
                    }
                }
            }
        }
        _ => {}
    }
    out
}

pub fn spec_from_options(
    base: impl Into<String>,
    options: Option<&UrlOptions>,
    source_headers: &Value,
) -> RequestSpec {
    let mut headers = headers_from_value(Some(source_headers));
    let mut method = "GET".to_string();
    let mut body = None;
    let mut charset_hint = None;
    let mut web_view = false;
    if let Some(opts) = options {
        web_view = opts.web_view;
        if let Some(m) = &opts.method {
            method = m.trim().to_ascii_uppercase();
        }
        for (k, v) in headers_from_value(opts.headers.as_ref()) {
            push_header(&mut headers, &k, &v);
        }
        if let Some(b) = &opts.body {
            body = Some(b.as_bytes().to_vec());
        }
        charset_hint = opts.charset.clone();
    }
    RequestSpec {
        url: base.into(),
        method,
        headers,
        body,
        charset_hint,
        web_view,
        web_js: None,
    }
}

/// 解析 URL 尾部的 `,{...}` 选项（仅保留合法对象）；base 不含选项。
pub fn split_raw_options(raw: &str) -> (String, Option<Value>) {
    let trimmed = raw.trim();
    let mut search_end = trimmed.len();
    let pos = loop {
        let Some(found) = trimmed[..search_end].rfind(",{") else {
            return (trimmed.to_string(), None);
        };
        if found > 0 && trimmed.as_bytes()[found - 1] == b'<' {
            search_end = found;
            continue;
        }
        break found;
    };
    if !trimmed.ends_with('}') {
        return (trimmed.to_string(), None);
    }
    let tail = &trimmed[pos + 1..];
    match serde_json::from_str::<Value>(tail) {
        Ok(v @ Value::Object(_)) => (trimmed[..pos].trim().to_string(), Some(v)),
        _ => (trimmed.to_string(), None),
    }
}

pub fn spec_from_raw_options(
    base: &str,
    options: Option<&Value>,
    source_headers: &Value,
) -> RequestSpec {
    let mut spec = spec_from_options(base, None, source_headers);
    let Some(Value::Object(map)) = options else {
        return spec;
    };
    for (k, v) in map {
        match k.as_str() {
            "method" => {
                if let Some(m) = v.as_str() {
                    spec.method = m.trim().to_ascii_uppercase();
                }
            }
            "headers" => {
                for (hk, hv) in headers_from_value(Some(v)) {
                    push_header(&mut spec.headers, &hk, &hv);
                }
            }
            "body" => {
                if let Some(b) = v.as_str() {
                    spec.body = Some(b.as_bytes().to_vec());
                }
            }
            "charset" => spec.charset_hint = v.as_str().map(str::to_string),
            "webView" => spec.web_view = v.as_bool().unwrap_or(false),
            _ => {}
        }
    }
    spec
}

pub fn resolve(base: &str, href: &str) -> String {
    let trimmed = href.trim();
    if base.trim().is_empty() {
        return trimmed.to_string();
    }
    resolve_url(base.trim(), trimmed)
}

pub fn to_http_request(source: &BookSource, spec: &RequestSpec, timeout_ms: u64) -> JsHttpRequest {
    JsHttpRequest {
        method: spec.method.clone(),
        url: spec.url.clone(),
        headers: spec.headers.clone(),
        body: spec.body.clone(),
        timeout_ms: timeout_ms.max(1),
        charset_hint: spec.charset_hint.clone(),
        enabled_cookie_jar: source.is_cookie_jar_enabled,
    }
}

/// 以 `,{json}` 把非空选项拼回章节 URL，供正文阶段还原（不改数据库列）。
pub fn append_raw_options(url: &str, options: Option<&Value>) -> String {
    match options {
        Some(Value::Object(map)) if !map.is_empty() => {
            match serde_json::to_string(&Value::Object(map.clone())) {
                Ok(text) => format!("{url},{text}"),
                Err(_) => url.to_string(),
            }
        }
        _ => url.to_string(),
    }
}
