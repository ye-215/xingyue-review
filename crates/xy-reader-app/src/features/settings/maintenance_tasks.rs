//! 维护页后台任务与异步 prepare/apply 方法（GAP-055/069；从 maintenance.rs 拆出以满足 400 行门禁）。

use super::maintenance::format_bytes;
use super::maintenance::{MaintenanceFeature, MaintenanceState};
use crate::{
    BackupInfo, CacheClearResult, CacheKind, CacheOverview, CacheStatus, ClearCache,
    DiagnosticReport, ExportDiagnosticReport, LatestBackup, LoadCacheOverview, ReadingError,
};

pub struct MaintenanceLoadTask {
    latest_backup: LatestBackup,
    load_cache_overview: LoadCacheOverview,
}

type LoadOutcome = (
    Result<Option<BackupInfo>, ReadingError>,
    Result<CacheOverview, ReadingError>,
);

impl MaintenanceLoadTask {
    pub fn run(self) -> LoadOutcome {
        (
            self.latest_backup.execute(),
            self.load_cache_overview.execute(),
        )
    }
}

/// 后台缓存概览刷新任务。
pub struct CacheOverviewTask {
    load_cache_overview: LoadCacheOverview,
}

impl CacheOverviewTask {
    pub fn run(self) -> Result<CacheOverview, ReadingError> {
        self.load_cache_overview.execute()
    }
}

/// 后台缓存清理任务：先清理目标分类/全部，再重载真实剩余概览。
pub struct ClearCacheTask {
    clear_cache: ClearCache,
    load_cache_overview: LoadCacheOverview,
    kind: Option<CacheKind>,
}

impl ClearCacheTask {
    pub fn run(
        self,
    ) -> (
        Result<CacheClearResult, ReadingError>,
        Result<CacheOverview, ReadingError>,
    ) {
        let result = self.clear_cache.execute(self.kind);
        let reload = self.load_cache_overview.execute();
        (result, reload)
    }
}

/// 后台诊断导出任务：DB 计数、最近备份摘要与文件写入均离开 UI 线程。
pub struct DiagnosticsExportTask {
    export_diagnostics: ExportDiagnosticReport,
    now_ms: i64,
    app_version: String,
    network_failures: Vec<String>,
}

impl DiagnosticsExportTask {
    pub fn run(self) -> Result<DiagnosticReport, ReadingError> {
        self.export_diagnostics.execute_with_network(
            self.now_ms,
            &self.app_version,
            &self.network_failures,
        )
    }
}

impl MaintenanceFeature {
    pub fn prepare_enter_page(&mut self) -> (MaintenanceLoadTask, MaintenanceState) {
        self.pending_restore = None;
        self.clear_feedback();
        self.cache_busy = true;
        let task = MaintenanceLoadTask {
            latest_backup: self.latest_backup.clone(),
            load_cache_overview: self.load_cache_overview.clone(),
        };
        (task, self.snapshot())
    }

