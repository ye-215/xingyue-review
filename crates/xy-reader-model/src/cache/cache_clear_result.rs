/// 清理结果：仅在所有目标条目全部删除成功时返回。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CacheClearResult {
    pub cleared_entries: u64,
    pub freed_bytes: u64,
}
