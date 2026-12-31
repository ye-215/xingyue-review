//! 搜索会话执行器（`XY-ADR-0020`、`XY-PLAN-030` Phase 1）：
//! 固定 `C_eff` 个异步 worker 从队列取源；软截止 `Running -> Draining -> Paused`，父取消 `Stopped`；
//! 结果事件即时进入有界队列，进度用独立原子计数；旧 `search_batch` 作为兼容 shim 复用本模块。

mod options;
mod plan;
mod worker;

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::task::JoinSet;
use xy_reader_model::{
    BookSource, ScopedCancel, SearchEvent, SearchProgressSnapshot, SearchResumeState, SearchRound,
    SearchSessionOutcome, SearchSessionPhase, SourceCancel,
};

use crate::engine::SourceEngine;
use crate::event_queue::{FailureRing, SearchEventQueue, SessionCounters};
use crate::policy;
use crate::scheduler::wait_cancelled;
use crate::search_batch::SourceRunResult;
use crate::search_session::plan::{assemble_result, build_jobs};
use crate::search_session::worker::{drain_events, spawn_worker, JobQueue};

pub use options::SearchSessionOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StopReason {
    Completed,
    Paused,
    ParentCancel,
    HardTimeout,
}

#[derive(Debug, Clone)]
pub(crate) struct RunRecord {
    pub(crate) input_index: usize,
    pub(crate) run: SourceRunResult,
}

#[derive(Debug, Clone)]
pub(crate) struct SessionRunOutput {
    pub(crate) outcome: SearchSessionOutcome,
    pub(crate) runs: Vec<RunRecord>,
    pub(crate) stop_reason: StopReason,
}

