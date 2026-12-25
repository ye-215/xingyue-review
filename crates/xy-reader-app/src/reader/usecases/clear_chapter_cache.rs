use std::sync::Arc;

use crate::cache::{CacheKind, CacheRepository};
use crate::ReadingError;

/// 兼容入口：委托 `CacheRepository::clear(Some(CacheKind::Chapter))`，不另维护一套清理逻辑。
pub struct ClearChapterCache {
    cache: Arc<dyn CacheRepository>,
}

impl ClearChapterCache {
    pub fn new(cache: Arc<dyn CacheRepository>) -> Self {
        Self { cache }
    }

    pub fn execute(&self) -> Result<(), ReadingError> {
        self.cache.clear(Some(CacheKind::Chapter)).map(|_| ())
    }
}
