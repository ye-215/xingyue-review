use rusqlite::{params, OptionalExtension};
use xy_reader_data::{DataError, ReaderSettingsStore};

use crate::database::connection::{db_err, SqliteReaderStore};

impl ReaderSettingsStore for SqliteReaderStore {
    fn get_setting(&self, key: &str) -> Result<Option<String>, DataError> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT value_json FROM app_settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)
    }

    fn set_setting(&self, key: &str, value_json: &str, updated_at: i64) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO app_settings(key, value_json, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET
                value_json = excluded.value_json,
                updated_at = excluded.updated_at",
            params![key, value_json, updated_at],
        )
        .map_err(db_err)?;
        Ok(())
    }
}
