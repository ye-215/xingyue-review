//! Host 缓存批量任务门面（XY-PLAN-025 Phase 3；UI 投影在 Phase 6 接入）。

use xy_reader_model::{CacheRangeMode, CacheTaskSnapshot, ReadingError};

use crate::ReaderSliceHost;

impl ReaderSliceHost {
    /// 启动手动批量缓存；仅排队，不阻塞调用线程。
    pub fn start_chapter_cache_batch(
        &self,
        book_id: &str,
        range_mode: CacheRangeMode,
        start_index: i64,
        end_index: i64,
    ) -> Result<CacheTaskSnapshot, ReadingError> {
        self.cache_service
            .start_manual_batch(book_id, range_mode, start_index, end_index)
    }

    pub fn pause_chapter_cache_batch(&self) -> CacheTaskSnapshot {
        self.cache_service.pause_manual_batch()
    }

    pub fn resume_chapter_cache_batch(&self) -> CacheTaskSnapshot {
        self.cache_service.resume_manual_batch()
    }

    pub fn cancel_chapter_cache_batch(&self) -> CacheTaskSnapshot {
        self.cache_service.cancel_manual_batch()
    }

    pub fn retry_failed_chapter_cache(&self) -> CacheTaskSnapshot {
        self.cache_service.retry_failed_batch()
    }

    pub fn chapter_cache_task_snapshot(&self) -> CacheTaskSnapshot {
        self.cache_service.snapshot()
    }

    pub fn wait_chapter_cache_idle(&self, timeout_ms: u64) -> CacheTaskSnapshot {
        self.cache_service.wait_until_manual_idle(timeout_ms)
    }
}
