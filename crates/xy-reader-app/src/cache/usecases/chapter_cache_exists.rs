use std::sync::Arc;

use crate::cache::CacheRepository;
use crate::ReadingError;

/// 只读查询章节缓存是否仍在（GAP-068）：不依赖本次正文是否命中缓存。
pub struct ChapterCacheExists {
    cache: Arc<dyn CacheRepository>,
}

impl ChapterCacheExists {
    pub fn new(cache: Arc<dyn CacheRepository>) -> Self {
        Self { cache }
    }

    pub fn execute(&self, book_id: &str, chapter_id: &str) -> Result<bool, ReadingError> {
        self.cache.chapter_cached(book_id, chapter_id)
    }
}
