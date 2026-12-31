//! 分层超时预算：内层超时与外层单源剩余预算同时生效，取 `min`（`XY-ADR-0020 §3.3`）。
//!
//! 本模块是纯计算，不读取时钟；调用方把 `elapsed_ms` 传入，便于单测与确定性回放。

use xy_reader_model::SearchTimeoutStage;

/// 单源预算快照：总预算与已消耗时间。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeoutBudget {
    pub source_budget_ms: u64,
    pub elapsed_ms: u64,
}

impl TimeoutBudget {
    pub fn new(source_budget_ms: u64, elapsed_ms: u64) -> Self {
        Self {
            source_budget_ms,
            elapsed_ms,
        }
    }

    /// 剩余预算，耗尽后饱和为 0。
    pub fn remaining_ms(&self) -> u64 {
        self.source_budget_ms.saturating_sub(self.elapsed_ms)
    }

    /// 实际截止 = min(当前源剩余预算, 内层阶段超时)。
    /// `inner_timeout_ms == 0` 表示内层不额外限制，直接使用源剩余预算。
    pub fn effective_ms(&self, inner_timeout_ms: u64) -> u64 {
        let remaining = self.remaining_ms();
        if remaining == 0 {
            0
        } else if inner_timeout_ms == 0 {
            remaining
        } else {
            remaining.min(inner_timeout_ms)
        }
    }

    pub fn exhausted(&self) -> bool {
        self.remaining_ms() == 0
    }

    /// 判定超时阶段：源预算耗尽统一记 `source_budget`，否则保留内层阶段。
    pub fn exhaustion_stage(&self, inner_stage: SearchTimeoutStage) -> SearchTimeoutStage {
        if self.exhausted() {
            SearchTimeoutStage::SourceBudget
        } else {
            inner_stage
        }
    }

    /// 某阶段超时后，源预算是否仍未耗尽；供阶段失败后决定是否继续下一阶段。
    pub fn has_remaining_after_stage(&self, stage_elapsed_ms: u64) -> bool {
        self.elapsed_ms.saturating_add(stage_elapsed_ms) < self.source_budget_ms
    }
}

/// 等价的纯函数入口：供不能构造 `TimeoutBudget` 的调用点直接计算。
pub fn effective_timeout_ms(source_remaining_ms: u64, inner_timeout_ms: u64) -> u64 {
    if source_remaining_ms == 0 {
        0
    } else if inner_timeout_ms == 0 {
        source_remaining_ms
    } else {
        source_remaining_ms.min(inner_timeout_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{
        HTTP_CONNECT_TIMEOUT_MS, HTTP_READ_TIMEOUT_MS, JS_TIMEOUT_DEFAULT_MS,
        NORMAL_SEARCH_SOURCE_TIMEOUT_MS, WEBVIEW_RULE_TIMEOUT_MS,
    };

    #[test]
    fn source_budget_wins_when_remaining_is_smaller() {
        let budget = TimeoutBudget::new(NORMAL_SEARCH_SOURCE_TIMEOUT_MS, 59_500);
        assert_eq!(budget.remaining_ms(), 500);
        assert_eq!(budget.effective_ms(HTTP_READ_TIMEOUT_MS), 500);
        assert_eq!(
            budget.exhaustion_stage(SearchTimeoutStage::Read),
            SearchTimeoutStage::Read
        );
        let exhausted = TimeoutBudget::new(NORMAL_SEARCH_SOURCE_TIMEOUT_MS, 60_000);
        assert_eq!(
            exhausted.exhaustion_stage(SearchTimeoutStage::Read),
            SearchTimeoutStage::SourceBudget
        );
    }

    #[test]
    fn inner_stage_wins_when_source_budget_is_larger() {
        let budget = TimeoutBudget::new(NORMAL_SEARCH_SOURCE_TIMEOUT_MS, 0);
        assert_eq!(
            budget.effective_ms(HTTP_CONNECT_TIMEOUT_MS),
            HTTP_CONNECT_TIMEOUT_MS
        );
        assert_eq!(
            budget.effective_ms(JS_TIMEOUT_DEFAULT_MS),
            JS_TIMEOUT_DEFAULT_MS
        );
        assert_eq!(
            budget.effective_ms(WEBVIEW_RULE_TIMEOUT_MS),
            WEBVIEW_RULE_TIMEOUT_MS
        );
        assert_eq!(
            budget.exhaustion_stage(SearchTimeoutStage::Connect),
            SearchTimeoutStage::Connect
        );
    }

    #[test]
    fn zero_inner_timeout_uses_source_remaining_and_zero_remaining_is_exhausted() {
        assert_eq!(effective_timeout_ms(60_000, 0), 60_000);
        let exhausted = TimeoutBudget::new(60_000, 60_000);
        assert!(exhausted.exhausted());
        assert_eq!(exhausted.effective_ms(15_000), 0);
        assert_eq!(exhausted.effective_ms(0), 0);
        assert_eq!(effective_timeout_ms(0, 15_000), 0);
        assert!(!exhausted.has_remaining_after_stage(1));
    }

    #[test]
    fn elapsed_beyond_budget_saturates_and_does_not_wrap() {
        let overshoot = TimeoutBudget::new(15_000, u64::MAX);
        assert_eq!(overshoot.remaining_ms(), 0);
        assert!(overshoot.exhausted());
        let near_limit = TimeoutBudget::new(15_000, 14_999);
        assert!(near_limit.has_remaining_after_stage(0));
        assert!(!near_limit.has_remaining_after_stage(2));
    }
}
