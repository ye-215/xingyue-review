//! 异步 HTTP 客户端：reqwest 0.12（rustls + http2 + brotli/gzip）+ tokio；
//! 自建重定向/超时/重试/退避、内存 CookieJar 开关、编码识别、挑战三分类与取消。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reqwest::header::{LOCATION, SET_COOKIE};
use reqwest::{Method, StatusCode};
use url::Url;
use xy_reader_model::ports::{ChallengePageSolver, CookieStore};
use xy_reader_model::SourceCancel;

use crate::challenge::{classify_status, detect_html_challenge};
use crate::cookies::MemoryCookieStore;
use crate::encode::{charset_from_content_type, charset_from_meta, decode_bytes};
use crate::error::{NetError, NetErrorKind};
use crate::proxy::{build_client, ProxyBuild, ProxyHandle, ProxyPolicy};
use crate::request::{NetConfig, NetRequest, DEFAULT_UA};
use crate::response::NetResponse;
use crate::retry::{backoff_delay_ms, should_retry_error};
use crate::transport::{
    collect_headers, header_values, is_redirect, map_transport_error, origin, parse_retry_after,
    read_capped, safe_url, CancelSignal,
};

#[derive(Clone)]
pub struct NetClient {
    inner: Arc<ClientInner>,
}

struct ClientInner {
    /// 跟随系统代理的默认客户端（System 策略直接复用）。
    http: reqwest::Client,
    /// 按 `(代次, 策略键)` 缓存的代理客户端，避免每请求重建连接池；上限 8 条。
    proxied: Mutex<ProxiedCache>,
    config: NetConfig,
    cookies: Arc<MemoryCookieStore>,
    proxy: ProxyHandle,
    /// 可选的浏览器验证求解器（默认无：挑战直接返回，不自动重试）。
    challenge_solver: Option<Arc<dyn ChallengePageSolver>>,
    /// 浏览器验证成功后的来源站 User-Agent（cf_clearance 等 Cookie 与 UA 绑定）。
    challenge_ua: Mutex<HashMap<String, String>>,
}

struct ProxiedCache {
    generation: u64,
    clients: HashMap<String, reqwest::Client>,
}

impl NetClient {
    pub fn new(config: NetConfig, cookies: Arc<MemoryCookieStore>) -> Result<Self, NetError> {
        Self::new_with_proxy(config, cookies, ProxyHandle::default())
    }

    /// 注入共享全局代理句柄：所有生产 fetcher 共用同一 `ProxyHandle`。
    pub fn new_with_proxy(
        config: NetConfig,
        cookies: Arc<MemoryCookieStore>,
        proxy: ProxyHandle,
    ) -> Result<Self, NetError> {
        let http = build_client(&config, ProxyBuild::System)?;
        Ok(Self {
            inner: Arc::new(ClientInner {
                http,
                proxied: Mutex::new(ProxiedCache {
                    generation: proxy.generation(),
                    clients: HashMap::new(),
                }),
                config,
                cookies,
                proxy,
                challenge_solver: None,
                challenge_ua: Mutex::new(HashMap::new()),
            }),
        })
    }

