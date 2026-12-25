//! 源健康度内存快照：只统计非取消、非离线/退后台的真实源质量失败；
//! Challenge/RateLimited 单独计数，不直接等同源质量失败（避免站点反爬把好源误罚）。

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use xy_reader_model::{SourceErrorKind, SourceFailure};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SourceHealth {
    pub source_key: String,
    pub successes: u64,
    pub failures: u64,
    pub consecutive_failures: u64,
    pub challenges: u64,
    pub rate_limited: u64,
    pub cancelled: u64,
    pub exempted: u64,
    pub last_kind: Option<String>,
    pub last_success_at_ms: Option<u64>,
    pub last_failure_at_ms: Option<u64>,
    pub avg_latency_ms: u64,
}

#[derive(Debug, Default)]
struct Inner {
    rows: HashMap<String, SourceHealth>,
    latencies: HashMap<String, (u64, u64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealthInput {
    pub cancelled: bool,
    pub offline: bool,
    pub background: bool,
}

impl HealthInput {
    pub fn exempt(cancelled: bool, offline: bool, background: bool) -> Self {
        Self {
            cancelled,
            offline,
            background,
        }
    }
}

pub struct HealthTracker {
    inner: Mutex<Inner>,
}

impl Default for HealthTracker {
    fn default() -> Self {
        Self::new()
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl HealthTracker {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
        }
    }

    /// 记录一次阶段结果；`latency_ms` 用于平滑延迟快照。
    pub fn record(
        &self,
        source_key: &str,
        result: Result<(), &SourceFailure>,
        latency_ms: u64,
        input: HealthInput,
    ) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let avg_latency_ms = {
            let total = g.latencies.entry(source_key.to_string()).or_insert((0, 0));
            total.0 += latency_ms;
            total.1 += 1;
            total.0 / total.1.max(1)
        };
        let row = g
            .rows
            .entry(source_key.to_string())
            .or_insert_with(|| SourceHealth {
                source_key: source_key.to_string(),
                ..Default::default()
            });
        row.avg_latency_ms = avg_latency_ms;
        let now = now_ms();
        match result {
            Ok(()) => {
                row.successes += 1;
                row.consecutive_failures = 0;
                row.last_success_at_ms = Some(now);
            }
            Err(failure) => {
                row.last_kind = Some(failure.kind.as_str().to_string());
                let kind = failure.kind;
                if input.cancelled || kind == SourceErrorKind::Cancelled {
                    row.cancelled += 1;
                    return;
                }
                if input.offline || input.background {
                    row.exempted += 1;
                    return;
                }
                match kind {
                    SourceErrorKind::Challenge => row.challenges += 1,
                    SourceErrorKind::RateLimited => row.rate_limited += 1,
                    SourceErrorKind::Network
                    | SourceErrorKind::Timeout
                    | SourceErrorKind::Rule
                    | SourceErrorKind::Parse
                    | SourceErrorKind::Script => {
                        row.failures += 1;
                        row.consecutive_failures += 1;
                        row.last_failure_at_ms = Some(now);
                    }
                    SourceErrorKind::Cancelled => {}
                    SourceErrorKind::Unsupported | SourceErrorKind::Platform => {}
                }
            }
        }
    }

    pub fn snapshot(&self, source_key: &str) -> Option<SourceHealth> {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .rows
            .get(source_key)
            .cloned()
    }

    pub fn all(&self) -> Vec<SourceHealth> {
        let mut rows: Vec<SourceHealth> = self
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .rows
            .values()
            .cloned()
            .collect();
        rows.sort_by(|a, b| a.source_key.cmp(&b.source_key));
        rows
    }

    pub fn clear(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.rows.clear();
        g.latencies.clear();
    }
}
