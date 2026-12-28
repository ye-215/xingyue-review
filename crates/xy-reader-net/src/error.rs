//! 网络层错误：只暴露新引擎类型，不泄漏 reqwest/io 类型；可转为 `HttpFailure` 端口错误。

use std::fmt;

use xy_reader_model::ports::{HttpFailure, HttpFailureKind};

use crate::challenge::ChallengeKind;

#[derive(Debug, Clone, PartialEq)]
pub enum NetErrorKind {
    Network,
    Timeout,
    ConnectTimeout,
    Dns,
    Tls,
    Proxy,
    Cancelled,
    Challenge(ChallengeKind),
    RateLimited { retry_after_ms: Option<u64> },
    Unsupported(String),
}

impl NetErrorKind {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::ConnectTimeout => "connect_timeout",
            Self::Dns => "dns",
            Self::Tls => "tls",
            Self::Proxy => "proxy",
            Self::Cancelled => "cancelled",
            Self::Challenge(_) => "challenge",
            Self::RateLimited { .. } => "rate_limited",
            Self::Unsupported(_) => "unsupported",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetError {
    pub kind: NetErrorKind,
    pub message: String,
    pub status: Option<u16>,
}

impl NetError {
    pub fn network(message: impl Into<String>) -> Self {
        Self {
            kind: NetErrorKind::Network,
            message: message.into(),
            status: None,
        }
    }

    pub fn timeout(message: impl Into<String>) -> Self {
        Self {
            kind: NetErrorKind::Timeout,
            message: message.into(),
            status: None,
        }
    }

    pub fn connect_timeout(message: impl Into<String>) -> Self {
        Self {
            kind: NetErrorKind::ConnectTimeout,
            message: message.into(),
            status: None,
        }
    }

    pub fn dns(message: impl Into<String>) -> Self {
        Self {
            kind: NetErrorKind::Dns,
            message: message.into(),
            status: None,
        }
    }

    pub fn tls(message: impl Into<String>) -> Self {
        Self {
            kind: NetErrorKind::Tls,
            message: message.into(),
            status: None,
        }
    }

    pub fn proxy(message: impl Into<String>) -> Self {
        Self {
            kind: NetErrorKind::Proxy,
            message: message.into(),
            status: None,
        }
    }

    pub fn cancelled(message: impl Into<String>) -> Self {
        Self {
            kind: NetErrorKind::Cancelled,
            message: message.into(),
            status: None,
        }
    }

    pub fn challenge(kind: ChallengeKind, message: impl Into<String>, status: Option<u16>) -> Self {
        Self {
            kind: NetErrorKind::Challenge(kind),
            message: message.into(),
            status,
        }
    }

    pub fn rate_limited(
        retry_after_ms: Option<u64>,
        status: Option<u16>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind: NetErrorKind::RateLimited { retry_after_ms },
            message: message.into(),
            status,
        }
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            kind: NetErrorKind::Unsupported(message.clone()),
            message,
            status: None,
        }
    }

    pub fn is_challenge(&self) -> bool {
        matches!(self.kind, NetErrorKind::Challenge(_))
    }

    pub fn retry_after_ms(&self) -> Option<u64> {
        match &self.kind {
            NetErrorKind::RateLimited { retry_after_ms } => *retry_after_ms,
            _ => None,
        }
    }
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            NetErrorKind::Challenge(kind) => write!(f, "challenge({kind}): {}", self.message),
            NetErrorKind::RateLimited { retry_after_ms } => write!(
                f,
                "rate_limited(retry_after_ms={retry_after_ms:?}): {}",
                self.message
            ),
            NetErrorKind::Unsupported(reason) => write!(f, "unsupported({reason})"),
            other => write!(f, "{}: {}", other.name(), self.message),
        }
    }
}

impl std::error::Error for NetError {}

impl From<NetError> for HttpFailure {
    fn from(err: NetError) -> Self {
        let kind = match &err.kind {
            NetErrorKind::Network | NetErrorKind::Dns | NetErrorKind::Tls | NetErrorKind::Proxy => {
                HttpFailureKind::Network
            }
            NetErrorKind::Timeout | NetErrorKind::ConnectTimeout => HttpFailureKind::Timeout,
            NetErrorKind::Cancelled => HttpFailureKind::Cancelled,
            NetErrorKind::Challenge(_) => HttpFailureKind::Challenge,
            NetErrorKind::RateLimited { .. } => HttpFailureKind::RateLimited,
            NetErrorKind::Unsupported(_) => HttpFailureKind::Unsupported,
        };
        let mut failure = HttpFailure::new(kind, err.to_string());
        if let Some(status) = err.status {
            failure = failure.with_status(status);
        }
        failure
    }
}
