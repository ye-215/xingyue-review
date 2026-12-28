use crate::ReadingError;

/// 诊断快照：只读统计各域表数量与 schema 版本，不包含正文与用户隐私字段。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiagnosticSnapshot {
    pub schema_version: i64,
    pub books: i64,
    pub chapters: i64,
    pub bookmarks: i64,
    pub book_sources: i64,
    pub subscription_sources: i64,
    pub subscription_articles: i64,
    pub reading_sessions: i64,
    pub replace_rules: i64,
    pub txt_toc_rules: i64,
    pub dict_rules: i64,
    pub local_books: i64,
    pub book_series: i64,
    pub read_progress: i64,
    pub content_cache_entries: i64,
    pub app_settings: i64,
    pub book_source_groups: i64,
    pub book_source_group_members: i64,
    pub book_groups: i64,
    pub book_group_members: i64,
    pub reading_book_totals: i64,
    pub reading_daily_stats: i64,
    pub cache_entries: i64,
    /// 最近错误摘要：仅来自持久化的安全错误字段，最多 5 条，不包含正文/规则/凭证。
    pub recent_errors: Vec<String>,
}

/// 诊断导出端口：采集统计并把报告写到应用诊断目录。
pub trait DiagnosticsPort: Send + Sync {
    fn collect_snapshot(&self) -> Result<DiagnosticSnapshot, ReadingError>;
    fn write_report(&self, file_name: &str, content: &str) -> Result<String, ReadingError>;
}