impl SourceEngine {
    /// 新会话入口：运行到完成、软截止暂停或父取消停止；事件同步回调，结果立即上报。
    pub async fn search_session(
        self: &Arc<Self>,
        sources: &[BookSource],
        query: &str,
        options: &SearchSessionOptions,
        resume: Option<&SearchResumeState>,
        cancel: &SourceCancel,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> SearchSessionOutcome {
        self.search_session_internal(sources, query, options, resume, cancel, on_event, None)
            .await
            .outcome
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn search_session_internal(
        self: &Arc<Self>,
        sources: &[BookSource],
        query: &str,
        options: &SearchSessionOptions,
        resume: Option<&SearchResumeState>,
        cancel: &SourceCancel,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
        hard_timeout_ms: Option<u64>,
    ) -> SessionRunOutput {
        let scoped = ScopedCancel::new(&self.scope, cancel);
        let session_cancel = scoped.token();
        let mut query = query.trim().to_string();
        if query.is_empty() {
            if let Some(restored) = resume.map(|r| r.query.trim()).filter(|q| !q.is_empty()) {
                query = restored.to_string();
            }
        }
        let round = resume.map(|r| r.round).unwrap_or(options.round);
        let deferred_keys: Vec<String> = match resume {
            Some(r) => r.deferred_source_keys.clone(),
            None => options.deferred_source_keys.clone(),
        };
        let mut immediate_failures = Vec::new();
        let jobs = build_jobs(sources, resume, &mut immediate_failures);
        let total = jobs.len();
        let timeout_ms = options
            .timeout_ms
            .filter(|ms| *ms > 0)
            .unwrap_or(policy::NORMAL_SEARCH_SOURCE_TIMEOUT_MS)
            .max(1);
        let capacity = options
            .result_queue_capacity
            .unwrap_or(policy::RESULT_QUEUE_CAPACITY_DEFAULT);
        let counters = Arc::new(SessionCounters::new(total, deferred_keys.len()));
        let round2_total = if round == SearchRound::Second && options.round2_total == 0 {
            total
        } else {
            options.round2_total
        };
        counters.set_round2(options.round2_scanned, round2_total);
        let events = Arc::new(SearchEventQueue::new(capacity));
        let ring = FailureRing::new(256);
        let initial_snapshot = counters.snapshot();
        on_event(SearchEvent::Progress {
            snapshot: initial_snapshot.clone(),
        });
        let mut last_snapshot: Option<SearchProgressSnapshot> = Some(initial_snapshot);

        let queue = Arc::new(JobQueue::new(jobs));
        let mut join_set: JoinSet<Vec<RunRecord>> = JoinSet::new();
        let notify = Arc::new(Notify::new());
        let mut all_records: Vec<RunRecord> = Vec::new();
        let mut phase = SearchSessionPhase::Running;
        let mut stop_reason = StopReason::Completed;

        let worker_limit = options
            .max_concurrency
            .unwrap_or(policy::SEARCH_CONCURRENCY_MAX)
            .max(1)
            .min(policy::SEARCH_CONCURRENCY_MAX);
        let worker_count = if total == 0 {
            0
        } else {
            policy::effective_search_concurrency(
                total,
                policy::SEARCH_NETWORK_MAX,
                worker_limit,
                self.config.low_memory,
            )
            .max(1)
        };
        if total > 0 && !session_cancel.is_cancelled() {
            let query = Arc::new(query.clone());
            let options = Arc::new(options.clone());
            for _ in 0..worker_count {
                spawn_worker(
                    &mut join_set,
                    self.clone(),
                    queue.clone(),
                    query.clone(),
                    options.clone(),
                    timeout_ms,
                    session_cancel.clone(),
                    counters.clone(),
                    events.clone(),
                    notify.clone(),
                );
            }
            let mut pause_signal = options.pause.clone();
            let mut deadline = options
                .soft_deadline_ms
                .filter(|ms| *ms > 0)
                .map(|ms| tokio::time::Instant::now() + Duration::from_millis(ms));
            let hard_deadline = hard_timeout_ms
                .filter(|ms| *ms > 0)
                .map(|ms| tokio::time::Instant::now() + Duration::from_millis(ms));
            let reason = loop {
                drain_events(&events, &counters, &ring, &mut last_snapshot, on_event);
                if session_cancel.is_cancelled() {
                    break StopReason::ParentCancel;
                }
                if join_set.is_empty() {
                    break if phase == SearchSessionPhase::Draining {
                        StopReason::Paused
                    } else {
                        StopReason::Completed
                    };
                }
                let soft_fut = async {
                    match deadline {
                        Some(at) => tokio::time::sleep_until(at).await,
                        None => std::future::pending::<()>().await,
                    }
                };
                let hard_fut = async {
                    match hard_deadline {
                        Some(at) => tokio::time::sleep_until(at).await,
                        None => std::future::pending::<()>().await,
                    }
                };
                let pause_fut = async {
                    match pause_signal.as_ref() {
                        Some(signal) => wait_cancelled(signal).await,
                        None => std::future::pending::<()>().await,
                    }
                };
                tokio::select! {
                    biased;
                    _ = wait_cancelled(&session_cancel) => {
                        break StopReason::ParentCancel;
                    }
                    _ = hard_fut, if hard_deadline.is_some() => {
                        break StopReason::HardTimeout;
                    }
                    _ = pause_fut, if pause_signal.is_some() => {
                        // 手动暂停：停止派发新源，在途任务收尾后进入 Paused（可继续）。
                        pause_signal = None;
                        if phase == SearchSessionPhase::Running {
                            phase = SearchSessionPhase::Draining;
                            counters.set_phase(SearchSessionPhase::Draining);
                            queue.stop_dispatch();
                            on_event(SearchEvent::PhaseChanged {
                                phase: SearchSessionPhase::Draining,
                                resume: None,
                            });
                        }
                    }
                    _ = soft_fut, if deadline.is_some() => {
                        deadline = None;
                        if phase == SearchSessionPhase::Running {
                            phase = SearchSessionPhase::Draining;
                            counters.set_phase(SearchSessionPhase::Draining);
                            queue.stop_dispatch();
                            on_event(SearchEvent::PhaseChanged {
                                phase: SearchSessionPhase::Draining,
                                resume: None,
                            });
                        }
                    }
                    maybe = join_set.join_next() => {
                        if let Some(Ok(records)) = maybe {
                            all_records.extend(records);
                        }
                    }
                    _ = notify.notified() => {}
                }
            };
            stop_reason = reason;
            match stop_reason {
                StopReason::Completed => {
                    phase = SearchSessionPhase::Completed;
                    counters.set_phase(SearchSessionPhase::Completed);
                    queue.stop_dispatch();
                }
                StopReason::Paused => {
                    phase = SearchSessionPhase::Paused;
                    counters.set_phase(SearchSessionPhase::Paused);
                    counters.set_deferred(deferred_keys.len());
                }
                StopReason::ParentCancel | StopReason::HardTimeout => {
                    session_cancel.cancel();
                    queue.stop_dispatch();
                    while let Some(result) = join_set.join_next().await {
                        if let Ok(records) = result {
                            all_records.extend(records);
                        }
                    }
                    counters.cancel_pending();
                    phase = SearchSessionPhase::Stopped;
                    counters.set_phase(SearchSessionPhase::Stopped);
                }
            }
        } else if session_cancel.is_cancelled() {
            stop_reason = StopReason::ParentCancel;
            counters.cancel_pending();
            phase = SearchSessionPhase::Stopped;
            counters.set_phase(SearchSessionPhase::Stopped);
        } else {
            phase = SearchSessionPhase::Completed;
            counters.set_phase(SearchSessionPhase::Completed);
        }
        drain_events(&events, &counters, &ring, &mut last_snapshot, on_event);

        all_records.sort_by_key(|record| record.input_index);
        let exclude_cancelled = matches!(
            stop_reason,
            StopReason::ParentCancel | StopReason::HardTimeout
        );
        let result = assemble_result(&all_records, &immediate_failures, exclude_cancelled);
        let snapshot = counters.snapshot();
        let resume_state = if phase == SearchSessionPhase::Paused {
            Some(SearchResumeState {
                remaining_source_keys: queue.remaining_keys(),
                deferred_source_keys: deferred_keys,
                round,
                query,
            })
        } else {
            None
        };
        on_event(SearchEvent::PhaseChanged {
            phase,
            resume: resume_state.clone(),
        });
        if last_snapshot.as_ref() != Some(&snapshot) {
            on_event(SearchEvent::Progress {
                snapshot: snapshot.clone(),
            });
        }
        on_event(SearchEvent::Final {
            result: result.clone(),
            snapshot: snapshot.clone(),
            resume: resume_state.clone(),
        });
        SessionRunOutput {
            outcome: SearchSessionOutcome {
                result,
                snapshot,
                resume: resume_state,
            },
            runs: all_records,
            stop_reason,
        }
    }
}
