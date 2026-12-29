use crate::DataError;

/// `content_cache_entries` 的一行；文件本体由 `BlobStore` 管理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEntry {
    pub cache_key: String,
    pub kind: String,
    pub book_id: Option<String>,
    pub chapter_id: Option<String>,
    pub relative_path: String,
    pub content_hash: Option<String>,
    pub etag: Option<String>,
    pub byte_size: i64,
    pub fetched_at: i64,
    pub last_accessed_at: i64,
    pub expires_at: Option<i64>,
}

pub trait CacheStore: Send + Sync {
    fn get_cache_entry(&self, cache_key: &str) -> Result<Option<CacheEntry>, DataError>;
    fn upsert_cache_entry(&self, entry: &CacheEntry) -> Result<(), DataError>;
    fn list_cache_entries_by_kind(&self, kind: &str) -> Result<Vec<CacheEntry>, DataError>;
    fn list_all_cache_entries(&self) -> Result<Vec<CacheEntry>, DataError>;
    fn delete_cache_entry(&self, cache_key: &str) -> Result<(), DataError>;

    /// 更新最近访问时间供 LRU 选 victim；默认无操作，SQLite 实现更新 `last_accessed_at`。
    fn touch_cache_entry(&self, _cache_key: &str, _now_ms: i64) -> Result<(), DataError> {
        Ok(())
    }

    /// 按 `book_id` 列出缓存条目（删书/配额当前书保护/旧源回退使用）；默认在全量列表上过滤。
    fn list_cache_entries_by_book(&self, book_id: &str) -> Result<Vec<CacheEntry>, DataError> {
        Ok(self
            .list_all_cache_entries()?
            .into_iter()
            .filter(|entry| entry.book_id.as_deref() == Some(book_id))
            .collect())
    }
}
