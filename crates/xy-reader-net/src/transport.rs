//! `NetClient` 内部传输辅助：取消信号、头处理、读体截断、Retry-After 解析与错误链分类。

use std::sync::Arc;
use std::time::SystemTime;

use reqwest::header::{HeaderMap, RETRY_AFTER};
use tokio::sync::Notify;
use url::Url;
use xy_reader_model::SourceCancel;

use crate::challenge::{classify_transport, ChallengeKind, TransportFailure};
use crate::error::NetError;

pub(super) struct CancelSignal {
    pub cancel: SourceCancel,
    notify: Arc<Notify>,
}

impl CancelSignal {
    pub fn new(cancel: &SourceCancel) -> Self {
        let notify = Arc::new(Notify::new());
        let n = notify.clone();
        cancel.on_cancel(Box::new(move || n.notify_one()));
        Self {
            cancel: cancel.clone(),
            notify,
        }
    }

    pub async fn wait(&self) {
        if self.cancel.is_cancelled() {
            return;
        }
        self.notify.notified().await;
    }
}

/// 重定向循环/坏 Location/非法 URL 属结构性错误，不按瞬时网络错误重试。
pub(super) fn is_protocol_error(err: &NetError) -> bool {
    const PREFIXES: [&str; 4] = [
        "too_many_redirects",
        "redirect_without_location",
        "bad_redirect_location",
        "invalid_url",
    ];
    PREFIXES.iter().any(|p| err.message.starts_with(p))
}

pub(super) fn is_redirect(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

pub(super) fn origin(url: &Url) -> String {
    format!(
        "{}://{}:{}",
        url.scheme(),
        url.host_str().unwrap_or(""),
        url.port_or_known_default().unwrap_or(0)
    )
}

pub(super) fn safe_url(url: &Url) -> String {
    let mut u = url.clone();
    let _ = u.set_username("");
    let _ = u.set_password(None);
    u.to_string()
}

pub(super) fn header_values(map: &HeaderMap, name: reqwest::header::HeaderName) -> Vec<String> {
    map.get_all(name)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(str::to_string)
        .collect()
}

pub(super) fn collect_headers(map: &HeaderMap) -> Vec<(String, String)> {
    map.iter()
        .filter_map(|(k, v)| {
            v.to_str()
                .ok()
                .map(|s| (k.as_str().to_string(), s.to_string()))
        })
        .collect()
}

pub(super) async fn read_capped(
    resp: &mut reqwest::Response,
    max_bytes: usize,
) -> Result<(Vec<u8>, bool), reqwest::Error> {
    let mut buf = Vec::new();
    let mut truncated = false;
    while let Some(chunk) = resp.chunk().await? {
        let remain = max_bytes.saturating_sub(buf.len());
        if remain == 0 {
            truncated = true;
            break;
        }
        if chunk.len() > remain {
            buf.extend_from_slice(&chunk[..remain]);
            truncated = true;
            break;
        }
        buf.extend_from_slice(&chunk);
    }
    Ok((buf, truncated))
}

pub(super) fn parse_retry_after(headers: &HeaderMap) -> Option<u64> {
    let value = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    if let Ok(secs) = value.parse::<u64>() {
        return Some(secs.saturating_mul(1000));
    }
    let date = httpdate::parse_http_date(value).ok()?;
    match date.duration_since(SystemTime::now()) {
        Ok(d) => Some(d.as_millis() as u64),
        Err(_) => Some(0),
    }
}

pub(super) fn map_transport_error(url: &Url, err: &reqwest::Error) -> NetError {
    let mut messages = vec![err.to_string()];
    let mut source = std::error::Error::source(err);
    while let Some(cause) = source {
        messages.push(cause.to_string());
        source = cause.source();
    }
    let https = url.scheme() == "https";
    match classify_transport(https, err.is_timeout(), err.is_connect(), &messages) {
        TransportFailure::Timeout => NetError::timeout("request timeout"),
        TransportFailure::ConnectTimeout => NetError::connect_timeout("connect timeout"),
        TransportFailure::Dns => NetError::dns(messages.join(": ")),
        TransportFailure::Tls => NetError::tls(messages.join(": ")),
        TransportFailure::TlsHandshakeReset => NetError::challenge(
            ChallengeKind::TlsHandshakeReset,
            format!("tls handshake reset: {}", messages.join(": ")),
            None,
        ),
        TransportFailure::Proxy => NetError::proxy(messages.join(": ")),
        TransportFailure::Network => NetError::network(messages.join(": ")),
    }
}
