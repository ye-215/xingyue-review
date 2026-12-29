//! Host 缓存批量任务门面（XY-PLAN-025 Phase 3；UI 投影在 Phase 6 接入）。

use xy_reader_model::{select_cache_chapters, CacheRangeMode, CacheTaskSnapshot, ReadingError};

use crate::ReaderSliceHost;

/// 指定范围的章节缓存预览（打开离线缓存浮层/调整范围时只读计算，不发起网络）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChapterCacheRangePreview {
    pub total: usize,
    pub cached: usize,
    pub missing: usize,
    pub first_index: i64,
    pub last_index: i64,
}

impl ReaderSliceHost {
    /// 只读预览某书按范围选中的正文章节数/已缓存数/缺失数，以及全书首末章序号。
    pub fn preview_chapter_cache_range(
        &self,
        book_id: &str,
        range_mode: CacheRangeMode,
        start_index: i64,
        end_index: i64,
    ) -> Result<ChapterCacheRangePreview, ReadingError> {
        let chapters = self.chapters.list_chapters(book_id)?;
        let mut readable: Vec<&xy_reader_model::Chapter> = chapters
            .iter()
            .filter(|chapter| !chapter.is_volume)
            .collect();
        readable.sort_by_key(|chapter| chapter.chapter_index);
        let first_index = readable.first().map(|c| c.chapter_index).unwrap_or(0);
        let last_index = readable.last().map(|c| c.chapter_index).unwrap_or(0);
        let selected = select_cache_chapters(&chapters, range_mode, start_index, end_index);
        let mut cached = 0usize;
        for chapter in &selected {
            if self.cache_registry.chapter_cached(book_id, &chapter.id)?
                || self
                    .cache_registry
                    .chapter_cached_by_index(book_id, chapter.chapter_index)?
            {
                cached += 1;
            }
        }
        Ok(ChapterCacheRangePreview {
            total: selected.len(),
            cached,
            missing: selected.len().saturating_sub(cached),
            first_index,
            last_index,
        })
    }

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
