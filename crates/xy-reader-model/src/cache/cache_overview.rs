use crate::cache::CacheKindSummary;

/// 缓存概览：`by_kind` 固定包含 Chapter/Image/Audio/Video/Article/Other 六行。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CacheOverview {
    pub total_entries: u64,
    pub total_bytes: u64,
    pub by_kind: Vec<CacheKindSummary>,
    pub latest_accessed_at: Option<i64>,
}
