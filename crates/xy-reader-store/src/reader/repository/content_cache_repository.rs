use std::sync::Arc;

use xy_reader_model::{CacheKind, CacheRepository, ContentCacheRepository, ReadingError};

use crate::cache::DefaultCacheRepository;
use crate::reader::source::{BlobStore, CacheStore};

/// 兼容内容缓存清理入口：直接委托 `DefaultCacheRepository`，避免维护两套清理逻辑。
pub struct DefaultContentCacheRepository {
    store: Arc<dyn CacheStore>,
    blobs: Arc<dyn BlobStore>,
}

impl DefaultContentCacheRepository {
    pub fn new(store: Arc<dyn CacheStore>, blobs: Arc<dyn BlobStore>) -> Self {
        Self { store, blobs }
    }
}

impl ContentCacheRepository for DefaultContentCacheRepository {
    fn clear_chapter_cache(&self) -> Result<(), ReadingError> {
        let cache = DefaultCacheRepository::new(self.store.clone(), self.blobs.clone());
        cache.clear(Some(CacheKind::Chapter)).map(|_| ())
    }
}
