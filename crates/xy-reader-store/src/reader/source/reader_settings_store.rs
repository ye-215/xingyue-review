use crate::DataError;

pub trait ReaderSettingsStore: Send + Sync {
    fn get_setting(&self, key: &str) -> Result<Option<String>, DataError>;
    fn set_setting(&self, key: &str, value_json: &str, updated_at: i64) -> Result<(), DataError>;
}