    pub fn apply_load_result(
        &mut self,
        latest: Result<Option<BackupInfo>, ReadingError>,
        overview: Result<CacheOverview, ReadingError>,
    ) -> MaintenanceState {
        self.cache_busy = false;
        match latest {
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
        self.apply_overview_result(overview);
        self.snapshot()
    }

    pub fn fail_load_task(&mut self, message: &str) -> MaintenanceState {
        self.cache_busy = false;
        self.cache_error = Some(message.to_string());
        self.last_error = Some(message.to_string());
        self.snapshot()
    }

    /// 兼容同步入口（测试/旧调用）：内部仍复用同一任务与结果归并逻辑。
    pub fn enter_page(&mut self) -> MaintenanceState {
        let (task, _) = self.prepare_enter_page();
        let (latest, overview) = task.run();
        self.apply_load_result(latest, overview)
    }

    pub fn load(&mut self) -> MaintenanceState {
        self.enter_page()
    }

    /// 返回后台缓存概览刷新任务；清旧缓存消息并置 busy。
    pub fn prepare_refresh_cache_overview(&mut self) -> CacheOverviewTask {
        self.cache_message = None;
        self.cache_busy = true;
        CacheOverviewTask {
            load_cache_overview: self.load_cache_overview.clone(),
        }
    }

    fn apply_overview_result(
        &mut self,
        overview: Result<CacheOverview, ReadingError>,
    ) -> MaintenanceState {
        match overview {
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

    pub fn apply_cache_overview_result(
        &mut self,
        overview: Result<CacheOverview, ReadingError>,
    ) -> MaintenanceState {
        self.cache_busy = false;
        self.apply_overview_result(overview)
    }

    pub fn fail_cache_task(&mut self, message: &str) -> MaintenanceState {
        self.cache_busy = false;
        self.cache_error = Some(message.to_string());
        self.snapshot()
    }

    /// 兼容同步入口：重新读取缓存概览；失败时保留旧概览并记录可读错误。
    pub fn refresh_cache_overview(&mut self) -> MaintenanceState {
        let task = self.prepare_refresh_cache_overview();
        let result = task.run();
        self.apply_cache_overview_result(result)
    }

    /// 返回后台缓存清理任务并立即清旧反馈/置 busy；UI 回调完成后再归并结果。
    pub fn prepare_clear_cache(
        &mut self,
        kind: Option<CacheKind>,
    ) -> (ClearCacheTask, MaintenanceState) {
        self.clear_feedback();
        self.cache_busy = true;
        let task = ClearCacheTask {
            clear_cache: self.clear_cache.clone(),
            load_cache_overview: self.load_cache_overview.clone(),
            kind,
        };
        (task, self.snapshot())
    }

    pub fn apply_clear_cache_result(
        &mut self,
        label: &str,
        result: Result<CacheClearResult, ReadingError>,
        reload: Result<CacheOverview, ReadingError>,
    ) -> (MaintenanceState, Result<CacheClearResult, ReadingError>) {
        self.cache_busy = false;
        let outcome = match &result {
            Ok(cleared) if cleared.failed_entries == 0 => {
                self.cache_message = Some(format!(
                    "已清理{}缓存：{} 条，释放 {}；书架、进度、书源、订阅与设置均未受影响",
                    label,
                    cleared.cleared_entries,
                    format_bytes(cleared.freed_bytes)
                ));
                self.cache_error = None;
                self.last_error = None;
                Ok(cleared.clone())
            }
            Ok(cleared) => {
                // OBS-042：部分清理失败不得显示成功文案，明确已清理条数与剩余失败条数。
                self.cache_message = None;
                self.cache_error = Some(format!(
                    "清理{}缓存部分失败：已清理 {} 条，剩余 {} 条清理失败，请稍后重试",
                    label, cleared.cleared_entries, cleared.failed_entries
                ));
                Err(ReadingError::Storage(format!("清理{}缓存部分失败", label)))
            }
            Err(error) => {
                self.cache_message = None;
                self.cache_error = Some(crate::safe_error_text(
                    error,
                    &format!("清理{}缓存失败，请稍后重试", label),
                ));
                Err(error.clone())
            }
        };
        self.apply_overview_after_clear(reload, outcome.is_ok());
        (self.snapshot(), outcome)
    }

    fn apply_overview_after_clear(
        &mut self,
        overview: Result<CacheOverview, ReadingError>,
        clear_ok: bool,
    ) {
        match overview {
            Ok(overview) => {
                self.apply_overview(overview);
                if clear_ok {
                    self.cache_error = None;
                }
            }
            Err(error) => {
                if self.cache_overview.is_none() {
                    self.cache_status = CacheStatus::Error;
                }
                if clear_ok {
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

    /// 兼容同步入口：清理指定分类或全部内容缓存；失败保留可读错误并尽力刷新真实剩余概览。
    pub fn clear_cache(
        &mut self,
        kind: Option<CacheKind>,
    ) -> Result<CacheClearResult, ReadingError> {
        let label = kind.map(CacheKind::label).unwrap_or("全部");
        let (task, _) = self.prepare_clear_cache(kind);
        let (result, reload) = task.run();
        let (_, outcome) = self.apply_clear_cache_result(label, result, reload);
        outcome
    }

    /// 兼容命令：委托章节分类清理。
    pub fn prepare_export_diagnostics(
        &mut self,
        now_ms: i64,
        app_version: &str,
    ) -> (DiagnosticsExportTask, MaintenanceState) {
        self.clear_feedback();
        self.diagnostics_busy = true;
        let task = DiagnosticsExportTask {
            export_diagnostics: self.export_diagnostics.clone(),
            now_ms,
            app_version: app_version.to_string(),
            network_failures: self.recent_network_failures.clone(),
        };
        (task, self.snapshot())
    }

    pub fn apply_export_diagnostics_result(
        &mut self,
        result: Result<DiagnosticReport, ReadingError>,
    ) -> MaintenanceState {
        self.diagnostics_busy = false;
        match result {
            Ok(_) => {
                self.diagnostics_message = Some("诊断报告已导出".into());
                self.last_error = None;
            }
            Err(error) => {
                self.diagnostics_message = None;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "导出诊断报告失败，请稍后重试",
                ));
            }
        }
        self.snapshot()
    }

    pub fn fail_diagnostics_task(&mut self, message: &str) -> MaintenanceState {
        self.diagnostics_busy = false;
        self.diagnostics_message = None;
        self.last_error = Some(message.to_string());
        self.snapshot()
    }

    /// 兼容同步入口：生成诊断报告文件。
    pub fn export_diagnostics(
        &mut self,
        now_ms: i64,
        app_version: &str,
    ) -> Result<DiagnosticReport, ReadingError> {
        let (task, _) = self.prepare_export_diagnostics(now_ms, app_version);
        let result = task.run();
        self.apply_export_diagnostics_result(result.clone());
        result
    }
}
