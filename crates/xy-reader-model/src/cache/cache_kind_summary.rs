use crate::cache::CacheKind;

/// 按缓存分类聚合的概览行；无条目时计数/字节为 0、最近访问为 None。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheKindSummary {
    pub kind: CacheKind,
    pub entry_count: u64,
    pub byte_size: u64,
    pub last_accessed_at: Option<i64>,
}
