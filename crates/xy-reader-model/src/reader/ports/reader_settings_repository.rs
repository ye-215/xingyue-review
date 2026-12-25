use crate::reader::ReaderSettings;
use crate::ReadingError;

pub trait ReaderSettingsRepository: Send + Sync {
    fn load(&self) -> Result<ReaderSettings, ReadingError>;
    fn save(&self, settings: &ReaderSettings) -> Result<(), ReadingError>;
}
