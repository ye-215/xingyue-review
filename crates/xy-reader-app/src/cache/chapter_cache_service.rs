//! 自动/手动章节缓存队列（XY-PLAN-025 Phase 3）。
//!
//! - App 层持有队列/优先级/去重/重试/暂停/取消/恢复状态，UI 只读快照；
//! - Windows 使用进程内工作池（2 个 worker）；Android 平台策略见 `xy-reader-platform::background`；
//! - 手动队列不跨进程持久化，退出停止未完成任务但已缓存正文保留。

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use xy_reader_model::{
    select_cache_chapters, Book, BookRepository, CacheConnectivityPort, CacheJobPriority,
    CacheRangeMode, CacheTaskSnapshot, Chapter, ChapterContentPort, ChapterRepository, Clock,
    ReadingError, SettingsRepository,
};

use super::chapter_cache_queue::{
    effective_priority, enqueue_auto_locked, job_key, CacheJob, Deps, ManualJobState, ManualState,
    QueueState,
};
use super::chapter_cache_worker::spawn_worker;

const DEFAULT_WORKER_COUNT: usize = 2;
const DEFAULT_RETRY_BACKOFF_MS: u64 = 80;

#[derive(Debug, Clone, Copy)]
pub struct ChapterCacheOptions {
    pub worker_count: usize,
    pub retry_backoff_ms: u64,
}

impl Default for ChapterCacheOptions {
    fn default() -> Self {
        Self {
            worker_count: DEFAULT_WORKER_COUNT,
            retry_backoff_ms: DEFAULT_RETRY_BACKOFF_MS,
        }
    }
}

#[derive(Clone)]
pub struct ChapterCacheService {
    inner: Arc<Inner>,
}

struct Inner {
    state: Arc<Mutex<QueueState>>,
    cv: Arc<Condvar>,
    deps: Arc<Deps>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Ok(mut state) = self.state.lock() {
            state.shutdown = true;
            self.cv.notify_all();
        }
    }
}

impl ChapterCacheService {
    pub fn new(
        content: Arc<dyn ChapterContentPort>,
        books: Arc<dyn BookRepository>,
        chapters: Arc<dyn ChapterRepository>,
        settings: Arc<dyn SettingsRepository>,
        clock: Arc<dyn Clock>,
        connectivity: Arc<dyn CacheConnectivityPort>,
    ) -> Self {
        Self::with_options(
            content,
            books,
            chapters,
            settings,
            clock,
            connectivity,
            ChapterCacheOptions::default(),
        )
    }

    pub fn with_options(
        content: Arc<dyn ChapterContentPort>,
        books: Arc<dyn BookRepository>,
        chapters: Arc<dyn ChapterRepository>,
        settings: Arc<dyn SettingsRepository>,
        clock: Arc<dyn Clock>,
        connectivity: Arc<dyn CacheConnectivityPort>,
        options: ChapterCacheOptions,
    ) -> Self {
        let state = Arc::new(Mutex::new(QueueState::new()));
        let cv = Arc::new(Condvar::new());
        let deps = Arc::new(Deps {
            content,
            books,
            chapters,
            settings,
            clock,
            connectivity,
            retry_backoff_ms: options.retry_backoff_ms,
        });
        let workers = options.worker_count.max(1);
        for _ in 0..workers {
            spawn_worker(state.clone(), cv.clone(), deps.clone());
        }
        Self {
            inner: Arc::new(Inner { state, cv, deps }),
        }
    }

