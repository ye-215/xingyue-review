//! 缓存队列内部状态（XY-PLAN-025 Phase 3，仅 App 内部使用）。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub(super) const MAX_RETRIES: u8 = 2;

use xy_reader_model::{
    Book, BookRepository, CacheConnectivityPort, CacheJobPriority, CacheRangeMode,
    CacheTaskSnapshot, CacheTaskState, Chapter, ChapterContentPort, ChapterRepository, Clock,
    ReadingError, SettingsRepository,
};

pub(super) struct Deps {
    pub content: Arc<dyn ChapterContentPort>,
    pub books: Arc<dyn BookRepository>,
    pub chapters: Arc<dyn ChapterRepository>,
    pub settings: Arc<dyn SettingsRepository>,
    #[allow(dead_code)]
    pub clock: Arc<dyn Clock>,
    pub connectivity: Arc<dyn CacheConnectivityPort>,
    pub retry_backoff_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ManualJobState {
    Waiting,
    Downloading,
    Cached,
    Failed,
}

pub(super) struct ManualState {
    pub(super) active: bool,
    pub(super) paused: bool,
    pub(super) total: usize,
    pub(super) range_mode: CacheRangeMode,
    pub(super) start_index: i64,
    pub(super) end_index: i64,
    pub(super) jobs: HashMap<String, ManualJobState>,
}

impl Default for ManualState {
    fn default() -> Self {
        Self {
            active: false,
            paused: false,
            total: 0,
            range_mode: CacheRangeMode::AfterCurrent,
            start_index: 0,
            end_index: 0,
            jobs: HashMap::new(),
        }
    }
}

#[derive(Clone)]
pub(super) struct CacheJob {
    pub(super) key: String,
    pub(super) book: Book,
    pub(super) chapter: Chapter,
    pub(super) priority: CacheJobPriority,
    pub(super) auto_priority: Option<CacheJobPriority>,
    pub(super) manual: bool,
    pub(super) attempts: u8,
    pub(super) seq: u64,
}

pub(super) struct QueueState {
    pub(super) shutdown: bool,
    pub(super) seq: u64,
    pub(super) jobs: Vec<CacheJob>,
    pub(super) in_flight: HashSet<String>,
    pub(super) done_keys: HashSet<String>,
    pub(super) triggered: HashSet<String>,
    pub(super) manual: ManualState,
    pub(super) failed_jobs: HashMap<String, CacheJob>,
}

impl QueueState {
    pub(super) fn new() -> Self {
        Self {
            shutdown: false,
            seq: 0,
            jobs: Vec::new(),
            in_flight: HashSet::new(),
            done_keys: HashSet::new(),
            triggered: HashSet::new(),
            manual: ManualState::default(),
            failed_jobs: HashMap::new(),
        }
    }

    pub(super) fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    pub(super) fn snapshot_locked(&self) -> CacheTaskSnapshot {
        let mut cached = 0;
        let mut downloading = 0;
        let mut waiting = 0;
        let mut failed = 0;
        for status in self.manual.jobs.values() {
            match status {
                ManualJobState::Waiting => waiting += 1,
                ManualJobState::Downloading => downloading += 1,
                ManualJobState::Cached => cached += 1,
                ManualJobState::Failed => failed += 1,
            }
        }
        let state = if self.manual.active {
            if self.manual.paused {
                if downloading > 0 {
                    CacheTaskState::Pausing
                } else {
                    CacheTaskState::Paused
                }
            } else if waiting + downloading > 0 {
                CacheTaskState::Running
            } else {
                CacheTaskState::Idle
            }
        } else {
            CacheTaskState::Idle
        };
        CacheTaskSnapshot {
            state,
            total: self.manual.total,
            cached,
            downloading,
            waiting,
            failed,
            missing: self.manual.total.saturating_sub(cached),
            range_mode: self.manual.range_mode,
            start_index: self.manual.start_index,
            end_index: self.manual.end_index,
        }
    }
}

pub(super) fn job_key(book_id: &str, chapter: &Chapter) -> String {
    format!("{book_id}:{}", chapter.chapter_index)
}

pub(super) fn effective_priority(job: &CacheJob) -> CacheJobPriority {
    let mut priority = if job.manual {
        Some(CacheJobPriority::Manual)
    } else {
        None
    };
    if let Some(auto) = job.auto_priority {
        priority = Some(priority.map_or(auto, |current| current.min(auto)));
    }
    priority.unwrap_or(CacheJobPriority::Prefetch)
}

pub(super) fn enqueue_auto_locked(
    state: &mut QueueState,
    book: &Book,
    chapter: Chapter,
    priority: CacheJobPriority,
) {
    let key = job_key(&book.id, &chapter);
    if state.in_flight.contains(&key) || state.done_keys.contains(&key) {
        return;
    }
    if let Some(job) = state.jobs.iter_mut().find(|job| job.key == key) {
        job.auto_priority = Some(job.auto_priority.map_or(priority, |old| old.min(priority)));
        job.priority = effective_priority(job);
        return;
    }
    let seq = state.next_seq();
    state.jobs.push(CacheJob {
        key,
        book: book.clone(),
        chapter,
        priority,
        auto_priority: Some(priority),
        manual: false,
        attempts: 0,
        seq,
    });
}

pub(super) fn select_next_job(state: &mut QueueState) -> Option<CacheJob> {
    let index = state
        .jobs
        .iter()
        .enumerate()
        .filter(|(_, job)| !(job.manual && job.auto_priority.is_none() && state.manual.paused))
        .min_by_key(|(_, job)| (job.priority, job.seq))
        .map(|(index, _)| index)?;
    let job = state.jobs.remove(index);
    state.in_flight.insert(job.key.clone());
    if let Some(status) = state.manual.jobs.get_mut(&job.key) {
        if *status == ManualJobState::Waiting || job.manual {
            *status = ManualJobState::Downloading;
        }
    }
    Some(job)
}

pub(super) fn is_retryable(error: &ReadingError) -> bool {
    matches!(
        error,
        ReadingError::SourceFailed { failure } if failure.retryable
    )
}
