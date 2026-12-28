//! 异步 HTTP 客户端：reqwest 0.12（rustls + http2 + brotli/gzip）+ tokio；
//! 自建重定向/超时/重试/退避、内存 CookieJar 开关、编码识别、挑战三分类与取消。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reqwest::header::{LOCATION, SET_COOKIE};
use reqwest::{Method, StatusCode};
use url::Url;
use xy_reader_model::ports::CookieStore;
use xy_reader_model::SourceCancel;

use crate::challenge::{classify_status, detect_html_challenge};
use crate::cookies::MemoryCookieStore;
use crate::encode::{charset_from_content_type, charset_from_meta, decode_bytes};
use crate::error::{NetError, NetErrorKind};
use crate::request::{NetConfig, NetRequest, DEFAULT_UA};
use crate::response::NetResponse;
use crate::retry::{backoff_delay_ms, RetryPolicy};
use crate::transport::{
    collect_headers, header_values, is_protocol_error, is_redirect, map_transport_error, origin,
    parse_retry_after, read_capped, safe_url, CancelSignal,
};

#[derive(Clone)]
pub struct NetClient {
    inner: Arc<ClientInner>,
}

struct ClientInner {
    http: reqwest::Client,
    /// 按 URL options 代理串缓存的客户端，避免每请求重建连接池。
    proxied: Mutex<HashMap<String, reqwest::Client>>,
    config: NetConfig,
    cookies: Arc<MemoryCookieStore>,
}

impl NetClient {
    pub fn new(config: NetConfig, cookies: Arc<MemoryCookieStore>) -> Result<Self, NetError> {
        let http = Self::build_client(&config, None)?;
        Ok(Self {
            inner: Arc::new(ClientInner {
                http,
                proxied: Mutex::new(HashMap::new()),
                config,
                cookies,
            }),
        })
    }

    fn build_client(config: &NetConfig, proxy: Option<&str>) -> Result<reqwest::Client, NetError> {
        let mut builder = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .pool_max_idle_per_host(config.max_idle_per_host)
            .pool_idle_timeout(Duration::from_secs(30))
            .tcp_nodelay(true)
            .gzip(true)
            .brotli(true)
            .deflate(true);
        if config.connect_timeout_ms > 0 {
            builder = builder.connect_timeout(Duration::from_millis(config.connect_timeout_ms));
        }
        if config.http2_prior_knowledge {
            builder = builder.http2_prior_knowledge();
        }
        if let Some(proxy_url) = proxy {
            let p = reqwest::Proxy::all(proxy_url)
                .map_err(|e| NetError::proxy(format!("proxy_config: {e}")))?;
            builder = builder.proxy(p);
        }
        config
            .tls
            .apply(builder)
            .build()
            .map_err(|e| NetError::network(format!("http_client_init: {e}")))
    }

    fn client_for(&self, request: &NetRequest) -> Result<reqwest::Client, NetError> {
        let Some(proxy) = request.options.proxy.as_deref() else {
            return Ok(self.inner.http.clone());
        };
        if let Ok(cache) = self.inner.proxied.lock() {
            if let Some(client) = cache.get(proxy) {
                return Ok(client.clone());
            }
        }
        let client = Self::build_client(&self.inner.config, Some(proxy))?;
        if let Ok(mut cache) = self.inner.proxied.lock() {
            cache.insert(proxy.to_string(), client.clone());
        }
        Ok(client)
    }

    pub fn new_with_cookies(config: NetConfig) -> Result<(Self, Arc<MemoryCookieStore>), NetError> {
        let cookies = Arc::new(MemoryCookieStore::new());
        let client = Self::new(config, cookies.clone())?;
        Ok((client, cookies))
    }

    pub fn config(&self) -> &NetConfig {
        &self.inner.config
    }

    pub fn cookies(&self) -> Arc<MemoryCookieStore> {
        self.inner.cookies.clone()
    }