    /// 阅读进度达到阈值后自动预取后续/前文正文；去重与缓存判断在后台 worker 完成。
    pub fn on_reading_progress(
        &self,
        book: &Book,
        chapter: &Chapter,
        chapters: &[Chapter],
        offset: i64,
        total_chars: usize,
    ) {
        let settings = match self.inner.deps.settings.load_cache_settings() {
            Ok(settings) => settings,
            Err(_) => return,
        };
        if !settings.auto_enabled || total_chars == 0 {
            return;
        }
        if settings.wifi_only && self.inner.deps.connectivity.is_wifi() != Some(true) {
            return;
        }
        let percent = (offset.max(0) as u128 * 100 / total_chars as u128) as u32;
        if percent < settings.threshold_percent {
            return;
        }
        let current_pos = match chapters.iter().position(|item| item.id == chapter.id) {
            Some(pos) => pos,
            None => return,
        };
        let trigger_key = format!("{}:{}", book.id, chapter.chapter_index);
        let Ok(mut state) = self.inner.state.lock() else {
            return;
        };
        if !state.triggered.insert(trigger_key) {
            return;
        }
        let mut jobs = Vec::new();
        for step in 1..=settings.prefetch_next as usize {
            if let Some(target) = chapters.get(current_pos + step) {
                if !target.is_volume {
                    jobs.push((target.clone(), CacheJobPriority::Next));
                }
            }
        }
        for step in 1..=settings.prefetch_prev as usize {
            if let Some(target) = current_pos
                .checked_sub(step)
                .and_then(|pos| chapters.get(pos))
            {
                if !target.is_volume {
                    jobs.push((target.clone(), CacheJobPriority::Prefetch));
                }
            }
        }
        for (target, priority) in jobs {
            enqueue_auto_locked(&mut state, book, target, priority);
        }
        self.inner.cv.notify_all();
    }

    pub fn start_manual_batch(
        &self,
        book_id: &str,
        range_mode: CacheRangeMode,
        start_index: i64,
        end_index: i64,
    ) -> Result<CacheTaskSnapshot, ReadingError> {
        let settings = self
            .inner
            .deps
            .settings
            .load_cache_settings()
            .unwrap_or_default();
        if settings.wifi_only && self.inner.deps.connectivity.is_wifi() != Some(true) {
            return Err(ReadingError::InvalidInput(
                "仅 Wi-Fi 缓存已开启，当前网络不可用于批量缓存".into(),
            ));
        }
        let book = self
            .inner
            .deps
            .books
            .get_book(book_id)?
            .ok_or_else(|| ReadingError::BookNotFound(book_id.to_string()))?;
        let chapters = self.inner.deps.chapters.list_chapters(book_id)?;
        let selected = select_cache_chapters(&chapters, range_mode, start_index, end_index);
        if selected.is_empty() {
            return Err(ReadingError::InvalidInput(
                "所选范围没有可缓存的章节".into(),
            ));
        }
        let Ok(mut state) = self.inner.state.lock() else {
            return Err(ReadingError::Storage("缓存队列锁 poisoned".into()));
        };
        // 取消上一轮手动队列：仅保留仍被自动任务引用的 job。
        state.jobs.retain_mut(|job| {
            if job.manual {
                job.manual = false;
                if let Some(auto) = job.auto_priority {
                    job.priority = auto;
                    return true;
                }
                return false;
            }
            true
        });
        state.failed_jobs.retain(|_, job| !job.manual);
        state.manual = ManualState {
            active: true,
            paused: false,
            total: selected.len(),
            range_mode,
            start_index,
            end_index,
            jobs: HashMap::new(),
        };
        for target in selected {
            let key = job_key(&book.id, &target);
            if state.in_flight.contains(&key) {
                state.manual.jobs.insert(key, ManualJobState::Downloading);
                continue;
            }
            if state.done_keys.contains(&key) {
                state.manual.jobs.insert(key, ManualJobState::Cached);
                continue;
            }
            state
                .manual
                .jobs
                .insert(key.clone(), ManualJobState::Waiting);
            if let Some(job) = state.jobs.iter_mut().find(|job| job.key == key) {
                job.manual = true;
                job.priority = effective_priority(&job);
            } else {
                let seq = state.next_seq();
                state.jobs.push(CacheJob {
                    key,
                    book: book.clone(),
                    chapter: target,
                    priority: CacheJobPriority::Manual,
                    auto_priority: None,
                    manual: true,
                    attempts: 0,
                    seq,
                });
            }
        }
        state.manual.active = state.manual.jobs.values().any(|status| {
            matches!(
                status,
                ManualJobState::Waiting | ManualJobState::Downloading
            )
        });
        let snapshot = state.snapshot_locked();
        self.inner.cv.notify_all();
        Ok(snapshot)
    }

