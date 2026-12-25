//! 星阅网络层（XY-PLAN-004 T06）：不懂“书源”语义，只负责可靠取回文本。
//! 使用 rustls（无 OpenSSL / native-tls 依赖），面向 Android 交叉编译友好。

use std::io::Read;
use std::time::Duration;

use encoding_rs::{Encoding, GB18030};
use xy_domain::{CancelToken, XyError};

mod feed;
pub use feed::{
    build_opml, html_to_text, parse_feed, parse_opml, OpmlOutline, ParsedArticle, ParsedFeed,
};

pub const DEFAULT_UA: &str = "Mozilla/5.0 (Linux; Android 12; Pixel 6) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36";
pub const DEFAULT_MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub charset_hint: Option<String>,
    pub timeout_secs: u64,
    pub max_bytes: usize,
    pub max_attempts: u8,
    /// 取消令牌：请求发起前与重试间隙检查；取消返回 `XyError::Cancelled`。
    pub cancel: Option<CancelToken>,
}

impl HttpRequest {
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: "GET".into(),
            url: url.into(),
            headers: Vec::new(),
            body: None,
            charset_hint: None,
            timeout_secs: 20,
            max_bytes: DEFAULT_MAX_BYTES,
            max_attempts: 3,
            cancel: None,
        }
    }

    pub fn post(url: impl Into<String>, body: impl Into<Vec<u8>>) -> Self {
        Self {
            method: "POST".into(),
            body: Some(body.into()),
            ..Self::get(url)
        }
    }

    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    pub fn timeout_secs(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    pub fn charset_hint(mut self, cs: impl Into<String>) -> Self {
        self.charset_hint = Some(cs.into());
        self
    }

    pub fn max_attempts(mut self, n: u8) -> Self {
        self.max_attempts = n.max(1);
        self
    }

    pub fn cancel_token(mut self, token: CancelToken) -> Self {
        self.cancel = Some(token);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub final_url: String,
    pub text: String,
    pub bytes: usize,
    pub charset: String,
    pub content_type: String,
    pub headers: Vec<(String, String)>,
}

impl HttpResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// HTTP 客户端。`new()` 严格校验证书；`permissive()` 接受自签/过期证书（书源抓取兼容模式，需显式选择）。
#[derive(Clone)]
pub struct HttpClient {
    client: reqwest::blocking::Client,
}

impl HttpClient {
    pub fn new() -> Result<Self, XyError> {
        Self::build(false)
    }

    /// 兼容模式：忽略证书校验（对应 S2 harness 的 permissive_tls；仅用于书源请求，不要用于登录/敏感接口）。
    pub fn permissive() -> Result<Self, XyError> {
        Self::build(true)
    }

    fn build(permissive: bool) -> Result<Self, XyError> {
        let mut b = reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::limited(5))
            .user_agent(DEFAULT_UA)
            .cookie_store(true)
            .gzip(true);
        if permissive {
            b = b.danger_accept_invalid_certs(true);
        }
        let client = b
            .build()
            .map_err(|e| XyError::platform(format!("http client init: {e}")))?;
        Ok(Self { client })
    }

    pub fn fetch(&self, req: &HttpRequest) -> Result<HttpResponse, XyError> {
        let mut last_err: Option<XyError> = None;
        for attempt in 0..req.max_attempts {
            if req
                .cancel
                .as_ref()
                .map(|c| c.is_cancelled())
                .unwrap_or(false)
            {
                return Err(XyError::Cancelled);
            }
            match self.fetch_once(req) {
                Ok(resp) => {
                    // 503 为常见上游瞬断，重试；其它状态码直接交给上层判定（与 S2 语义一致）
                    if resp.status == 503 && attempt + 1 < req.max_attempts {
                        last_err = Some(XyError::network(
                            &req.url,
                            Some(503),
                            "http_status_503",
                            true,
                        ));
                        std::thread::sleep(Duration::from_millis(400));
                        continue;
                    }
                    return Ok(resp);
                }
                Err(e) => {
                    if req
                        .cancel
                        .as_ref()
                        .map(|c| c.is_cancelled())
                        .unwrap_or(false)
                    {
                        return Err(XyError::Cancelled);
                    }
                    let retryable = matches!(
                        e,
                        XyError::Network {
                            retryable: true,
                            ..
                        }
                    );
                    last_err = Some(e);
                    if !retryable || attempt + 1 >= req.max_attempts {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(350));
                }
            }
        }
        Err(last_err
            .unwrap_or_else(|| XyError::network(&req.url, None, "unknown http error", true)))
    }

    fn fetch_once(&self, req: &HttpRequest) -> Result<HttpResponse, XyError> {
        let method = reqwest::Method::from_bytes(req.method.as_bytes())
            .map_err(|e| XyError::platform(format!("bad method: {e}")))?;
        let mut rb = self
            .client
            .request(method, &req.url)
            .timeout(Duration::from_secs(req.timeout_secs.max(1)));
        let mut has_ua = false;
        let mut has_accept = false;
        for (k, v) in &req.headers {
            let kl = k.to_lowercase();
            has_ua |= kl == "user-agent";
            has_accept |= kl == "accept";
            rb = rb.header(k, v);
        }
        if !has_accept {
            rb = rb.header("Accept", "*/*");
        }
        if !has_ua {
            rb = rb.header("User-Agent", DEFAULT_UA);
        }
        if let Some(body) = &req.body {
            rb = rb.body(body.clone());
        }
        let resp = rb.send().map_err(|e| {
            let retryable = e.is_timeout() || e.is_connect() || e.is_request();
            XyError::network(
                &req.url,
                e.status().map(|s| s.as_u16()),
                e.without_url().to_string(),
                retryable,
            )
        })?;
        let status = resp.status().as_u16();
        let final_url = resp.url().to_string();
        let content_type = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let headers: Vec<(String, String)> = resp
            .headers()
            .iter()
            .filter_map(|(k, v)| {
                v.to_str()
                    .ok()
                    .map(|s| (k.as_str().to_string(), s.to_string()))
            })
            .collect();
        let mut buf = Vec::new();
        resp.take(req.max_bytes.max(1) as u64)
            .read_to_end(&mut buf)
            .map_err(|e| {
                XyError::network(&req.url, Some(status), format!("read_error: {e}"), false)
            })?;
        let header_cs = charset_from_content_type(&content_type);
        let meta_cs = charset_from_meta(&buf);
        let (text, charset) = decode_bytes(
            &buf,
            header_cs.as_deref().or(meta_cs.as_deref()),
            req.charset_hint.as_deref(),
        );
        Ok(HttpResponse {
            status,
            final_url,
            text,
            bytes: buf.len(),
            charset,
            content_type,
            headers,
        })
    }
}

