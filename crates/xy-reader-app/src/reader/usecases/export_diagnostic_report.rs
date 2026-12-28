use std::sync::Arc;

use crate::reader::{BackupPort, DiagnosticSnapshot, DiagnosticsPort};
use crate::ReadingError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticReport {
    pub file_path: String,
    pub content: String,
    pub generated_at: i64,
}

/// 生成诊断报告：汇总 schema 版本、各域数据量、最近备份信息并写入诊断目录。
#[derive(Clone)]
pub struct ExportDiagnosticReport {
    diagnostics: Arc<dyn DiagnosticsPort>,
    backups: Arc<dyn BackupPort>,
}

impl ExportDiagnosticReport {
    pub fn new(diagnostics: Arc<dyn DiagnosticsPort>, backups: Arc<dyn BackupPort>) -> Self {
        Self {
            diagnostics,
            backups,
        }
    }

    pub fn execute(
        &self,
        now_ms: i64,
        app_version: &str,
    ) -> Result<DiagnosticReport, ReadingError> {
        let snapshot = self.diagnostics.collect_snapshot()?;
        let backup_line = match self.backups.latest_backup() {
            Ok(Some(info)) => format!(
                "{} · schema v{} · {} 个数据集",
                info.backup_id,
                info.manifest.schema_version,
                info.manifest.datasets.len()
            ),
            Ok(None) => "无".to_string(),
            Err(error) => format!("读取失败：{error}"),
        };
        let content = render_report(now_ms, app_version, &snapshot, &backup_line);
        let file_name = format!("xingyue-diagnostic-{now_ms}.txt");
        let file_path = self.diagnostics.write_report(&file_name, &content)?;
        Ok(DiagnosticReport {
            file_path,
            content,
            generated_at: now_ms,
        })
    }
}

fn render_report(
    now_ms: i64,
    app_version: &str,
    snapshot: &DiagnosticSnapshot,
    backup_line: &str,
) -> String {
    format!(
        "星阅诊断报告\n\
         生成时间: {now_ms} (Unix ms)\n\
         应用版本: {app_version}\n\
         数据库 schema 版本: {}\n\
         \n\
         [数据量]\n\
         书籍: {}\n\
         章节: {}\n\
         本地 TXT 书: {}\n\
         书签: {}\n\
         书源: {}\n\
         订阅源: {}\n\
         订阅条目: {}\n\
         阅读会话: {}\n\
         替换净化规则: {}\n\
         TXT 目录规则: {}\n\
         词典规则: {}\n\
         \n\
         [本地备份]\n\
         最近备份: {backup_line}\n",
        snapshot.schema_version,
        snapshot.books,
        snapshot.chapters,
        snapshot.local_books,
        snapshot.bookmarks,
        snapshot.book_sources,
        snapshot.subscription_sources,
        snapshot.subscription_articles,
        snapshot.reading_sessions,
        snapshot.replace_rules,
        snapshot.txt_toc_rules,
        snapshot.dict_rules,
    )
}
