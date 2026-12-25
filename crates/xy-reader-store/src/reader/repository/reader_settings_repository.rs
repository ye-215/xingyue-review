use std::sync::Arc;

use xy_reader_model::{Clock, ReaderSettings, ReaderSettingsRepository, ReadingError};

use crate::reader::source::ReaderSettingsStore;
use crate::DataError;

const READER_SETTINGS_KEY: &str = "reader.settings";

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

/// E1 设置仓储：整份阅读设置存为 `app_settings` 的一条命名空间 JSON。
pub struct DefaultReaderSettingsRepository {
    store: Arc<dyn ReaderSettingsStore>,
    clock: Arc<dyn Clock>,
}

impl DefaultReaderSettingsRepository {
    pub fn new(store: Arc<dyn ReaderSettingsStore>, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }
}

impl ReaderSettingsRepository for DefaultReaderSettingsRepository {
    fn load(&self) -> Result<ReaderSettings, ReadingError> {
        let raw = self
            .store
            .get_setting(READER_SETTINGS_KEY)
            .map_err(map_err)?;
        let settings = raw
            .and_then(|json| serde_json::from_str::<ReaderSettings>(&json).ok())
            .map(ReaderSettings::sanitized)
            .unwrap_or_default();
        Ok(settings)
    }

    fn save(&self, settings: &ReaderSettings) -> Result<(), ReadingError> {
        let settings = settings.clone().sanitized();
        let json = serde_json::to_string(&settings)
            .map_err(|error| ReadingError::Storage(format!("serialize settings: {error}")))?;
        self.store
            .set_setting(READER_SETTINGS_KEY, &json, self.clock.now_ms())
            .map_err(map_err)
    }
}
