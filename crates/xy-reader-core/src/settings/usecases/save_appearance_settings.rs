use std::sync::Arc;

use crate::settings::{AppearanceSettings, SettingsRepository};
use crate::ReadingError;

pub struct SaveAppearanceSettings {
    settings: Arc<dyn SettingsRepository>,
}

impl SaveAppearanceSettings {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    /// 校验后写入 `appearance.settings`；非法版本/字段由校验拒绝。
    pub fn execute(
        &self,
        settings: AppearanceSettings,
    ) -> Result<AppearanceSettings, ReadingError> {
        let settings = settings.validated()?;
        self.settings.save_appearance(&settings)?;
        Ok(settings)
    }
}
