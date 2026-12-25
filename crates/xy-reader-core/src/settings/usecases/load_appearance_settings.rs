use std::sync::Arc;

use crate::settings::{AppearanceSettings, SettingsRepository};
use crate::ReadingError;

pub struct LoadAppearanceSettings {
    settings: Arc<dyn SettingsRepository>,
}

impl LoadAppearanceSettings {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    pub fn execute(&self) -> Result<AppearanceSettings, ReadingError> {
        self.settings.load_appearance()?.validated()
    }
}