fn charset_from_content_type(ct: &str) -> Option<String> {
    let low = ct.to_ascii_lowercase();
    let idx = low.find("charset=")?;
    let rest = &ct[idx + 8..];
    let end = rest.find(|c| c == ';' || c == ' ').unwrap_or(rest.len());
    Some(
        rest[..end]
            .trim_matches(|c| c == '"' || c == '\'')
            .to_string(),
    )
    .filter(|s| !s.is_empty())
}

fn charset_from_meta(bytes: &[u8]) -> Option<String> {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).to_lowercase();
    let idx = head.find("charset=")?;
    let rest = &head[idx + 8..];
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(
            rest[..end]
                .trim_matches(|c| c == '"' || c == '\'')
                .to_string(),
        )
    }
}

fn encoding_for(label: &str) -> Option<&'static Encoding> {
    let l = label.trim().to_lowercase();
    if l.is_empty() {
        return None;
    }
    if l == "gbk" || l == "gb2312" || l == "gb18030" || l == "x-gbk" {
        return Some(GB18030);
    }
    Encoding::for_label(l.as_bytes())
}

/// 解码顺序：显式声明（响应头 > meta > 请求 hint）；否则合法 UTF-8；再否则回退 GB18030（中文站点常见）。
pub fn decode_bytes(bytes: &[u8], declared: Option<&str>, hint: Option<&str>) -> (String, String) {
    let declared_label = declared
        .map(|s| s.to_string())
        .or_else(|| hint.map(|s| s.to_string()));
    if let Some(ref lab) = declared_label {
        if let Some(enc) = encoding_for(lab) {
            let (cow, _, _) = enc.decode(bytes);
            return (cow.into_owned(), enc.name().to_lowercase());
        }
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return (s.to_string(), "utf-8".to_string());
    }
    let (cow, _, _) = GB18030.decode(bytes);
    (cow.into_owned(), "gb18030".to_string())
}

pub fn resolve_url(base: &str, href: &str) -> String {
    let h = href.trim();
    if h.starts_with("http://") || h.starts_with("https://") {
        return h.to_string();
    }
    if let Ok(b) = url::Url::parse(base) {
        if let Ok(j) = b.join(h) {
            return j.to_string();
        }
    }
    h.to_string()
}

/// 便捷单次抓取（兼容模式客户端；用于不持有客户端的简单场景）。
pub fn fetch(req: &HttpRequest) -> Result<HttpResponse, XyError> {
    HttpClient::permissive()?.fetch(req)
}
