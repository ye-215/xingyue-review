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
}
