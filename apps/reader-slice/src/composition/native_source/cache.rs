//! `SourceCache` 端口 → 现有 `CacheStore` + `BlobStore` + `Clock`（不新增表/迁移）。
//! 写入 kind 复用可持久化的 `"chapter"` 分类（键前缀 `source_content:` 与章节正文键区分），
//! 因此缓存总览与"清理章节缓存/清理全部"可一并回收，不产生不可清理的孤儿 kind。

use std::sync::Arc;

use xy_reader_app::Clock;
use xy_reader_model::ports::SourceCache;
use xy_reader_rule::ir::cache_key::fnv1a64;
use xy_reader_store::{BlobStore, CacheEntry, CacheStore};

pub struct HostSourceCache {
    store: Arc<dyn CacheStore>,
    blobs: Arc<dyn BlobStore>,
    clock: Arc<dyn Clock>,
}

impl HostSourceCache {
    pub fn new(
        store: Arc<dyn CacheStore>,
        blobs: Arc<dyn BlobStore>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            store,
            blobs,
            clock,
        }
    }

    fn hash_hex(key: &str) -> String {
        format!("{:016x}", fnv1a64(key.as_bytes()))
    }

    fn cache_key(key: &str) -> String {
        if key.starts_with("source_content:") {
            key.to_string()
        } else {
            format!("source_content:{}", Self::hash_hex(key))
        }
    }

    fn relative_path(key: &str) -> String {
        format!("source_raw/{}.txt", Self::hash_hex(key))
    }
}

impl SourceCache for HostSourceCache {
    fn get(&self, cache_key: &str) -> Option<String> {
        let entry_key = Self::cache_key(cache_key);
        let entry = self.store.get_cache_entry(&entry_key).ok()??;
        let path = if entry.relative_path.trim().is_empty() {
            Self::relative_path(cache_key)
        } else {
            entry.relative_path
        };
        let raw = self.blobs.read(&path).ok()??;
        if raw.trim().is_empty() {
            None
        } else {
            Some(raw)
        }
    }

    fn put(&self, cache_key: &str, raw: &str) {
        if raw.trim().is_empty() {
            return;
        }
        let entry_key = Self::cache_key(cache_key);
        let relative_path = Self::relative_path(cache_key);
        if self.blobs.write(&relative_path, raw).is_err() {
            return;
        }
        let now = self.clock.now_ms();
        let entry = CacheEntry {
            cache_key: entry_key,
            kind: "chapter".to_string(),
            book_id: None,
            chapter_id: None,
            relative_path,
            content_hash: Some(Self::hash_hex(raw)),
            etag: None,
            byte_size: raw.len() as i64,
            fetched_at: now,
            last_accessed_at: now,
            expires_at: None,
        };
        let _ = self.store.upsert_cache_entry(&entry);
    }
}
