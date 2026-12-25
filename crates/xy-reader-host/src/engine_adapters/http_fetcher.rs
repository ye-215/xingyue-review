//! E3 过渡：`xy-reader-model::ports::HttpFetcher` 适配旧 `xy-net::HttpClient`。
//! - 每个 `java.ajax` 只发一次请求（`max_attempts = 1`，不在此层重试）；
//! - Cookie 由共享 `SharedCookieStore` 注入/回写，与 JS `java.getCookie` 互通；
//! - 403/429/503 映射 `Challenge`（不交互验证），取消/超时透传分类。

use std::sync::{Arc, OnceLock};

use xy_domain::CancelToken;
use xy_net::{HttpClient, HttpRequest};
use xy_reader_model::ports::{
    CookieStore, HttpFailure, HttpFailureKind, HttpFetcher, JsHttpRequest, JsHttpResponse,
};
use xy_reader_model::SourceCancel;

use super::cookie_store::SharedCookieStore;

pub struct LegacyHttpFetcher {
    client: &'static HttpClient,
    cookies: Arc<SharedCookieStore>,
}

impl LegacyHttpFetcher {
    pub fn new(client: &'static HttpClient, cookies: Arc<SharedCookieStore>) -> Self {
        Self { client, cookies }
    }

    pub fn with_default_client(cookies: Arc<SharedCookieStore>) -> Result<Self, HttpFailure> {
        static CLIENT: OnceLock<HttpClient> = OnceLock::new();
        if let Some(c) = CLIENT.get() {
            return Ok(Self::new(c, cookies));
        }
        let c = HttpClient::permissive()
            .map_err(|e| HttpFailure::new(HttpFailureKind::Network, e.to_string()))?;
        let _ = CLIENT.set(c);
        Ok(Self::new(
            CLIENT.get().expect("http client initialized"),
            cookies,
        ))
    }

    fn map_xy_error(e: xy_domain::XyError, timeout_ms: u64, cancel: &SourceCancel) -> HttpFailure {
        if cancel.is_cancelled() || matches!(e, xy_domain::XyError::Cancelled) {
            return HttpFailure::new(HttpFailureKind::Cancelled, "cancelled");
        }
        let s = e.to_string();
        let low = s.to_lowercase();
        let status = match &e {
            xy_domain::XyError::Network { status, .. } => *status,
            _ => None,
        };
        let kind = if low.contains("timeout") || low.contains("timed out") {
            HttpFailureKind::Timeout
        } else if status == Some(403) || status == Some(429) || status == Some(503) {
            HttpFailureKind::Challenge
        } else {
            HttpFailureKind::Network
        };
        let mut f = HttpFailure::new(kind, s);
        if let Some(st) = status {
            f = f.with_status(st);
        }
        if matches!(kind, HttpFailureKind::Timeout) && timeout_ms == 0 {
            f.message = format!("timeout budget exhausted: {}", f.message);
        }
        f
    }
}

impl HttpFetcher for LegacyHttpFetcher {
    fn fetch(
        &self,
        request: &JsHttpRequest,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        if cancel.is_cancelled() {
            return Err(HttpFailure::new(
                HttpFailureKind::Cancelled,
                "cancelled before request",
            ));
        }
        let mut headers = request.headers.clone();
        let has_cookie = headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case("cookie"));
        if !has_cookie {
            let c = self.cookies.cookie_for(&request.url);
            if !c.is_empty() {
                headers.push(("Cookie".into(), c));
            }
        }
        let old_cancel = CancelToken::new();
        if cancel.is_cancelled() {
            old_cancel.cancel();
        }
        let oc = old_cancel.clone();
        cancel.on_cancel(Box::new(move || oc.cancel()));
        let timeout_secs = ((request.timeout_ms + 999) / 1000).max(1);
        let req = HttpRequest {
            method: request.method.clone(),
            url: request.url.clone(),
            headers,
            body: request.body.clone(),
            charset_hint: request.charset_hint.clone(),
            timeout_secs,
            max_bytes: 8 * 1024 * 1024,
            max_attempts: 1,
            cancel: Some(old_cancel),
        };
        let resp = self
            .client
            .fetch(&req)
            .map_err(|e| Self::map_xy_error(e, request.timeout_ms, cancel))?;
        // 旧 xy-net 的阻塞 reqwest 不能中断在途 I/O；响应返回后补做取消判定，保证端口语义。
        if cancel.is_cancelled() {
            return Err(HttpFailure::new(
                HttpFailureKind::Cancelled,
                "cancelled during request",
            ));
        }
        if matches!(resp.status, 403 | 429 | 503) {
            return Err(HttpFailure::new(
                HttpFailureKind::Challenge,
                format!("challenge status {} from {}", resp.status, resp.final_url),
            )
            .with_status(resp.status));
        }
        for (k, v) in &resp.headers {
            if k.eq_ignore_ascii_case("set-cookie") {
                self.cookies.set_cookie(&resp.final_url, v);
            }
        }
        Ok(JsHttpResponse {
            status: resp.status,
            final_url: resp.final_url,
            text: resp.text,
            headers: resp.headers,
            content_type: resp.content_type,
        })
    }
}
