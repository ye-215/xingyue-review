use crate::{DataError, ExploreCacheEntry, ExploreCacheStore};
use rusqlite::{params, OptionalExtension};

use crate::database::connection::{db_err, SqliteReaderStore};

impl ExploreCacheStore for SqliteReaderStore {
    fn get_explore_cache(&self, key: &str) -> Result<Option<ExploreCacheEntry>, DataError> {
        let conn = self.lock_read()?;
        conn.query_row(
            "SELECT key, value, expires_at, created_at, last_accessed_at
             FROM cache_entries WHERE key = ?1",
            params![key],
            |row| {
                Ok(ExploreCacheEntry {
                    key: row.get(0)?,
                    value: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    expires_at: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                    created_at: row.get(3)?,
                    last_accessed_at: row.get(4)?,
                })
            },
        )
        .optional()
        .map_err(db_err)
    }

    fn put_explore_cache(&self, entry: &ExploreCacheEntry) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO cache_entries(key, value, expires_at, created_at, last_accessed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(key) DO UPDATE SET
                value = excluded.value,
                expires_at = excluded.expires_at,
                created_at = excluded.created_at,
                last_accessed_at = excluded.last_accessed_at",
            params![
                entry.key,
                entry.value,
                entry.expires_at,
                entry.created_at,
                entry.last_accessed_at
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn touch_explore_cache(&self, key: &str, now_ms: i64) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE cache_entries SET last_accessed_at = ?2 WHERE key = ?1",
            params![key, now_ms],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn delete_explore_cache(&self, key: &str) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute("DELETE FROM cache_entries WHERE key = ?1", params![key])
            .map_err(db_err)?;
        Ok(())
    }

    fn purge_expired_explore_cache(&self, now_ms: i64) -> Result<u64, DataError> {
        let conn = self.lock()?;
        let removed = conn
            .execute(
                "DELETE FROM cache_entries WHERE expires_at > 0 AND expires_at <= ?1",
                params![now_ms],
            )
            .map_err(db_err)?;
        Ok(removed as u64)
    }
}