    /// 注入可选浏览器验证求解器（XY-PLAN-023 Wave 5D）。未注入时挑战不重试。
    pub fn with_challenge_solver(mut self, solver: Arc<dyn ChallengePageSolver>) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.challenge_solver = Some(solver);
        }
        self
    }

    fn client_for(&self, request: &NetRequest) -> Result<reqwest::Client, NetError> {
        let generation = self.inner.proxy.generation();
        // 请求级合法 http(s)/socks5(h) 代理优先于全局策略；socks4/非法在解析阶段记 issue 后回退全局。
        if let Some(raw) = request.options.proxy.as_deref() {
            if let Ok(normalized) = xy_reader_model::normalize_proxy_url(raw) {
                let key = format!("request:{normalized}");
                return self.cached_proxy_client(key, generation, ProxyBuild::Manual(&normalized));
            }
        }
        match self.inner.proxy.snapshot() {
            ProxyPolicy::System => Ok(self.inner.http.clone()),
            ProxyPolicy::Direct => {
                self.cached_proxy_client("direct".to_string(), generation, ProxyBuild::Direct)
            }
            ProxyPolicy::Manual(url) => {
                let key = format!("manual:{url}");
                self.cached_proxy_client(key, generation, ProxyBuild::Manual(&url))
            }
        }
    }

    fn cached_proxy_client(
        &self,
        key: String,
        generation: u64,
        build: ProxyBuild<'_>,
    ) -> Result<reqwest::Client, NetError> {
        if let Ok(cache) = self.inner.proxied.lock() {
            if cache.generation == generation {
                if let Some(client) = cache.clients.get(&key) {
                    return Ok(client.clone());
                }
            }
        }
        let client = build_client(&self.inner.config, build)?;
        if let Ok(mut cache) = self.inner.proxied.lock() {
            if cache.generation != generation {
                cache.clients.clear();
                cache.generation = generation;
            }
            if cache.clients.len() >= 8 && !cache.clients.contains_key(&key) {
                cache.clients.clear();
            }
            cache.clients.insert(key, client.clone());
        }
        Ok(client)
    }

    pub fn new_with_cookies(config: NetConfig) -> Result<(Self, Arc<MemoryCookieStore>), NetError> {
        Self::new_with_cookies_and_proxy(config, ProxyHandle::default())
    }

    pub fn new_with_cookies_and_proxy(
        config: NetConfig,
        proxy: ProxyHandle,
    ) -> Result<(Self, Arc<MemoryCookieStore>), NetError> {
        let cookies = Arc::new(MemoryCookieStore::new());
        let client = Self::new_with_proxy(config, cookies.clone(), proxy)?;
        Ok((client, cookies))
    }

    pub fn proxy_handle(&self) -> ProxyHandle {
        self.inner.proxy.clone()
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
        let mut deadline = Instant::now() + Duration::from_millis(timeout_ms.max(1));
        let mut solved_challenge = false;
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
            if matches!(err.kind, NetErrorKind::Challenge(_)) && !solved_challenge {
                if let Some(solver) = self.inner.challenge_solver.clone() {
                    solved_challenge = true;
                    match crate::challenge_solve::solve_and_merge(
                        solver,
                        &request.url,
                        &self.inner.cookies,
                        cancel,
                    )
                    .await
                    {
                        Ok(Some(user_agent)) => {
                            if let Ok(mut guard) = self.inner.challenge_ua.lock() {
                                if let Ok(parsed) = Url::parse(&request.url) {
                                    if let Some(host) = parsed.host_str() {
                                        guard.insert(
                                            format!("{}://{}", parsed.scheme(), host),
                                            user_agent,
                                        );
                                    }
                                }
                            }
                            // 浏览器求解耗时不计入原 HTTP 截止时间；重放只允许一次。
                            deadline = Instant::now() + Duration::from_millis(timeout_ms.max(1));
                            attempt = attempt.saturating_sub(1);
                            continue;
                        }
                        Ok(None) => {}
                        Err(solve_err) => return Err(solve_err),
                    }
                }
            }
            if matches!(err.kind, NetErrorKind::Cancelled) {
                return Err(err);
            }
            if !should_retry_error(&err, &policy, attempt, &request.method) {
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
        let solved_ua = Url::parse(&request.url).ok().and_then(|parsed| {
            let host = parsed.host_str()?;
            let key = format!("{}://{}", parsed.scheme(), host);
            self.inner
                .challenge_ua
                .lock()
                .ok()
                .and_then(|guard| guard.get(&key).cloned())
        });
        let solved_ua = solved_ua.filter(|ua| !ua.trim().is_empty());
        for _hop in 0..=max_redirects {
            let mut hop_headers = headers.clone();
            // 浏览器求解得到的 Cookie 即使在书源未开启 cookieJar 时也必须随重放/同站请求发送。
            if (request.enabled_cookie_jar || solved_ua.is_some()) && !explicit_cookie {
                let cookie = self.inner.cookies.cookie_for(url.as_str());
                if !cookie.is_empty() {
                    hop_headers.push(("Cookie".into(), cookie));
                }
            }
            if let Some(ua) = &solved_ua {
                hop_headers.retain(|(k, _)| !k.eq_ignore_ascii_case("user-agent"));
                hop_headers.push(("User-Agent".into(), ua.clone()));
            } else if !hop_headers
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
