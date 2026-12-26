//! 壳层组合根字体端口：平台 `FontManager` → store `FontStackProvider`（XY-PLAN-015 Phase 3/5）。
//!
//! 平台字体注册表只在组合根内部持有；store 只接收受限 `FontStack`，不反向依赖 platform。

use std::path::PathBuf;
use std::sync::Mutex;

use xy_reader_platform::FontManager;
use xy_reader_store::{FontStack, FontStackProvider, SYSTEM_DEFAULT_FONT_ID};

pub(crate) struct RegistryFontProvider {
    manager: Mutex<FontManager>,
}

impl RegistryFontProvider {
    pub(crate) fn open(data_dir: PathBuf) -> Self {
        Self {
            manager: Mutex::new(FontManager::open(data_dir)),
        }
    }

    /// 系统默认中文字体可用时才启用 Parley 生产链路；缺失时由装配方回退旧兼容引擎。
    pub(crate) fn system_default_ready(&self) -> bool {
        self.manager
            .lock()
            .map(|manager| manager.font_stack_for(SYSTEM_DEFAULT_FONT_ID).is_ok())
            .unwrap_or(false)
    }
}

impl FontStackProvider for RegistryFontProvider {
    fn font_stack_for(&self, logical_id: &str) -> Result<FontStack, String> {
        self.manager
            .lock()
            .map_err(|_| "字体注册表锁已损坏".to_string())?
            .font_stack_for(logical_id)
            .map_err(|error| error.to_string())
    }
}
