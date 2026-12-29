use std::sync::Arc;

use crate::settings::{CacheSettings, SettingsRepository};
use crate::ReadingError;

/// 加载缓存设置（缺失返回默认值；损坏/越界返回明确错误，不静默覆盖）。
pub struct LoadCacheSettings {
    settings: Arc<dyn SettingsRepository>,
}

impl LoadCacheSettings {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    pub fn execute(&self) -> Result<CacheSettings, ReadingError> {
        self.settings.load_cache_settings()?.validated()
    }
}
