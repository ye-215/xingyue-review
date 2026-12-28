//! 重试与退避策略（`XY-PLAN-013 §5.4`）：`Challenge` 不自动重试；`RateLimited` 可退避重试；
//! 网络错误/超时仅对幂等方法按策略重试；重试不越过请求总 deadline。

use serde_json::Value;

use crate::error::{NetError, NetErrorKind};
use crate::transport::is_protocol_error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// 总尝试次数（>=1）；`1` 表示不重试。
    pub max_attempts: u8,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl RetryPolicy {
    pub fn single() -> Self {
        Self {
            max_attempts: 1,
            base_delay_ms: 0,
            max_delay_ms: 0,
        }
    }

    pub fn with_max_attempts(mut self, max_attempts: u8) -> Self {
        self.max_attempts = max_attempts.max(1);
        self
    }

    pub fn is_idempotent(method: &str) -> bool {
        matches!(
            method.trim().to_ascii_uppercase().as_str(),
            "GET" | "HEAD" | "OPTIONS"
        )
    }
}

/// URL options `retry` 映射：数字 n 表示额外重试 n 次（总尝试 n+1，clamp 1..=5）；
/// 布尔 `true`→2 次尝试、`false`→1 次；其它类型/负值/非数字字符串显式报错（调用方记 `Unsupported`）。
pub fn parse_retry_option(value: &Value) -> Result<u8, String> {
    let attempts = match value {
        Value::Number(n) => {
            let raw = n
                .as_i64()
                .ok_or_else(|| "retry must be a non-negative integer".to_string())?;
            if raw < 0 {
                return Err("retry must be a non-negative integer".to_string());
            }
            raw.saturating_add(1).clamp(1, 5) as u8
        }
        Value::Bool(true) => 2,
        Value::Bool(false) => 1,
        other => {
            return Err(format!(
            "retry value {other} is not supported (mapped: non-negative integer retries or bool)"
        ))
        }
    };
    Ok(attempts)
}

/// 第 `attempt_index` 次失败后的退避毫秒数（从 0 开始）；有 `Retry-After` 时优先使用并受 max 限制。
pub fn backoff_delay_ms(
    policy: &RetryPolicy,
    attempt_index: u32,
    retry_after_ms: Option<u64>,
) -> u64 {
    if let Some(ms) = retry_after_ms {
        return ms.min(policy.max_delay_ms);
    }
    let shift = attempt_index.min(8);
    policy
        .base_delay_ms
        .saturating_mul(1u64 << shift)
        .min(policy.max_delay_ms)
}

/// 错误是否应按策略重试：`Challenge` 永不自动重试；`RateLimited` 可退避；
/// 网络/DNS/代理仅在非协议错误且方法幂等时重试；超时仅幂等方法。
pub fn should_retry_error(err: &NetError, policy: &RetryPolicy, attempt: u8, method: &str) -> bool {
    if attempt >= policy.max_attempts {
        return false;
    }
    match &err.kind {
        NetErrorKind::Challenge(_) => false,
        NetErrorKind::RateLimited { .. } => true,
        NetErrorKind::Network | NetErrorKind::Dns | NetErrorKind::Proxy => {
            !is_protocol_error(err) && RetryPolicy::is_idempotent(method)
        }
        NetErrorKind::Timeout | NetErrorKind::ConnectTimeout => RetryPolicy::is_idempotent(method),
        NetErrorKind::Tls | NetErrorKind::Cancelled | NetErrorKind::Unsupported(_) => false,
    }
}
