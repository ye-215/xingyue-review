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
}

/// 诊断导出端口：采集统计并把报告写到应用诊断目录。
pub trait DiagnosticsPort: Send + Sync {
    fn collect_snapshot(&self) -> Result<DiagnosticSnapshot, ReadingError>;
    fn write_report(&self, file_name: &str, content: &str) -> Result<String, ReadingError>;
}
