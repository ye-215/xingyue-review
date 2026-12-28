/// 清理结果：全部成功或部分失败均返回已清理统计；`failed_entries > 0` 表示未完全清理。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CacheClearResult {
    pub cleared_entries: u64,
    pub freed_bytes: u64,
    /// OBS-042：继续尝试其余条目后仍失败的条数。
    pub failed_entries: u64,
}
