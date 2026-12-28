use crate::{
    BackupInfo, BackupRestoreOutcome, CacheClearResult, CacheKind, CacheOverview, ClearCache,
    CreateBackup, DiagnosticReport, ExportDiagnosticReport, LatestBackup, LoadCacheOverview,
    ReadingError, RestoreBackup,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaintenanceEntry {
    Bookmarks,
    ReadingHistory,
    ReplacementRules,
    TxtRules,
    DictionaryRules,
}
impl MaintenanceEntry {
    pub fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Bookmarks),
            1 => Some(Self::ReadingHistory),
            2 => Some(Self::ReplacementRules),
            3 => Some(Self::TxtRules),
            4 => Some(Self::DictionaryRules),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Bookmarks => "书签",
            Self::ReadingHistory => "阅读记录",
            Self::ReplacementRules => "替换净化",
            Self::TxtRules => "TXT 目录规则",
            Self::DictionaryRules => "词典规则",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CacheStatus {
    #[default]
    Idle,
    Ready,
    Empty,
    Error,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaintenanceState {
    pub cache_overview: Option<CacheOverview>,
    pub cache_status: CacheStatus,
    pub cache_message: Option<String>,
    pub cache_error: Option<String>,
    pub backup_message: Option<String>,
    pub latest_backup_text: Option<String>,
    pub entry_notice: Option<String>,
    pub diagnostics_message: Option<String>,
    pub error: Option<String>,
}
/// E2 基础维护状态机：缓存概览/按范围清理、本地备份恢复、P1 入口聚合。
pub struct MaintenanceFeature {
    load_cache_overview: LoadCacheOverview,
    clear_cache: ClearCache,
    create_backup: CreateBackup,
    restore_backup: RestoreBackup,
    latest_backup: LatestBackup,
    export_diagnostics: ExportDiagnosticReport,
    latest: Option<BackupInfo>,
    pending_restore: Option<String>,
    cache_overview: Option<CacheOverview>,
    cache_status: CacheStatus,
    cache_message: Option<String>,
    cache_error: Option<String>,
    backup_message: Option<String>,
    entry_notice: Option<String>,
    diagnostics_message: Option<String>,
    last_error: Option<String>,
}
impl MaintenanceFeature {
    pub fn new(
        load_cache_overview: LoadCacheOverview,
        clear_cache: ClearCache,
        create_backup: CreateBackup,
        restore_backup: RestoreBackup,
        latest_backup: LatestBackup,
        export_diagnostics: ExportDiagnosticReport,
    ) -> Self {
        Self {
            load_cache_overview,
            clear_cache,
            create_backup,
            restore_backup,
            latest_backup,
            export_diagnostics,
            latest: None,
            pending_restore: None,
            cache_overview: None,
            cache_status: CacheStatus::Idle,
            cache_message: None,
            cache_error: None,
            backup_message: None,
            entry_notice: None,
            diagnostics_message: None,
            last_error: None,
        }
    }
    /// 进入维护页：清理上次离开前的瞬时反馈，再读取最新备份与缓存概览（GAP-017）。
    pub fn enter_page(&mut self) -> MaintenanceState {
        self.pending_restore = None;
        self.clear_feedback();
        self.load()
    }
    fn clear_feedback(&mut self) {
        self.cache_message = None;
        self.cache_error = None;
        self.backup_message = None;
        self.entry_notice = None;
        self.diagnostics_message = None;
        self.last_error = None;
    }
    pub fn load(&mut self) -> MaintenanceState {
        match self.latest_backup.execute() {
            Ok(info) => {
                self.latest = info;
                self.last_error = None;
            }
            Err(error) => {
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "加载维护信息失败，请稍后重试",
                ));
            }
        }
        self.refresh_cache_overview();
        self.snapshot()
    }
    /// 重新读取缓存概览；失败时保留旧概览并记录可读错误。
    pub fn refresh_cache_overview(&mut self) -> MaintenanceState {
        self.cache_message = None;
        match self.load_cache_overview.execute() {
            Ok(overview) => {
                self.apply_overview(overview);
                self.cache_error = None;
            }
            Err(error) => {
                if self.cache_overview.is_none() {
                    self.cache_status = CacheStatus::Error;
                }
                self.cache_error = Some(crate::safe_error_text(
                    &error,
                    "加载缓存概览失败，请稍后重试",
                ));
            }
        }
        self.snapshot()
    }
    /// 清理指定分类或全部内容缓存；失败保留可读错误并尽力刷新真实剩余概览。
    pub fn clear_cache(
        &mut self,
        kind: Option<CacheKind>,
    ) -> Result<CacheClearResult, ReadingError> {
        let label = kind.map(CacheKind::label).unwrap_or("全部");
        self.clear_feedback();
        match self.clear_cache.execute(kind) {
            Ok(result) => {
                self.cache_message = Some(format!(
                    "已清理{}缓存：{} 条，释放 {}；书架、进度、书源、订阅与设置均未受影响",
                    label,
                    result.cleared_entries,
                    format_bytes(result.freed_bytes)
                ));
                self.cache_error = None;
                self.last_error = None;
                self.reload_overview_after_clear(true);
                Ok(result)
            }
            Err(error) => {
                self.cache_message = None;
                self.cache_error = Some(crate::safe_error_text(
                    &error,
                    &format!("清理{}缓存失败，请稍后重试", label),
                ));
                self.reload_overview_after_clear(false);
                Err(error)
            }
        }
    }
    /// 兼容命令：委托章节分类清理。
    pub fn clear_chapter_cache(&mut self) -> Result<(), ReadingError> {
        self.clear_cache(Some(CacheKind::Chapter)).map(|_| ())
    }
    fn apply_overview(&mut self, overview: CacheOverview) {
        self.cache_status = if overview.total_entries == 0 {
            CacheStatus::Empty
        } else {
            CacheStatus::Ready
        };
        self.cache_overview = Some(overview);
    }
    fn reload_overview_after_clear(&mut self, clear_error: bool) {
        match self.load_cache_overview.execute() {
            Ok(overview) => {
                self.apply_overview(overview);
                if clear_error {
                    self.cache_error = None;
                }
            }
            Err(error) => {
                if self.cache_overview.is_none() {
                    self.cache_status = CacheStatus::Error;
                }
                if clear_error {
                    self.cache_message = None;
                    self.cache_error = Some(crate::safe_error_text(
                        &error,
                        "加载缓存概览失败，请稍后重试",
                    ));
                } else {
                    let primary = self.cache_error.clone().unwrap_or_default();
                    self.cache_error = Some(format!(
                        "{primary}；{}",
                        crate::safe_error_text(&error, "概览刷新失败，请稍后重试")
                    ));
                }
            }
        }
    }
    pub fn export_backup(
        &mut self,
        now_ms: i64,
        app_version: &str,
    ) -> Result<BackupInfo, ReadingError> {
        self.clear_feedback();
        match self.create_backup.execute(now_ms, app_version) {
            Ok(info) => {
                self.latest = Some(info.clone());
                self.pending_restore = None;
                self.backup_message =
                    Some("本地备份已导出（仅用户权威数据，不含缓存与正文）".into());
                self.last_error = None;
                Ok(info)
            }
            Err(error) => {
                self.backup_message = None;
                self.last_error = Some(crate::safe_error_text(&error, "导出备份失败，请稍后重试"));
                Err(error)
            }
        }
    }
    /// 第一次点击：读取最近备份并进入待确认状态；不直接改数据。
    pub fn request_restore(&mut self) -> Result<Option<BackupInfo>, ReadingError> {
        self.clear_feedback();
        match self.latest_backup.execute() {
            Ok(Some(info)) => {
                self.pending_restore = Some(info.backup_id.clone());
                self.latest = Some(info.clone());
                self.backup_message = Some(format!(
                    "将用最近备份 {} 覆盖当前数据，请再次点击确认恢复",
                    info.backup_id
                ));
                self.last_error = None;
                Ok(Some(info))
            }
            Ok(None) => {
                self.pending_restore = None;
                self.backup_message = Some("尚未找到本地备份".into());
                self.last_error = None;
                Ok(None)
            }
            Err(error) => {
                self.backup_message = None;
                self.last_error = Some(crate::safe_error_text(&error, "读取备份失败，请稍后重试"));
                Err(error)
            }
        }
    }
    /// 第二次点击：执行恢复；失败时保持 pending 以便用户重试或取消。
    pub fn confirm_restore(&mut self) -> Result<Option<BackupRestoreOutcome>, ReadingError> {
        let Some(backup_id) = self.pending_restore.clone() else {
            return Ok(None);
        };
        self.clear_feedback();
        match self.restore_backup.execute(&backup_id) {
            Ok(outcome) => {
                self.pending_restore = None;
                // 备份不含缓存；清缓存失败不回滚恢复，但需明确降级提示（06-2）。
                match self.clear_cache.execute(Some(CacheKind::Chapter)) {
                    Ok(_) => {
                        self.backup_message = Some(format!(
                            "已恢复备份 {}（{} 个数据集）",
                            outcome.backup_id, outcome.dataset_count
                        ));
                        self.last_error = None;
                    }
                    Err(error) => {
                        let reason = crate::safe_error_text(&error, "缓存清理失败，请稍后重试");
                        let warning = format!("缓存清理失败：{reason}");
                        self.backup_message = Some(format!(
                            "已恢复备份 {}（{} 个数据集），但{}；请到缓存管理手动重试",
                            outcome.backup_id,
                            outcome.dataset_count,
                            warning.trim_end_matches('。')
                        ));
                        self.last_error = Some(warning);
                    }
                }
                match self.load_cache_overview.execute() {
                    Ok(overview) => self.apply_overview(overview),
                    Err(error) => {
                        self.cache_error = Some(crate::safe_error_text(
                            &error,
                            "加载缓存概览失败，请稍后重试",
                        ))
                    }
                }
                Ok(Some(outcome))
            }
            Err(error) => {
                self.backup_message = None;
                self.last_error = Some(crate::safe_error_text(&error, "恢复备份失败，请稍后重试"));
                Err(error)
            }
        }
    }
    pub fn cancel_restore(&mut self) {
        self.pending_restore = None;
        self.backup_message = Some("已取消恢复".into());
        self.last_error = None;
    }
    /// 生成诊断报告文件：仅包含版本、schema、各域数据量与最近备份摘要。
    pub fn export_diagnostics(
        &mut self,
        now_ms: i64,
        app_version: &str,
    ) -> Result<DiagnosticReport, ReadingError> {
        self.clear_feedback();
        match self.export_diagnostics.execute(now_ms, app_version) {
            Ok(report) => {
                self.diagnostics_message = Some("诊断报告已导出".into());
                self.last_error = None;
                Ok(report)
            }
            Err(error) => {
                self.diagnostics_message = None;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "导出诊断报告失败，请稍后重试",
                ));
                Err(error)
            }
        }
    }
    pub fn open_entry(&mut self, index: i32) -> Option<&'static str> {
        let entry = MaintenanceEntry::from_index(index)?;
        self.clear_feedback();
        let notice = match entry {
            MaintenanceEntry::Bookmarks => {
                "入口已保留；书签数据与页面将在后续 P1 切片落地，当前不展示伪造数据"
            }
            MaintenanceEntry::ReadingHistory => "阅读记录入口已接入首页最近阅读与真实会话统计",
            MaintenanceEntry::ReplacementRules
            | MaintenanceEntry::TxtRules
            | MaintenanceEntry::DictionaryRules => {
                "入口已保留；规则数据归 Source 域，具体管理页将在 P1 设计后落地"
            }
        };
        self.entry_notice = Some(format!("{} · {}", entry.label(), notice));
        self.last_error = None;
        Some(notice)
    }
    pub fn snapshot(&self) -> MaintenanceState {
        MaintenanceState {
            cache_overview: self.cache_overview.clone(),
            cache_status: self.cache_status,
            cache_message: self.cache_message.clone(),
            cache_error: self.cache_error.clone(),
            backup_message: self.backup_message.clone(),
            latest_backup_text: self.latest.as_ref().map(|info| {
                format!(
                    "最近备份 {} · schema v{} · {} 个数据集",
                    info.backup_id,
                    info.manifest.schema_version,
                    info.manifest.datasets.len()
                )
            }),
            entry_notice: self.entry_notice.clone(),
            diagnostics_message: self.diagnostics_message.clone(),
            error: self.last_error.clone(),
        }
    }
}
fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    const GB: u64 = 1024 * 1024 * 1024;
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}
