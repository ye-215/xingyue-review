//! 挑战三分类（`XY-PLAN-013 §5.4` / `XY-PLAN-014 E4`）：
//! `HttpStatus(403/429/503) | HtmlMarker | TlsHandshakeReset`。`Challenge` 不自动重试；
//! 429 另归 `RateLimited` 走退避重试（由客户端决定次数）。
//! 不实现任何交互验证或 WebView 回注。

use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChallengeKind {
    HttpStatus(u16),
    HtmlMarker,
    TlsHandshakeReset,
}

impl ChallengeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HttpStatus(403) => "http_status_403",
            Self::HttpStatus(429) => "http_status_429",
            Self::HttpStatus(503) => "http_status_503",
            Self::HttpStatus(_) => "http_status",
            Self::HtmlMarker => "html_marker",
            Self::TlsHandshakeReset => "tls_handshake_reset",
        }
    }
}

impl fmt::Display for ChallengeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HttpStatus(code) => write!(f, "http_status({code})"),
            Self::HtmlMarker => f.write_str("html_marker"),
            Self::TlsHandshakeReset => f.write_str("tls_handshake_reset"),
        }
    }
}

/// HTML 挑战标记（仅在前 64KB、HTML/文本响应中匹配；具体短语避免误伤普通页面）。
pub const HTML_CHALLENGE_MARKERS: &[&str] = &[
    "just a moment...",
    "cf-chl-",
    "cf-browser-verification",
    "challenge-platform",
    "attention required! | cloudflare",
    "verify you are human",
    "checking your browser before accessing",
    "ddos-guard",
    "px-captcha",
];

/// 403/429/503 统一识别为 `ChallengeKind::HttpStatus`；429 在客户端另行归 `RateLimited` 并允许退避重试。
pub fn classify_status(status: u16) -> Option<ChallengeKind> {
    matches!(status, 403 | 429 | 503).then_some(ChallengeKind::HttpStatus(status))
}

/// 检测 HTML 挑战页；非 HTML/文本或空响应返回 `None`。
pub fn detect_html_challenge(body: &str, content_type: &str) -> Option<ChallengeKind> {
    let ct = content_type.to_ascii_lowercase();
    let html_like =
        ct.is_empty() || ct.contains("html") || ct.contains("xml") || ct.contains("text/plain");
    if !html_like || body.is_empty() {
        return None;
    }
    // 中文页面在 64KB 边界常落在多字节字符中间，必须按字符边界截断，禁止直接字节切片。
    let mut end = body.len().min(64 * 1024);
    while end > 0 && !body.is_char_boundary(end) {
        end -= 1;
    }
    let head = body.get(..end).unwrap_or(body);
    let lower = head.to_ascii_lowercase();
    if HTML_CHALLENGE_MARKERS
        .iter()
        .any(|marker| lower.contains(marker))
    {
        Some(ChallengeKind::HtmlMarker)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportFailure {
    Timeout,
    ConnectTimeout,
    Dns,
    Tls,
    TlsHandshakeReset,
    Proxy,
    Network,
}

/// 传输错误分类：TLS 握手阶段的 reset/eof/closed 归 `Challenge(TlsHandshakeReset)`（不重试）；
/// 普通 HTTP 连接 reset 仍归 `Network`（可重试）。
pub fn classify_transport(
    scheme_https: bool,
    is_timeout: bool,
    is_connect: bool,
    messages: &[String],
) -> TransportFailure {
    let low = messages.join(" | ").to_ascii_lowercase();
    let connect_timeout_like = low.contains("connect timed out")
        || low.contains("connection timed out")
        || low.contains("connect timeout")
        || low.contains("tcp connect")
        || low.contains("dns timeout");
    if is_timeout {
        return if is_connect || connect_timeout_like {
            TransportFailure::ConnectTimeout
        } else {
            TransportFailure::Timeout
        };
    }
    if low.contains("proxy") {
        return TransportFailure::Proxy;
    }
    let dns_like = low.contains("dns")
        || low.contains("failed to lookup address")
        || low.contains("name or service not known")
        || low.contains("nodename nor servname")
        || low.contains("no such host")
        || low.contains("resolve");
    if dns_like {
        return TransportFailure::Dns;
    }
    let reset_like = ["reset", "eof", "unexpected end", "closed", "broken pipe"]
        .iter()
        .any(|w| low.contains(w));
    let tls_like = low.contains("tls") || low.contains("handshake") || low.contains("certificate");
    if scheme_https && reset_like && (tls_like || is_connect) {
        return TransportFailure::TlsHandshakeReset;
    }
    if scheme_https && tls_like {
        return TransportFailure::Tls;
    }
    TransportFailure::Network
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_html_challenge_handles_multibyte_boundary_at_64k() {
        // 65534/65535 为 3 字节中文的前两字节，65536 落在字符内部。
        let mut body = "a".repeat(65_534);
        body.push('者');
        body.push_str("<html>普通页面</html>");
        assert_eq!(detect_html_challenge(&body, "text/html"), None);
        let mut challenge = body;
        challenge.push_str(" just a moment...");
        // 标记在 64KB 之后则不匹配（维持只看前 64KB 口径），不得 panic。
        assert_eq!(detect_html_challenge(&challenge, "text/html"), None);
        let mut near = "a".repeat(65_000);
        near.push_str("Just a moment...");
        near.push('者');
        assert_eq!(
            detect_html_challenge(&near, "text/html"),
            Some(ChallengeKind::HtmlMarker)
        );
    }
}
