use std::sync::Arc;

use crate::cache::{CacheOverview, CacheRepository};
use crate::ReadingError;

#[derive(Clone)]
pub struct LoadCacheOverview {
    cache: Arc<dyn CacheRepository>,
}

impl LoadCacheOverview {
    pub fn new(cache: Arc<dyn CacheRepository>) -> Self {
        Self { cache }
    }

    pub fn execute(&self) -> Result<CacheOverview, ReadingError> {
        self.cache.overview()
    }
}
