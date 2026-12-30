//! 壳层组合根字体端口：平台 `FontManager` → `xy-reader-text` `FontStackProvider`（XY-PLAN-015 Phase 3/5/6；M5-4 迁入新文本层）。
//!
//! 平台字体注册表只在组合根内部持有；文本层只接收受限 `FontStack`，不反向依赖 platform。
//! 下载/导入等耗时动作由 Binder 在后台线程完成网络与文件读取，管理器锁内只做短临界区校验/落盘。

use std::path::PathBuf;
use std::sync::Mutex;

#[cfg(test)]
use xy_reader_model::FONT_FAMILY_SYSTEM_DEFAULT;
use xy_reader_platform::{FontManager, ImportedFont};
use xy_reader_text::{FontStack, FontStackProvider};

// Binder 只依赖组合根端口：在此重导出平台字体 DTO/状态与官方规格查询，避免 UI 层直引 platform。
pub(crate) use xy_reader_platform::{BuiltinFontSpec, FontEntry, FontStatus};

/// 官方三款内置字体规格（无注册表时的目录回退与测试使用）。
pub(crate) fn official_builtin_specs() -> Vec<BuiltinFontSpec> {
    xy_reader_platform::official_builtin_specs()
}

pub(crate) fn builtin_license_text() -> &'static str {
    xy_reader_platform::builtin_license_text()
}

pub(crate) struct RegistryFontProvider {
    manager: Mutex<FontManager>,
}

impl RegistryFontProvider {
    pub(crate) fn open(data_dir: PathBuf) -> Self {
        Self {
            manager: Mutex::new(FontManager::open(data_dir)),
        }
    }

    /// 系统默认中文字体是否可用（仅字体设置测试断言用）；排版不再据此切换引擎。
    #[cfg(test)]
    pub(crate) fn system_default_ready(&self) -> bool {
        self.manager
            .lock()
            .map(|manager| manager.font_stack_for(FONT_FAMILY_SYSTEM_DEFAULT).is_ok())
            .unwrap_or(false)
    }

    pub(crate) fn catalog(&self) -> Vec<FontEntry> {
        self.manager
            .lock()
            .map(|manager| manager.catalog())
            .unwrap_or_default()
    }

    pub(crate) fn official_specs(&self) -> Vec<BuiltinFontSpec> {
        self.manager
            .lock()
            .map(|manager| manager.official_specs().to_vec())
            .unwrap_or_default()
    }

    pub(crate) fn builtin_spec(&self, logical_id: &str) -> Result<BuiltinFontSpec, String> {
        let manager = self.lock()?;
        manager
            .official_specs()
            .iter()
            .find(|spec| spec.logical_id == logical_id)
            .cloned()
            .ok_or_else(|| format!("未知字体：{logical_id}"))
    }

    pub(crate) fn install_builtin(
        &self,
        logical_id: &str,
        font_bytes: Vec<u8>,
        license_text: String,
    ) -> Result<(), String> {
        self.lock()?
            .install_builtin_bytes(logical_id, font_bytes, license_text)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn record_failure(&self, logical_id: &str, message: String) -> Result<(), String> {
        self.lock()?.record_failure(logical_id, message);
        Ok(())
    }

    pub(crate) fn import_font(&self, filename: &str, bytes: &[u8]) -> Result<ImportedFont, String> {
        self.lock()?
            .import_font(filename, bytes)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn remove_font(&self, logical_id: &str) -> Result<String, String> {
        self.lock()?
            .remove_font(logical_id)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn set_active(&self, logical_id: &str) -> Result<(), String> {
        self.lock()?
            .set_active(logical_id)
            .map_err(|error| error.to_string())
    }

    /// 仅当注册表 active 与设置事实源不一致时才落盘，返回是否发生了收敛。
    pub(crate) fn sync_active(&self, logical_id: &str) -> Result<bool, String> {
        let mut manager = self.lock()?;
        if manager.active_font() == logical_id {
            return Ok(false);
        }
        manager
            .set_active(logical_id)
            .map_err(|error| error.to_string())?;
        Ok(true)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, FontManager>, String> {
        self.manager
            .lock()
            .map_err(|_| "字体注册表锁已损坏".to_string())
    }
}

impl FontStackProvider for RegistryFontProvider {
    fn font_stack_for(&self, logical_id: &str) -> Result<FontStack, String> {
        self.lock()?
            .font_stack_for(logical_id)
            .map_err(|error| error.to_string())
    }
}
