//! `concurrentRate` 兼容解析（`XY-PLAN-013 §5.4`）：支持 `N/ms`（并发数/间隔毫秒）与纯毫秒。
//! 仅内存对象与单测，不改 DB（`book_sources.concurrent_rate` 仍 INTEGER，1.0 后统一定论）。
//! 实际每源/每 host 并发与间隔等待由 E5 调度器按本解析结果执行，网络层不持有跨 JS 的许可。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConcurrentRate {
    /// `"3/1000"`：最多 3 个并发请求，间隔 1000ms。
    Ratio { concurrency: u32, interval_ms: u64 },
    /// `"500"`：串行，间隔 500ms。
    Interval { interval_ms: u64 },
}

impl ConcurrentRate {
    /// 空串/空白 → `None`；`N/ms` 要求两个正整数；纯数字要求为正整数；非法格式返回 `None`（调用方保留原串诊断）。
    pub fn parse(raw: &str) -> Option<Self> {
        let text = raw.trim();
        if text.is_empty() {
            return None;
        }
        if let Some((left, right)) = text.split_once('/') {
            if right.contains('/') {
                return None;
            }
            let concurrency: u32 = left.trim().parse().ok()?;
            let interval_ms: u64 = right.trim().parse().ok()?;
            if concurrency == 0 || interval_ms == 0 {
                return None;
            }
            return Some(Self::Ratio {
                concurrency,
                interval_ms,
            });
        }
        let interval_ms: u64 = text.parse().ok()?;
        if interval_ms == 0 {
            return None;
        }
        Some(Self::Interval { interval_ms })
    }

    pub fn concurrency(self) -> u32 {
        match self {
            Self::Ratio { concurrency, .. } => concurrency,
            Self::Interval { .. } => 1,
        }
    }

    pub fn interval_ms(self) -> u64 {
        match self {
            Self::Ratio { interval_ms, .. } | Self::Interval { interval_ms } => interval_ms,
        }
    }
}
