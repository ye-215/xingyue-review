//! 搜索会话选项（`XY-PLAN-030` Phase 1）。

use xy_reader_model::{SearchRound, SourceCancel};

use crate::policy;

#[derive(Debug, Clone)]
pub struct SearchSessionOptions {
    pub page: i64,
    pub fallback_keys: Vec<String>,
    pub explore_fallback: bool,
    /// `None` 使用策略冻结的普通搜索单源预算 60s。
    pub timeout_ms: Option<u64>,
    /// 软截止窗口；`None` 表示本次不设软截止（兼容旧 API/测试）。
    pub soft_deadline_ms: Option<u64>,
    /// 并发上限覆盖（兼容 shim/测试；仍受 N、24 配额与设备上限约束）。
    pub max_concurrency: Option<usize>,
    pub result_queue_capacity: Option<usize>,
    pub round: SearchRound,
    pub deferred_source_keys: Vec<String>,
    pub round2_scanned: usize,
    pub round2_total: usize,
    /// 手动暂停信号（P6-03 §4）：触发后不再派发新源，在途收尾后进入 Paused（可继续），与取消终态分离。
    pub pause: Option<SourceCancel>,
}

impl Default for SearchSessionOptions {
    fn default() -> Self {
        Self {
            page: 1,
            fallback_keys: Vec::new(),
            explore_fallback: true,
            timeout_ms: None,
            soft_deadline_ms: Some(policy::SEARCH_SOFT_DEADLINE_MS),
            max_concurrency: None,
            result_queue_capacity: None,
            round: SearchRound::First,
            deferred_source_keys: Vec::new(),
            round2_scanned: 0,
            round2_total: 0,
            pause: None,
        }
    }
}
