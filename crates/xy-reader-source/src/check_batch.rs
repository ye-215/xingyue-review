//! 书源批量校验执行器（`XY-ADR-0020 §3.6`、`XY-PLAN-030` Phase 4）。
//!
//! 调度：固定 `C_eff` 个异步任务（桌面 8 / 低配 4 / 上限 16）从队列取源，共享现有 runtime 许可，
//! 不新建线程池；请求走 `RequestClass::Check` 独立 host gate 2；单源 180s 各阶段共享，软截止 600s。
//! 每完成一源立即回调 `Result`；软截止后进入 Draining，不派发新源，在途完成即 `Paused` 并返回剩余。

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinSet;
use xy_reader_model::{
    BookSource, ScopedCancel, SearchSessionPhase, SourceCancel, SourceCheckEvent,
    SourceCheckOutcome, SourceCheckProgressSnapshot, SourceCheckResult, SourceCheckResumeState,
    SourceCheckSessionLimits, SourceCheckStatus,
};

use crate::check_source::check_one;
use crate::engine::SourceEngine;
use crate::pipeline::fetch::with_check_fetch_class;
use crate::policy;
use crate::scheduler::wait_cancelled;

impl SourceEngine {
    /// 书源校验会话：完成 / 软截止 Paused（返回剩余队列） / 父取消 Stopped；结果即时回调。
    pub async fn check_sources_session(
        self: &Arc<Self>,
        sources: &[BookSource],
        limits: &SourceCheckSessionLimits,
        resume: Option<&SourceCheckResumeState>,
        cancel: &SourceCancel,
        on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> SourceCheckOutcome {
        let scoped = ScopedCancel::new(&self.scope, cancel);
        let session_cancel = scoped.token();
        let budget_ms = limits
            .timeout_ms
            .filter(|ms| *ms > 0)
            .unwrap_or(policy::CHECK_SOURCE_TIMEOUT_MS)
            .max(1);
        let soft_deadline_ms = limits
            .soft_deadline_ms
            .unwrap_or(policy::CHECK_SOFT_DEADLINE_MS);
        let total = resume.map(|r| r.total).unwrap_or(sources.len());
        let mut scanned = resume.map(|r| r.scanned).unwrap_or(0);
        let mut passed = resume.map(|r| r.passed).unwrap_or(0);
        let mut failed = resume.map(|r| r.failed).unwrap_or(0);
        let mut cancelled = resume.map(|r| r.cancelled).unwrap_or(0);

        let wanted: Vec<String> = match resume {
            Some(r) => r.remaining_source_keys.clone(),
            None => sources
                .iter()
                .map(|source| source.source_url.clone())
                .collect(),
        };
        let by_key: HashMap<&str, &BookSource> = sources
            .iter()
            .map(|source| (source.source_url.as_str(), source))
            .collect();
        let mut queue: VecDeque<BookSource> = VecDeque::new();
        for key in &wanted {
            if let Some(source) = by_key.get(key.as_str()) {
                if !queue.iter().any(|s| s.source_url == *key) {
                    queue.push_back((*source).clone());
                }
            }
        }
        let order: HashMap<String, usize> = sources
            .iter()
            .enumerate()
            .map(|(i, s)| (s.source_url.clone(), i))
            .collect();
        let device_limit = limits.max_concurrency.unwrap_or(usize::MAX).max(1);
        let worker_limit = policy::effective_check_concurrency(
            queue.len().max(1),
            device_limit,
            self.config.low_memory,
        )
        .max(1);

        let snapshot = |phase, scanned, passed, failed, cancelled, active, pending| {
            SourceCheckProgressSnapshot {
                phase,
                scanned,
                passed,
                failed,
                cancelled,
                active,
                pending,
                total,
            }
        };
        let mut phase = SearchSessionPhase::Running;
        let initial = snapshot(phase, scanned, passed, failed, cancelled, 0, queue.len());
        on_event(SourceCheckEvent::Progress {
            snapshot: initial.clone(),
        });

        let mut results: Vec<SourceCheckResult> = Vec::new();
        let mut join_set: JoinSet<SourceCheckResult> = JoinSet::new();
        let mut deadline = (soft_deadline_ms > 0)
            .then(|| tokio::time::Instant::now() + Duration::from_millis(soft_deadline_ms));
        let mut resume_out: Option<SourceCheckResumeState> = None;
        let mut stopped = false;

        let dispatch = |join_set: &mut JoinSet<SourceCheckResult>,
                        queue: &mut VecDeque<BookSource>,
                        worker_limit: usize| {
            while join_set.len() < worker_limit {
                let Some(source) = queue.pop_front() else {
                    break;
                };
                let engine = self.clone();
                let cancel = session_cancel.clone();
                join_set.spawn(with_check_fetch_class(async move {
                    check_one(&engine, &source, &cancel, budget_ms).await
                }));
            }
        };
        if !session_cancel.is_cancelled() {
            dispatch(&mut join_set, &mut queue, worker_limit);
        }
        loop {
            if session_cancel.is_cancelled() {
                stopped = true;
                break;
            }
            if join_set.is_empty() {
                break;
            }
            let soft = async {
                match deadline {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending::<()>().await,
                }
            };
            tokio::select! {
                biased;
                _ = wait_cancelled(&session_cancel) => {
                    stopped = true;
                    break;
                }
                _ = soft, if deadline.is_some() => {
                    deadline = None;
                    if phase == SearchSessionPhase::Running {
                        phase = SearchSessionPhase::Draining;
                        on_event(SourceCheckEvent::PhaseChanged {
                            phase,
                            resume: None,
                        });
                        on_event(SourceCheckEvent::Progress {
                            snapshot: snapshot(
                                phase, scanned, passed, failed, cancelled,
                                join_set.len(), queue.len(),
                            ),
                        });
                    }
                }
                joined = join_set.join_next() => {
                    let Some(Ok(result)) = joined else { continue; };
                    match result.status {
                        SourceCheckStatus::Passed => { passed += 1; scanned += 1; }
                        SourceCheckStatus::Failed => { failed += 1; scanned += 1; }
                        SourceCheckStatus::Cancelled => { cancelled += 1; scanned += 1; }
                    }
                    results.push(result.clone());
                    on_event(SourceCheckEvent::Result { result });
                    on_event(SourceCheckEvent::Progress {
                        snapshot: snapshot(
                            phase, scanned, passed, failed, cancelled,
                            join_set.len(), queue.len(),
                        ),
                    });
                    if phase == SearchSessionPhase::Running {
                        dispatch(&mut join_set, &mut queue, worker_limit);
                    }
                }
            }
        }
        if stopped {
            session_cancel.cancel();
            while join_set.join_next().await.is_some() {}
            cancelled += queue.len() + join_set.len();
            queue.clear();
            phase = SearchSessionPhase::Stopped;
            cancelled = cancelled.max(total.saturating_sub(passed + failed));
            on_event(SourceCheckEvent::PhaseChanged {
                phase,
                resume: None,
            });
        } else if phase == SearchSessionPhase::Draining && !queue.is_empty() {
            phase = SearchSessionPhase::Paused;
            resume_out = Some(SourceCheckResumeState {
                remaining_source_keys: queue.iter().map(|s| s.source_url.clone()).collect(),
                scanned,
                passed,
                failed,
                cancelled,
                total,
            });
            on_event(SourceCheckEvent::PhaseChanged {
                phase,
                resume: resume_out.clone(),
            });
        } else {
            phase = SearchSessionPhase::Completed;
            on_event(SourceCheckEvent::PhaseChanged {
                phase,
                resume: None,
            });
        }
        results.sort_by_key(|r| order.get(&r.source_key).copied().unwrap_or(usize::MAX));
        let snapshot = snapshot(
            phase,
            scanned,
            passed,
            failed,
            cancelled,
            if phase == SearchSessionPhase::Running {
                worker_limit
            } else {
                0
            },
            queue.len(),
        );
        let outcome = SourceCheckOutcome {
            results,
            snapshot: snapshot.clone(),
            resume: resume_out,
        };
        on_event(SourceCheckEvent::Progress {
            snapshot: snapshot.clone(),
        });
        on_event(SourceCheckEvent::Final {
            outcome: outcome.clone(),
        });
        outcome
    }
}
