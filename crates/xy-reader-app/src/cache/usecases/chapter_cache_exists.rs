use std::sync::Arc;

use crate::cache::CacheRepository;
use crate::library::ChapterRepository;
use crate::ReadingError;

/// 只读查询章节缓存是否仍在（GAP-068）：不依赖本次正文是否命中缓存。
pub struct ChapterCacheExists {
    cache: Arc<dyn CacheRepository>,
    chapters: Arc<dyn ChapterRepository>,
}

impl ChapterCacheExists {
    pub fn new(cache: Arc<dyn CacheRepository>, chapters: Arc<dyn ChapterRepository>) -> Self {
        Self { cache, chapters }
    }

    pub fn execute(&self, book_id: &str, chapter_id: &str) -> Result<bool, ReadingError> {
        if self.cache.chapter_cached(book_id, chapter_id)? {
            return Ok(true);
        }
        let Some(chapter) = self.chapters.get_chapter(chapter_id)? else {
            return Ok(false);
        };
        if chapter.book_id != book_id {
            return Ok(false);
        }
        self.cache
            .chapter_cached_by_index(book_id, chapter.chapter_index)
    }
}
