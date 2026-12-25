use std::sync::Arc;

use crate::reader::{ReaderSettings, ReaderSettingsRepository};
use crate::ReadingError;

pub struct LoadReaderSettings {
    settings: Arc<dyn ReaderSettingsRepository>,
}

impl LoadReaderSettings {
    pub fn new(settings: Arc<dyn ReaderSettingsRepository>) -> Self {
        Self { settings }
    }

    pub fn execute(&self) -> Result<ReaderSettings, ReadingError> {
        Ok(self.settings.load()?.sanitized())
    }
}
