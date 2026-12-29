use std::sync::Arc;

use crate::settings::{CacheSettings, SettingsRepository};
use crate::ReadingError;

/// 校验并保存缓存设置；非法值拒绝写入，保留上次成功值。
pub struct SaveCacheSettings {
    settings: Arc<dyn SettingsRepository>,
}

impl SaveCacheSettings {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    pub fn execute(&self, settings: CacheSettings) -> Result<CacheSettings, ReadingError> {
        let settings = settings.validated()?;
        self.settings.save_cache_settings(&settings)?;
        Ok(settings)
    }
}
