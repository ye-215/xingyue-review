//! 会话事件背压与独立进度计数（`XY-ADR-0020 §3.8`）。
//! - 结果事件进入有界队列：发送端非阻塞，满时按 `source_key`/`detail_key` 合并并淘汰最旧结果；
//! - 进度计数使用独立原子变量，不依赖结果队列是否丢数据；
//! - 失败明细使用独立环形缓冲，容量满时丢弃最旧诊断，不影响失败计数。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;

use xy_reader_model::{
    BookSearchResult, SearchEvent, SearchProgressSnapshot, SearchSessionPhase, SourceFailure,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QueuePush {
    pub accepted: bool,
    pub merged: bool,
    pub evicted: bool,
}

#[derive(Default)]
struct QueueState {
    events: VecDeque<SearchEvent>,
    result_count: usize,
    merged: usize,
    evicted: usize,
}

/// 有界会话事件队列：容量只约束 `SearchEvent::Result` 数量，控制事件始终保留。
pub struct SearchEventQueue {
    capacity: usize,
    state: Mutex<QueueState>,
}

impl SearchEventQueue {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            state: Mutex::new(QueueState::default()),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn push(&self, event: SearchEvent) -> QueuePush {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let SearchEvent::Result { item } = &event {
            if state.result_count >= self.capacity {
                if let Some(pos) = state.events.iter().position(|existing| {
                    matches!(existing, SearchEvent::Result { item: old } if same_result_key(old, item))
                }) {
                    state.events[pos] = event;
                    state.merged += 1;
                    return QueuePush {
                        accepted: true,
                        merged: true,
                        evicted: false,
                    };
                }
                if let Some(pos) = state
                    .events
                    .iter()
                    .position(|existing| matches!(existing, SearchEvent::Result { .. }))
                {
                    state.events.remove(pos);
                    state.result_count = state.result_count.saturating_sub(1);
                    state.evicted += 1;
                }
            }
            state.result_count += 1;
        }
        state.events.push_back(event);
        QueuePush {
            accepted: true,
            merged: false,
            evicted: false,
        }
    }

    pub fn drain(&self) -> Vec<SearchEvent> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.result_count = 0;
        state.events.drain(..).collect()
    }

    pub fn len(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .events
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn result_len(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .result_count
    }

    pub fn merged_count(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).merged
    }

    pub fn evicted_count(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).evicted
    }
}

fn same_result_key(a: &BookSearchResult, b: &BookSearchResult) -> bool {
    if !a.detail_key.is_empty() && a.detail_key == b.detail_key {
        return true;
    }
    !a.source_key.is_empty() && a.source_key == b.source_key
}

/// 失败明细环形缓冲：满时覆盖最旧失败，仅用于诊断摘要，不承担计数。
pub struct FailureRing {
    capacity: usize,
    inner: Mutex<FailureRingState>,
}

struct FailureRingState {
    items: VecDeque<SourceFailure>,
    dropped: usize,
}

