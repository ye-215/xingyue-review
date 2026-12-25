use std::sync::Arc;

use crate::reader::{ReaderSettings, ReaderSettingsRepository};
use crate::ReadingError;

pub struct SaveReaderSettings {
    settings: Arc<dyn ReaderSettingsRepository>,
}

impl SaveReaderSettings {
    pub fn new(settings: Arc<dyn ReaderSettingsRepository>) -> Self {
        Self { settings }
    }

    /// 先规整再持久化，返回实际写入的配置；保存失败由仓储返回错误。
    pub fn execute(&self, settings: ReaderSettings) -> Result<ReaderSettings, ReadingError> {
        let settings = settings.sanitized();
        self.settings.save(&settings)?;
        Ok(settings)
    }
}
