use std::sync::Arc;

use crate::cache::{CacheClearResult, CacheKind, CacheRepository};
use crate::ReadingError;

#[derive(Clone)]
pub struct ClearCache {
    cache: Arc<dyn CacheRepository>,
}

impl ClearCache {
    pub fn new(cache: Arc<dyn CacheRepository>) -> Self {
        Self { cache }
    }

    pub fn execute(&self, kind: Option<CacheKind>) -> Result<CacheClearResult, ReadingError> {
        self.cache.clear(kind)
    }
}
