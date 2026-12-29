//! 生产源响应缓存（XY-PLAN-025 Phase 2）：改用有界进程内 `MemorySourceCache`（16 MiB/64 条），
//! 不写 `source_raw/` 与 `content_cache_entries`，避免与 `ChapterContentService` 双层持久化。

use std::sync::Arc;

use xy_reader_model::ports::{MemorySourceCache, SourceCache};
use xy_reader_model::Clock;
use xy_reader_store::{BlobStore, CacheStore};

/// 兼容旧装配入口的轻量包装：忽略 store/blobs/clock，只保留进程内有界内存缓存。
pub struct HostSourceCache {
    inner: MemorySourceCache,
}

impl HostSourceCache {
    pub fn new(
        _store: Arc<dyn CacheStore>,
        _blobs: Arc<dyn BlobStore>,
        _clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            inner: MemorySourceCache::new(),
        }
    }
}

impl SourceCache for HostSourceCache {
    fn get(&self, cache_key: &str) -> Option<String> {
        self.inner.get(cache_key)
    }

    fn put(&self, cache_key: &str, raw: &str) {
        self.inner.put(cache_key, raw);
    }
}
