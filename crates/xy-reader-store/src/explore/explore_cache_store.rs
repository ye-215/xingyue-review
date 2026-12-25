use crate::DataError;

/// `cache_entries` 的一行；`expires_at = 0` 表示不过期。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExploreCacheEntry {
    pub key: String,
    pub value: String,
    pub expires_at: i64,
    pub created_at: i64,
    pub last_accessed_at: i64,
}

/// `cache_entries` 的 Data 内部窄端口；不用于 `content_cache_entries`。
pub trait ExploreCacheStore: Send + Sync {
    fn get_explore_cache(&self, key: &str) -> Result<Option<ExploreCacheEntry>, DataError>;
    fn put_explore_cache(&self, entry: &ExploreCacheEntry) -> Result<(), DataError>;
    fn touch_explore_cache(&self, key: &str, now_ms: i64) -> Result<(), DataError>;
    fn delete_explore_cache(&self, key: &str) -> Result<(), DataError>;
}