impl FailureRing {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            inner: Mutex::new(FailureRingState {
                items: VecDeque::new(),
                dropped: 0,
            }),
        }
    }

    pub fn push(&self, failure: SourceFailure) {
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if state.items.len() >= self.capacity {
            state.items.pop_front();
            state.dropped += 1;
        }
        state.items.push_back(failure);
    }

    pub fn snapshot(&self) -> Vec<SourceFailure> {
        let state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        state.items.iter().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .items
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn dropped(&self) -> usize {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).dropped
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishKind {
    Success,
    Failed,
    Timeout,
    Cancelled,
}

fn phase_to_u8(phase: SearchSessionPhase) -> u8 {
    match phase {
        SearchSessionPhase::Running => 0,
        SearchSessionPhase::Draining => 1,
        SearchSessionPhase::Paused => 2,
        SearchSessionPhase::Stopped => 3,
        SearchSessionPhase::Completed => 4,
    }
}

fn decrement_saturating(value: &AtomicUsize) {
    let mut current = value.load(Ordering::SeqCst);
    while current > 0 {
        match value.compare_exchange(current, current - 1, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => break,
            Err(next) => current = next,
        }
    }
}

fn phase_from_u8(value: u8) -> SearchSessionPhase {
    match value {
        1 => SearchSessionPhase::Draining,
        2 => SearchSessionPhase::Paused,
        3 => SearchSessionPhase::Stopped,
        4 => SearchSessionPhase::Completed,
        _ => SearchSessionPhase::Running,
    }
}

/// 会话独立原子计数：worker 在开始/完成路径更新，UI/协调器任意时刻可读快照。
///
/// 写入侧用短锁串行并通过 `seq` 序号锁发布，读取侧按序号重试，保证同一快照内的
/// `scanned = success + failed + timeout` 与总源数守恒，避免逐字段读取撕裂。
pub struct SessionCounters {
    writer: Mutex<()>,
    seq: AtomicUsize,
    phase: AtomicU8,
    scanned: AtomicUsize,
    active: AtomicUsize,
    pending: AtomicUsize,
    success: AtomicUsize,
    failed: AtomicUsize,
    timeout: AtomicUsize,
    cancelled: AtomicUsize,
    deferred: AtomicUsize,
    round2_scanned: AtomicUsize,
    round2_total: AtomicUsize,
    round2_enabled: AtomicBool,
    total_sources: AtomicUsize,
}

impl SessionCounters {
    pub fn new(total_sources: usize, deferred: usize) -> Self {
        Self {
            writer: Mutex::new(()),
            seq: AtomicUsize::new(0),
            phase: AtomicU8::new(phase_to_u8(SearchSessionPhase::Running)),
            scanned: AtomicUsize::new(0),
            active: AtomicUsize::new(0),
            pending: AtomicUsize::new(total_sources),
            success: AtomicUsize::new(0),
            failed: AtomicUsize::new(0),
            timeout: AtomicUsize::new(0),
            cancelled: AtomicUsize::new(0),
            deferred: AtomicUsize::new(deferred),
            round2_scanned: AtomicUsize::new(0),
            round2_total: AtomicUsize::new(0),
            round2_enabled: AtomicBool::new(false),
            total_sources: AtomicUsize::new(total_sources),
        }
    }

    fn with_write(&self, update: impl FnOnce()) {
        let _guard = self
            .writer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.seq.fetch_add(1, Ordering::SeqCst);
        update();
        self.seq.fetch_add(1, Ordering::SeqCst);
    }

    pub fn mark_started(&self) {
        self.with_write(|| {
            decrement_saturating(&self.pending);
            self.active.fetch_add(1, Ordering::SeqCst);
        });
    }

    pub fn mark_finished(&self, kind: FinishKind) {
        self.with_write(|| {
            decrement_saturating(&self.active);
            if self.round2_enabled.load(Ordering::SeqCst) && kind != FinishKind::Cancelled {
                self.round2_scanned.fetch_add(1, Ordering::SeqCst);
            }
            match kind {
                FinishKind::Success => {
                    self.scanned.fetch_add(1, Ordering::SeqCst);
                    self.success.fetch_add(1, Ordering::SeqCst);
                }
                FinishKind::Failed => {
                    self.scanned.fetch_add(1, Ordering::SeqCst);
                    self.failed.fetch_add(1, Ordering::SeqCst);
                }
                FinishKind::Timeout => {
                    self.scanned.fetch_add(1, Ordering::SeqCst);
                    self.timeout.fetch_add(1, Ordering::SeqCst);
                }
                FinishKind::Cancelled => {
                    self.cancelled.fetch_add(1, Ordering::SeqCst);
                }
            }
        });
    }

    /// 用户停止：尚未派发的源计入 `cancelled`，`pending` 清零（总源数守恒）。
    pub fn cancel_pending(&self) {
        self.with_write(|| {
            let left = self.pending.swap(0, Ordering::SeqCst);
            if left > 0 {
                self.cancelled.fetch_add(left, Ordering::SeqCst);
            }
        });
    }

    pub fn set_phase(&self, phase: SearchSessionPhase) {
        self.with_write(|| {
            self.phase.store(phase_to_u8(phase), Ordering::SeqCst);
        });
    }

    pub fn set_deferred(&self, deferred: usize) {
        self.with_write(|| {
            self.deferred.store(deferred, Ordering::SeqCst);
        });
    }

    pub fn set_round2(&self, scanned: usize, total: usize) {
        self.with_write(|| {
            self.round2_scanned.store(scanned, Ordering::SeqCst);
            self.round2_total.store(total, Ordering::SeqCst);
            self.round2_enabled
                .store(scanned > 0 || total > 0, Ordering::SeqCst);
        });
    }

    pub fn snapshot(&self) -> SearchProgressSnapshot {
        let mut spins = 0usize;
        loop {
            let sequence = self.seq.load(Ordering::SeqCst);
            if sequence % 2 == 0 {
                let snapshot = SearchProgressSnapshot {
                    phase: phase_from_u8(self.phase.load(Ordering::SeqCst)),
                    scanned: self.scanned.load(Ordering::SeqCst),
                    active: self.active.load(Ordering::SeqCst),
                    pending: self.pending.load(Ordering::SeqCst),
                    success: self.success.load(Ordering::SeqCst),
                    failed: self.failed.load(Ordering::SeqCst),
                    timeout: self.timeout.load(Ordering::SeqCst),
                    cancelled: self.cancelled.load(Ordering::SeqCst),
                    deferred: self.deferred.load(Ordering::SeqCst),
                    round2_scanned: self.round2_scanned.load(Ordering::SeqCst),
                    round2_total: self.round2_total.load(Ordering::SeqCst),
                    total_sources: self.total_sources.load(Ordering::SeqCst),
                };
                if self.seq.load(Ordering::SeqCst) == sequence {
                    return snapshot;
                }
            }
            spins += 1;
            if spins % 64 == 0 {
                std::thread::yield_now();
            } else {
                std::hint::spin_loop();
            }
        }
    }
}

#[cfg(test)]
mod tests;
