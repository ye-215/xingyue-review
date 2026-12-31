//! 换源搜索任务/预算/进度投影（`XY-PLAN-030` Phase 3）。

use crate::{
    ReadingError, SearchBooks, SearchEvent, SearchProgressSnapshot, SearchResumeState, SearchRound,
    SearchSessionLimits, SearchSessionPhase, SourceCancel, SourceErrorKind, SourceRequestContext,
};

/// 换源分轮/补齐预算（候选冻结值；桌面装配传入与 `xy-reader-source::policy` 一致的常量）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookSwitchRunLimits {
    pub first_source_timeout_ms: u64,
    pub first_soft_deadline_ms: u64,
    pub second_source_timeout_ms: u64,
    pub second_soft_deadline_ms: u64,
    pub enrich_timeout_ms: u64,
}

impl Default for BookSwitchRunLimits {
    fn default() -> Self {
        Self {
            first_source_timeout_ms: 15_000,
            first_soft_deadline_ms: 60_000,
            second_source_timeout_ms: 25_000,
            second_soft_deadline_ms: 30_000,
            enrich_timeout_ms: 30_000,
        }
    }
}

/// 换源搜索事件：引擎事件附带轮次，或首轮完成自动切换第二轮。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookSwitchEvent {
    Search {
        round: SearchRound,
        event: SearchEvent,
    },
    RoundChanged {
        round: SearchRound,
        deferred_source_keys: Vec<String>,
    },
}

/// UI 只读进度投影（桌面 Binder 只格式化该结构，不复制状态机）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BookSwitchProgress {
    pub round: SearchRound,
    pub phase: SearchSessionPhase,
    pub snapshot: SearchProgressSnapshot,
    pub first_snapshot: SearchProgressSnapshot,
    pub second_snapshot: Option<SearchProgressSnapshot>,
    pub deferred: usize,
    pub enrichment_pending: usize,
    pub enrichment_failed: usize,
    pub resume_available: bool,
}

/// 一次换源搜索运行（首次/继续）：同一任务内自动完成“首轮剩余 → 第二轮 deferred”衔接。
pub struct BookSwitchSearchTask {
    books: SearchBooks,
    query: String,
    round: SearchRound,
    resume: Option<SearchResumeState>,
    deferred_keys: Vec<String>,
    cancel: SourceCancel,
    limits: BookSwitchRunLimits,
}

impl BookSwitchSearchTask {
    pub(super) fn new(
        books: SearchBooks,
        query: String,
        round: SearchRound,
        resume: Option<SearchResumeState>,
        deferred_keys: Vec<String>,
        cancel: SourceCancel,
        limits: BookSwitchRunLimits,
    ) -> Self {
        Self {
            books,
            query,
            round,
            resume,
            deferred_keys,
            cancel,
            limits,
        }
    }

    pub fn cancel_token(&self) -> SourceCancel {
        self.cancel.clone()
    }

    pub fn run(
        self,
        on_event: &(dyn Fn(BookSwitchEvent) + Send + Sync),
    ) -> Result<(), ReadingError> {
        let mut round = self.round;
        let mut resume = self.resume;
        let mut deferred = self.deferred_keys;
        loop {
            let limits = if round == SearchRound::First {
                SearchSessionLimits {
                    timeout_ms: Some(self.limits.first_source_timeout_ms),
                    soft_deadline_ms: Some(self.limits.first_soft_deadline_ms),
                    round: SearchRound::First,
                    ..Default::default()
                }
            } else {
                SearchSessionLimits {
                    timeout_ms: Some(self.limits.second_source_timeout_ms),
                    soft_deadline_ms: Some(self.limits.second_soft_deadline_ms),
                    round: SearchRound::Second,
                    deferred_source_keys: deferred.clone(),
                    round2_total: deferred.len(),
                    ..Default::default()
                }
            };
            let ctx = SourceRequestContext {
                cancel: self.cancel.clone(),
                timeout_ms: 0,
                pause: None,
            };
            let outcome = self.books.execute_session_with_limits(
                &self.query,
                &ctx,
                resume.as_ref(),
                &limits,
                &|event| {
                    on_event(BookSwitchEvent::Search { round, event });
                },
            )?;
            if outcome.snapshot.phase != SearchSessionPhase::Completed {
                return Ok(());
            }
            if round == SearchRound::Second {
                return Ok(());
            }
            for failure in &outcome.result.failures {
                if (failure.timed_out || failure.kind == SourceErrorKind::Timeout)
                    && !failure.source_key.is_empty()
                    && !deferred.contains(&failure.source_key)
                {
                    deferred.push(failure.source_key.clone());
                }
            }
            if deferred.is_empty() {
                return Ok(());
            }
            on_event(BookSwitchEvent::RoundChanged {
                round: SearchRound::Second,
                deferred_source_keys: deferred.clone(),
            });
            round = SearchRound::Second;
            resume = Some(SearchResumeState {
                remaining_source_keys: Vec::new(),
                deferred_source_keys: deferred.clone(),
                round: SearchRound::Second,
                query: self.query.clone(),
            });
        }
    }
}

pub(super) fn snapshot_phase(
    snapshot: &SearchProgressSnapshot,
    fallback: SearchSessionPhase,
) -> SearchSessionPhase {
    match snapshot.phase {
        SearchSessionPhase::Running if snapshot.scanned == 0 && snapshot.total_sources == 0 => {
            fallback
        }
        phase => phase,
    }
}
