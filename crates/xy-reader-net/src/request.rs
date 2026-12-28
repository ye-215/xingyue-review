//! 请求/配置类型与 URL options 请求层映射（`XY-SPEC-005 §4.1` / `XY-PLAN-014 E4`）。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::retry::{parse_retry_option, RetryPolicy};
use crate::tls::TlsConfig;

pub const DEFAULT_UA: &str = "Mozilla/5.0 (Linux; Android 12; Pixel 6) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36";

#[derive(Debug, Clone)]
pub struct NetConfig {
    pub default_timeout_ms: u64,
    /// 连接建立阶段单独超时（含 DNS/TCP/TLS 建连）；0 表示回退总超时。
    pub connect_timeout_ms: u64,
    pub max_bytes: usize,
    pub max_redirects: u8,
    /// 幂等方法（GET/HEAD/OPTIONS）的默认总尝试次数；非幂等方法固定 1 次。
    pub max_attempts: u8,
    pub retry_base_delay_ms: u64,
    pub retry_max_delay_ms: u64,
    pub max_idle_per_host: usize,
    /// 仅在本地回环/基准等 HTTP/2 明文（h2c）场景显式开启；默认 false（HTTPS 走 ALPN）。
    pub http2_prior_knowledge: bool,
    pub tls: TlsConfig,
}

impl Default for NetConfig {
    fn default() -> Self {
        Self {
            default_timeout_ms: 30_000,
            connect_timeout_ms: 10_000,
            max_bytes: 4 * 1024 * 1024,
            max_redirects: 5,
            max_attempts: 3,
            retry_base_delay_ms: 350,
            retry_max_delay_ms: 5_000,
            max_idle_per_host: 8,
            http2_prior_knowledge: false,
            tls: TlsConfig::strict(),
        }
    }
}

impl NetConfig {
    /// 书源抓取兼容配置：接受自签/过期证书（对齐旧 `xy-net::HttpClient::permissive`）。
    pub fn source_compat() -> Self {
        Self {
            tls: TlsConfig::source_compat(),
            ..Self::default()
        }
    }