    pub fn pause_manual_batch(&self) -> CacheTaskSnapshot {
        let Ok(mut state) = self.inner.state.lock() else {
            return CacheTaskSnapshot::default();
        };
        if state.manual.active {
            state.manual.paused = true;
        }
        let snapshot = state.snapshot_locked();
        self.inner.cv.notify_all();
        snapshot
    }

    pub fn resume_manual_batch(&self) -> CacheTaskSnapshot {
        let Ok(mut state) = self.inner.state.lock() else {
            return CacheTaskSnapshot::default();
        };
        state.manual.paused = false;
        let snapshot = state.snapshot_locked();
        self.inner.cv.notify_all();
        snapshot
    }

    pub fn cancel_manual_batch(&self) -> CacheTaskSnapshot {
        let Ok(mut state) = self.inner.state.lock() else {
            return CacheTaskSnapshot::default();
        };
        state.jobs.retain_mut(|job| {
            if job.manual {
                job.manual = false;
                if let Some(auto) = job.auto_priority {
                    job.priority = auto;
                    return true;
                }
                return false;
            }
            true
        });
        state.failed_jobs.retain(|_, job| !job.manual);
        state.manual.active = false;
        state.manual.paused = false;
        state.manual.jobs.clear();
        let snapshot = state.snapshot_locked();
        self.inner.cv.notify_all();
        snapshot
    }

    pub fn retry_failed_batch(&self) -> CacheTaskSnapshot {
        let Ok(mut state) = self.inner.state.lock() else {
            return CacheTaskSnapshot::default();
        };
        let failed_keys: Vec<String> = state
            .manual
            .jobs
            .iter()
            .filter(|(_, status)| **status == ManualJobState::Failed)
            .map(|(key, _)| key.clone())
            .collect();
        for key in failed_keys {
            state
                .manual
                .jobs
                .insert(key.clone(), ManualJobState::Waiting);
            if let Some(mut job) = state.failed_jobs.remove(&key) {
                job.attempts = 0;
                job.manual = true;
                job.priority = effective_priority(&job);
                job.seq = state.next_seq();
                if !state.in_flight.contains(&job.key) {
                    state.jobs.push(job);
                }
            }
        }
        if !state.manual.jobs.is_empty() {
            state.manual.active = true;
            state.manual.paused = false;
        }
        let snapshot = state.snapshot_locked();
        self.inner.cv.notify_all();
        snapshot
    }

    pub fn snapshot(&self) -> CacheTaskSnapshot {
        self.inner
            .state
            .lock()
            .map(|state| state.snapshot_locked())
            .unwrap_or_default()
    }

    /// 测试/验收辅助：等待手动任务队列空闲（不阻塞 UI 主线程调用方）。
    pub fn wait_until_manual_idle(&self, timeout_ms: u64) -> CacheTaskSnapshot {
        let deadline = std::time::Instant::now() + Duration::from_millis(timeout_ms);
        let mut state = match self.inner.state.lock() {
            Ok(state) => state,
            Err(_) => return CacheTaskSnapshot::default(),
        };
        loop {
            let snapshot = state.snapshot_locked();
            if snapshot.waiting == 0 && snapshot.downloading == 0 {
                return snapshot;
            }
            let now = std::time::Instant::now();
            if now >= deadline {
                return snapshot;
            }
            let remaining = deadline.saturating_duration_since(now);
            match self.inner.cv.wait_timeout(state, remaining) {
                Ok((next, _)) => state = next,
                Err(_) => return CacheTaskSnapshot::default(),
            }
        }
    }
}

#[cfg(test)]
#[path = "chapter_cache_service_test_support.rs"]
mod test_support;

#[cfg(test)]
#[path = "chapter_cache_service_tests.rs"]
mod chapter_cache_service_tests;