    /// 异步请求入口：重定向与重试均在总 deadline 内完成；`Challenge` 立即返回不重试；
    /// `RateLimited` / 幂等网络错误按策略退避重试。
    pub async fn fetch(
        &self,
        request: &NetRequest,
        cancel: &SourceCancel,
    ) -> Result<NetResponse, NetError> {
        if cancel.is_cancelled() {
            return Err(NetError::cancelled("cancelled before request"));
        }
        let timeout_ms = if request.timeout_ms == 0 {
            self.inner.config.default_timeout_ms
        } else {
            request.timeout_ms
        };
        let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(1));
        let policy = request
            .options
            .retry
            .unwrap_or_else(|| self.inner.config.retry_policy(&request.method));
        let signal = CancelSignal::new(cancel);
        let mut attempt: u8 = 0;
        loop {
            attempt += 1;
            if signal.cancel.is_cancelled() {
                return Err(NetError::cancelled("cancelled"));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(NetError::timeout("request timeout"));
            }
            let outcome = tokio::select! {
                biased;
                _ = signal.wait() => Err(NetError::cancelled("cancelled")),
                res = tokio::time::timeout(remaining, self.fetch_attempt(request)) => match res {
                    Ok(inner) => inner,
                    Err(_) => Err(NetError::timeout("request timeout")),
                },
            };
            let err = match outcome {
                Ok(resp) => return Ok(resp),
                Err(err) => err,
            };
            if matches!(err.kind, NetErrorKind::Cancelled) {
                return Err(err);
            }
            if !Self::should_retry(&err, &policy, attempt, &request.method) {
                return Err(err);
            }
            let delay_ms = backoff_delay_ms(&policy, u32::from(attempt - 1), err.retry_after_ms());
            let delay = Duration::from_millis(delay_ms);
            let remaining = deadline.saturating_duration_since(Instant::now());
            if delay >= remaining {
                return Err(err);
            }
            if delay_ms > 0 {
                tokio::select! {
                    biased;
                    _ = signal.wait() => return Err(NetError::cancelled("cancelled during backoff")),
                    _ = tokio::time::sleep(delay) => {}
                }
            }
        }
    }

    fn should_retry(err: &NetError, policy: &RetryPolicy, attempt: u8, method: &str) -> bool {
        if attempt >= policy.max_attempts {
            return false;
        }
        match &err.kind {
            NetErrorKind::Challenge(_) => false,
            NetErrorKind::RateLimited { .. } => true,
            NetErrorKind::Network | NetErrorKind::Dns | NetErrorKind::Proxy => {
                !is_protocol_error(err) && RetryPolicy::is_idempotent(method)
            }
            NetErrorKind::Timeout | NetErrorKind::ConnectTimeout => {
                RetryPolicy::is_idempotent(method)
            }
            NetErrorKind::Tls | NetErrorKind::Cancelled | NetErrorKind::Unsupported(_) => false,
        }
    }

    async fn fetch_attempt(&self, request: &NetRequest) -> Result<NetResponse, NetError> {
        let http = self.client_for(request)?;
        let mut url =
            Url::parse(&request.url).map_err(|e| NetError::network(format!("invalid_url: {e}")))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(NetError::unsupported(format!(
                "unsupported url scheme: {}",
                url.scheme()
            )));
        }
        let method_text = request.method.trim().to_ascii_uppercase();
        let mut method = Method::from_bytes(method_text.as_bytes())
            .map_err(|e| NetError::unsupported(format!("invalid_method: {e}")))?;
        let mut body = request.body.clone();
        let mut headers = request.headers.clone();
        let mut explicit_cookie = headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case("cookie"));
        let max_redirects = usize::from(self.inner.config.max_redirects);
        for _hop in 0..=max_redirects {
            let mut hop_headers = headers.clone();
            if request.enabled_cookie_jar && !explicit_cookie {
                let cookie = self.inner.cookies.cookie_for(url.as_str());
                if !cookie.is_empty() {
                    hop_headers.push(("Cookie".into(), cookie));
                }
            }
            if !hop_headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("user-agent"))
            {
                hop_headers.push(("User-Agent".into(), DEFAULT_UA.into()));
            }
            if !hop_headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("accept"))
            {
                hop_headers.push(("Accept".into(), "*/*".into()));
            }
            let mut builder = http.request(method.clone(), url.clone());
            for (k, v) in &hop_headers {
                builder = builder.header(k.as_str(), v.as_str());
            }
            if let Some(bytes) = &body {
                builder = builder.body(bytes.clone());
            }
            let mut resp = builder
                .send()
                .await
                .map_err(|e| map_transport_error(&url, &e))?;
            let status = resp.status().as_u16();
            let set_cookies = header_values(resp.headers(), SET_COOKIE);
            if is_redirect(status) {
                let location = resp
                    .headers()
                    .get(LOCATION)
                    .and_then(|v| v.to_str().ok())
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let Some(location) = location else {
                    return Err(NetError::network("redirect_without_location"));
                };
                if request.enabled_cookie_jar {
                    for value in &set_cookies {
                        self.inner.cookies.set_cookie(url.as_str(), value);
                    }
                }
                let next = url
                    .join(location)
                    .map_err(|e| NetError::network(format!("bad_redirect_location: {e}")))?;
                if origin(&url) != origin(&next) {
                    headers.retain(|(k, _)| {
                        !k.eq_ignore_ascii_case("authorization")
                            && !k.eq_ignore_ascii_case("cookie")
                    });
                    explicit_cookie = false;
                }
                if status == 303 || ((status == 301 || status == 302) && method == Method::POST) {
                    method = Method::GET;
                    body = None;
                }
                url = next;
                continue;
            }
            if let Some(kind) = classify_status(status) {
                if request.enabled_cookie_jar {
                    self.inner.cookies.remove_cookie(url.as_str());
                }
                if status == StatusCode::TOO_MANY_REQUESTS.as_u16() {
                    let retry_after_ms = parse_retry_after(resp.headers());
                    return Err(NetError::rate_limited(
                        retry_after_ms,
                        Some(status),
                        format!("http_status_429 from {}", safe_url(&url)),
                    ));
                }
                return Err(NetError::challenge(
                    kind,
                    format!("challenge status {status} from {}", safe_url(&url)),
                    Some(status),
                ));
            }
            let resp_headers = collect_headers(resp.headers());
            let content_type = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            let cap = request.max_bytes.max(1);
            let (bytes, truncated) = read_capped(&mut resp, cap)
                .await
                .map_err(|e| NetError::network(format!("read_error: {e}")))?;
            let header_cs = charset_from_content_type(&content_type);
            let meta_cs = charset_from_meta(&bytes);
            let (text, charset) = decode_bytes(
                &bytes,
                header_cs.as_deref().or(meta_cs.as_deref()),
                request.charset_hint.as_deref(),
            );
            if (200..300).contains(&status) {
                if let Some(kind) = detect_html_challenge(&text, &content_type) {
                    if request.enabled_cookie_jar {
                        self.inner.cookies.remove_cookie(url.as_str());
                    }
                    return Err(NetError::challenge(
                        kind,
                        format!("html challenge marker from {}", safe_url(&url)),
                        Some(status),
                    ));
                }
            }
            if request.enabled_cookie_jar {
                for value in &set_cookies {
                    self.inner.cookies.set_cookie(url.as_str(), value);
                }
            }
            return Ok(NetResponse {
                status,
                final_url: url.to_string(),
                text,
                headers: resp_headers,
                content_type,
                charset,
                bytes: bytes.len(),
                raw_bytes: bytes,
                truncated,
            });
        }
        Err(NetError::network("too_many_redirects"))
    }
}