    pub fn retry_policy(&self, method: &str) -> RetryPolicy {
        let attempts = if RetryPolicy::is_idempotent(method) {
            self.max_attempts.max(1)
        } else {
            1
        };
        RetryPolicy {
            max_attempts: attempts,
            base_delay_ms: self.retry_base_delay_ms,
            max_delay_ms: self.retry_max_delay_ms,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RequestOptions {
    /// `None` 时按 `NetConfig` 与请求方法取默认策略。
    pub retry: Option<RetryPolicy>,
    /// URL options 显式指定的 HTTP(S) 代理（仅 http/https，不含凭据日志）。
    pub proxy: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NetRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    /// 0 表示使用 `NetConfig::default_timeout_ms`；JS 端口传入剩余预算（>0）。
    pub timeout_ms: u64,
    pub max_bytes: usize,
    pub charset_hint: Option<String>,
    /// 按源 `enabledCookieJar`；false 时不读/不写 Cookie 存储（显式 Cookie 头仍透传）。
    pub enabled_cookie_jar: bool,
    pub options: RequestOptions,
}

impl NetRequest {
    pub fn new(method: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            url: url.into(),
            headers: Vec::new(),
            body: None,
            timeout_ms: 30_000,
            max_bytes: 4 * 1024 * 1024,
            charset_hint: None,
            enabled_cookie_jar: true,
            options: RequestOptions::default(),
        }
    }

    pub fn get(url: impl Into<String>) -> Self {
        Self::new("GET", url)
    }

    pub fn post(url: impl Into<String>, body: impl Into<Vec<u8>>) -> Self {
        let mut req = Self::new("POST", url);
        req.body = Some(body.into());
        req
    }

    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    pub fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    pub fn with_cookie_jar(mut self, enabled: bool) -> Self {
        self.enabled_cookie_jar = enabled;
        self
    }

    /// 应用 URL `,{...}` options（`XY-SPEC-005 §4.1`）：返回所有显式 `Unsupported` 诊断，不静默忽略。
    /// - `charset` → `charset_hint`；`method` → 方法（校验合法 HTTP 方法 token）；
    /// - `headers` → 覆盖同名（大小写不敏感）；`body` → 请求体；
    /// - `retry` → 尝试次数（数字 n 额外重试 n 次，bool；非法类型记 Unsupported）；
    /// - `proxy` → 支持 http/https 代理（每请求代理客户端缓存）；socks 等非法/不支持协议记 Unsupported 并继续直连；
    /// - `type` → 1.0 未映射（不改变请求），记 Unsupported；
    /// - `webView:true` → 1.0 不生效、不走 WebView，记 Unsupported。
    pub fn apply_url_options(&mut self, input: &UrlOptionsInput) -> Vec<UrlOptionIssue> {
        let mut issues = Vec::new();
        if let Some(charset) = input
            .charset
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            self.charset_hint = Some(charset.to_string());
        }
        if let Some(raw_method) = input
            .method
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let method = raw_method.to_ascii_uppercase();
            if matches!(
                method.as_str(),
                "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS"
            ) {
                self.method = method;
            } else {
                issues.push(UrlOptionIssue::new(
                    "method",
                    raw_method,
                    "unsupported HTTP method for url options",
                ));
            }
        }
        for (k, v) in &input.headers {
            self.headers.retain(|(ek, _)| !ek.eq_ignore_ascii_case(k));
            self.headers.push((k.clone(), v.clone()));
        }
        if let Some(body) = &input.body {
            self.body = Some(body.as_bytes().to_vec());
        }
        if let Some(raw) = &input.retry {
            match parse_retry_option(raw) {
                Ok(attempts) => {
                    let base = self.options.retry.unwrap_or_default();
                    self.options.retry = Some(RetryPolicy {
                        max_attempts: attempts,
                        base_delay_ms: if base.base_delay_ms == 0 {
                            350
                        } else {
                            base.base_delay_ms
                        },
                        max_delay_ms: if base.max_delay_ms == 0 {
                            5_000
                        } else {
                            base.max_delay_ms
                        },
                    });
                }
                Err(reason) => {
                    let value = raw.to_string();
                    issues.push(UrlOptionIssue::new("retry", &value, &reason));
                }
            }
        }
        if let Some(proxy) = input
            .proxy
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            match url::Url::parse(proxy) {
                Ok(parsed)
                    if matches!(parsed.scheme(), "http" | "https")
                        && parsed.host_str().is_some() =>
                {
                    self.options.proxy = Some(proxy.to_string());
                }
                Ok(parsed)
                    if parsed.scheme() == "socks5"
                        || parsed.scheme() == "socks5h"
                        || parsed.scheme() == "socks4" =>
                {
                    issues.push(UrlOptionIssue::new(
                        "proxy",
                        proxy,
                        "socks proxy is unsupported without extra dependency; falls back to global proxy policy",
                    ));
                }
                _ => {
                    issues.push(UrlOptionIssue::new(
                        "proxy",
                        proxy,
                        "invalid proxy url (expect http:// or https://host:port); falls back to global proxy policy",
                    ));
                }
            }
        }
        if let Some(req_type) = input
            .req_type
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            issues.push(UrlOptionIssue::new(
                "type",
                req_type,
                "type url option is unmapped/unsupported in 1.0 (request unchanged)",
            ));
        }
        if input.web_view {
            issues.push(UrlOptionIssue::new(
                "webView",
                "true",
                "webView is not supported in 1.0 and has no effect",
            ));
        }
        issues
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay_ms: 350,
            max_delay_ms: 5_000,
        }
    }
}

/// 请求层 URL options 输入（由 E5 从规则编译结果 `UrlOptions` 映射，避免 net 依赖 rule）。
#[derive(Debug, Clone, Default)]
pub struct UrlOptionsInput {
    pub charset: Option<String>,
    pub method: Option<String>,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    pub retry: Option<Value>,
    pub proxy: Option<String>,
    pub req_type: Option<String>,
    pub web_view: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UrlOptionIssue {
    pub option: String,
    pub value: String,
    pub reason: String,
}

impl UrlOptionIssue {
    pub fn new(option: &str, value: &str, reason: &str) -> Self {
        Self {
            option: option.to_string(),
            value: value.to_string(),
            reason: reason.to_string(),
        }
    }
}
