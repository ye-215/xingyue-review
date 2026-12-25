use rusqlite::Row;
use xy_reader_data::CacheEntry;

pub(crate) const CACHE_COLUMNS: &str =
    "cache_key, kind, book_id, chapter_id, relative_path, content_hash, \
    etag, byte_size, fetched_at, last_accessed_at, expires_at";

pub(crate) fn map_cache_entry(row: &Row<'_>) -> rusqlite::Result<CacheEntry> {
    Ok(CacheEntry {
        cache_key: row.get(0)?,
        kind: row.get(1)?,
        book_id: row.get(2)?,
        chapter_id: row.get(3)?,
        relative_path: row.get(4)?,
        content_hash: row.get(5)?,
        etag: row.get(6)?,
        byte_size: row.get(7)?,
        fetched_at: row.get(8)?,
        last_accessed_at: row.get(9)?,
        expires_at: row.get(10)?,
    })
}
