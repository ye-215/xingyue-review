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
        self.execute_with_network(now_ms, app_version, &[])
    }

    /// 导出诊断报告并附加会话内最近网络失败摘要（源/阶段/错误类别/耗时，已脱敏截断）。
    pub fn execute_with_network(
        &self,
        now_ms: i64,
        app_version: &str,
        network_failures: &[String],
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
            // OBS-033：报告不写入备份解析原始错误或内部路径，仅保留可读状态。
            Err(_) => "读取失败（本地备份不可读）".to_string(),
        };
        let content = render_report(
            now_ms,
            app_version,
            &snapshot,
            &backup_line,
            network_failures,
        );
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
    network_failures: &[String],
) -> String {
    let network_summary = if network_failures.is_empty() {
        "暂无网络失败记录".to_string()
    } else {
        network_failures
            .iter()
            .map(|line| format!("- {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let recent_errors = if snapshot.recent_errors.is_empty() {
        "暂无持久化错误记录".to_string()
    } else {
        snapshot
            .recent_errors
            .iter()
            .map(|line| format!("- {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "星阅诊断报告\n\
         生成时间: {now_ms} (Unix ms)\n\
         应用版本: {app_version}\n\
         数据库 schema 版本: {}\n\
         \n\
         [数据量 22 表]\n\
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
         系列/阅读进度/内容缓存: {} / {} / {}\n\
         应用设置/缓存索引: {} / {}\n\
         书源分组/成员: {} / {}\n\
         书架分组/成员: {} / {}\n\
         阅读总量/每日统计: {} / {}\n\
         \n\
         [平台能力矩阵摘要（XY-ARCH-009 基线，不代表本机实测结论）]\n\
         分层核心与业务用例: Linux ✅ / Windows ⬜(W1待验) / Android ⬜\n\
         SQLite 持久化与内容缓存: Linux ✅ / Windows ⬜ / Android ⬜\n\
         本地 TXT 读取与分章: Linux ✅ / Windows ⬜ / Android ⬜\n\
         正文排版与分页: Linux ✅ / Windows 🟡 / Android ⬜\n\
         Slint 桌面窗口: Linux ✅ / Windows ⬜ / Android —\n\
         网络/规则/JS/订阅抓取: Linux 🟡 / Windows ⬜ / Android ⬜\n\
         媒体/TTS/后台任务/安全存储/分享/深链: ⬜ 占位\n\
         系统主题/本地日期: Linux 🟡 / Windows 🟡 / Android ⬜\n\
         生命周期与根取消作用域: Linux ✅ / Windows 🟡 / Android ⬜\n\
         浏览器挑战回注: ❌ 1.0 仅接口与降级占位\n\
         \n\
         [最近错误摘要]\n\
         {recent_errors}\n\
         \n\
         [最近网络失败摘要]\n\
         {network_summary}\n\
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
        snapshot.book_series,
        snapshot.read_progress,
        snapshot.content_cache_entries,
        snapshot.app_settings,
        snapshot.cache_entries,
        snapshot.book_source_groups,
        snapshot.book_source_group_members,
        snapshot.book_groups,
        snapshot.book_group_members,
        snapshot.reading_book_totals,
        snapshot.reading_daily_stats,
    )
}
