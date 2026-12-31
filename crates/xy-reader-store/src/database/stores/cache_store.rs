use crate::{CacheEntry, CacheStore, DataError};
use rusqlite::{params, OptionalExtension};

use crate::database::connection::{db_err, SqliteReaderStore};
use crate::database::mappers::*;

impl CacheStore for SqliteReaderStore {
    fn get_cache_entry(&self, cache_key: &str) -> Result<Option<CacheEntry>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!("SELECT {CACHE_COLUMNS} FROM content_cache_entries WHERE cache_key = ?1");
        conn.query_row(&sql, params![cache_key], map_cache_entry)
            .optional()
            .map_err(db_err)
    }

    fn upsert_cache_entry(&self, entry: &CacheEntry) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO content_cache_entries (
                cache_key, kind, book_id, chapter_id, relative_path, content_hash,
                etag, byte_size, fetched_at, last_accessed_at, expires_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(cache_key) DO UPDATE SET
                kind = excluded.kind,
                book_id = excluded.book_id,
                chapter_id = excluded.chapter_id,
                relative_path = excluded.relative_path,
                content_hash = excluded.content_hash,
                etag = excluded.etag,
                byte_size = excluded.byte_size,
                fetched_at = excluded.fetched_at,
                last_accessed_at = excluded.last_accessed_at,
                expires_at = excluded.expires_at",
            params![
                entry.cache_key,
                entry.kind,
                entry.book_id,
                entry.chapter_id,
                entry.relative_path,
                entry.content_hash,
                entry.etag,
                entry.byte_size,
                entry.fetched_at,
                entry.last_accessed_at,
                entry.expires_at,
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn list_cache_entries_by_kind(&self, kind: &str) -> Result<Vec<CacheEntry>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {CACHE_COLUMNS} FROM content_cache_entries WHERE kind = ?1 ORDER BY fetched_at DESC"
        );
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement
            .query_map(params![kind], map_cache_entry)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn list_all_cache_entries(&self) -> Result<Vec<CacheEntry>, DataError> {
        let conn = self.lock()?;
        let sql =
            format!("SELECT {CACHE_COLUMNS} FROM content_cache_entries ORDER BY kind, cache_key");
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement.query_map([], map_cache_entry).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn delete_cache_entry(&self, cache_key: &str) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM content_cache_entries WHERE cache_key = ?1",
            params![cache_key],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn touch_cache_entry(&self, cache_key: &str, now_ms: i64) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE content_cache_entries SET last_accessed_at = ?1 WHERE cache_key = ?2",
            params![now_ms, cache_key],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn list_cache_entries_by_book(&self, book_id: &str) -> Result<Vec<CacheEntry>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {CACHE_COLUMNS} FROM content_cache_entries WHERE book_id = ?1 ORDER BY last_accessed_at ASC, fetched_at ASC"
        );
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement
            .query_map(params![book_id], map_cache_entry)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }
}
