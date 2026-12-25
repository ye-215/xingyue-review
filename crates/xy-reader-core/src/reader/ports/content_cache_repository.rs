use crate::ReadingError;

pub trait ContentCacheRepository: Send + Sync {
    fn clear_chapter_cache(&self) -> Result<(), ReadingError>;
}
