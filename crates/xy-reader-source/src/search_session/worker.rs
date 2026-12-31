//! 搜索会话 worker、队列与事件 drain（内部模块，供 `search_session.rs` 协调器使用）。

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::Notify;
use xy_reader_model::{
    BookSource, SearchEvent, SearchProgressSnapshot, SourceCancel, SourceErrorKind, SourceFailure,
};

use crate::engine::SourceEngine;
use crate::event_queue::{FailureRing, FinishKind, SearchEventQueue, SessionCounters};
use crate::failure::cancelled_failure;
use crate::health::HealthInput;
use crate::scheduler::wait_cancelled;
use crate::search_batch::SourceRunResult;
use crate::search_batch_runner::{run_one, OneRun};

use super::{RunRecord, SearchSessionOptions};

pub(super) struct SourceJob {
    pub(super) input_index: usize,
    pub(super) source: BookSource,
}

struct QueueState {
    items: VecDeque<SourceJob>,
    closed: bool,
}

/// 固定 worker 共享的源队列：弹出最后一个源后自动关闭；软截止调用 `stop_dispatch` 时保留剩余项。
pub(super) struct JobQueue {
    inner: Mutex<QueueState>,
    notify: Notify,
}

impl JobQueue {
    pub(super) fn new(items: Vec<SourceJob>) -> Self {
        let closed = items.is_empty();
        Self {
            inner: Mutex::new(QueueState {
                items: VecDeque::from(items),
                closed,
            }),
            notify: Notify::new(),
        }
    }

    pub(super) async fn pop(&self, cancel: &SourceCancel) -> Option<SourceJob> {
        loop {
            {
                let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                if state.closed {
                    return None;
                }
                if let Some(job) = state.items.pop_front() {
                    if state.items.is_empty() {
                        state.closed = true;
                        self.notify.notify_waiters();
                    }
                    return Some(job);
                }
            }
            tokio::select! {
                biased;
                _ = wait_cancelled(cancel) => return None,
                _ = self.notify.notified() => {}
                // 防 notify_waiters 与进入等待之间丢失唤醒；静态队列下正常不会走到等待。
                _ = tokio::time::sleep(Duration::from_millis(20)) => {}
            }
        }
    }

    pub(super) fn stop_dispatch(&self) {
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        state.closed = true;
        drop(state);
        self.notify.notify_waiters();
    }

    pub(super) fn remaining_keys(&self) -> Vec<String> {
        let state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        state
            .items
            .iter()
            .map(|job| job.source.source_url.clone())
            .collect()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_worker(
    join_set: &mut tokio::task::JoinSet<Vec<RunRecord>>,
    engine: Arc<SourceEngine>,
    queue: Arc<JobQueue>,
    query: Arc<String>,
    options: Arc<SearchSessionOptions>,
    timeout_ms: u64,
    cancel: SourceCancel,
    counters: Arc<SessionCounters>,
    events: Arc<SearchEventQueue>,
    notify: Arc<Notify>,
) {
    join_set.spawn(async move {
        worker_loop(
            engine, queue, query, options, timeout_ms, cancel, counters, events, notify,
        )
        .await
    });
}

#[allow(clippy::too_many_arguments)]
async fn worker_loop(
    engine: Arc<SourceEngine>,
    queue: Arc<JobQueue>,
    query: Arc<String>,
    options: Arc<SearchSessionOptions>,
    timeout_ms: u64,
    cancel: SourceCancel,
    counters: Arc<SessionCounters>,
    events: Arc<SearchEventQueue>,
    notify: Arc<Notify>,
) -> Vec<RunRecord> {
    let mut records = Vec::new();
    loop {
        if cancel.is_cancelled() {
            break;
        }
        let Some(job) = queue.pop(&cancel).await else {
            break;
        };
        counters.mark_started();
        let source_key = job.source.source_url.clone();
        let source_name = job.source.name.clone();
        let started = Instant::now();
        let run = tokio::select! {
            biased;
            _ = wait_cancelled(&cancel) => OneRun {
                items: Vec::new(),
                failure: Some(cancelled_failure("search", &source_key, &source_name)),
                timed_out: false,
            },
            run = run_one(
                engine.clone(),
                job.source.clone(),
                &query,
                options.page,
                &options.fallback_keys,
                options.explore_fallback,
                timeout_ms,
                &cancel,
            ) => run,
        };
        let elapsed = started.elapsed().as_millis() as u64;
        let kind = match &run.failure {
            None => FinishKind::Success,
            Some(f) if f.kind == SourceErrorKind::Cancelled => FinishKind::Cancelled,
            Some(f) if f.kind == SourceErrorKind::Timeout => FinishKind::Timeout,
            Some(_) => FinishKind::Failed,
        };
        let health_input = HealthInput::exempt(
            cancel.is_cancelled() || kind == FinishKind::Cancelled,
            engine.scope.is_offline(),
            engine.scope.is_background(),
        );
        let result_for_health: Result<(), &SourceFailure> = match &run.failure {
            Some(f) => Err(f),
            None => Ok(()),
        };
        engine
            .health
            .record(&source_key, result_for_health, elapsed, health_input);
        counters.mark_finished(kind);
        for item in &run.items {
            events.push(SearchEvent::Result { item: item.clone() });
        }
        events.push(SearchEvent::SourceFinished {
            source_key: source_key.clone(),
            succeeded: run.failure.is_none(),
            result_count: run.items.len(),
            failure: run.failure.clone(),
        });
        notify.notify_one();
        records.push(RunRecord {
            input_index: job.input_index,
            run: SourceRunResult {
                source_key,
                source_name,
                items: run.items,
                failure: run.failure,
                elapsed_ms: elapsed,
                timed_out: run.timed_out,
            },
        });
    }
    records
}

/// 把所有 worker 已入队事件同步上报；进度快照只在计数变化时发一次。
pub(super) fn drain_events(
    events: &SearchEventQueue,
    counters: &SessionCounters,
    ring: &FailureRing,
    last_snapshot: &mut Option<SearchProgressSnapshot>,
    on_event: &(dyn Fn(SearchEvent) + Send + Sync),
) {
    for event in events.drain() {
        if let SearchEvent::SourceFinished {
            failure: Some(failure),
            ..
        } = &event
        {
            ring.push(failure.clone());
        }
        on_event(event);
    }
    let snapshot = counters.snapshot();
    if last_snapshot.as_ref() != Some(&snapshot) {
        *last_snapshot = Some(snapshot.clone());
        on_event(SearchEvent::Progress { snapshot });
    }
}
