use rusqlite::{params, OptionalExtension};
use xy_reader_data::{DataError, ReadingProgressStore};
use xy_reader_model::*;

use crate::database::connection::{db_err, SqliteReaderStore};
use crate::database::mappers::*;

impl ReadingProgressStore for SqliteReaderStore {
    fn get_progress(&self, book_id: &str) -> Result<Option<ReadingProgress>, DataError> {
        let conn = self.lock()?;
        let sql = format!("SELECT {PROGRESS_COLUMNS} FROM read_progress WHERE book_id = ?1");
        conn.query_row(&sql, params![book_id], map_progress)
            .optional()
            .map_err(db_err)
    }

    fn save_progress_if_newer(
        &self,
        progress: &ReadingProgress,
    ) -> Result<SaveProgressOutcome, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let existing: Option<i64> = tx
            .query_row(
                "SELECT updated_at FROM read_progress WHERE book_id = ?1",
                params![progress.book_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;

        if let Some(existing) = existing {
            if progress.updated_at < existing {
                tx.commit().map_err(db_err)?;
                return Ok(SaveProgressOutcome::IgnoredStale);
            }
        }

        let chapter_id = progress
            .anchor
            .chapter_id
            .as_deref()
            .filter(|value| !value.is_empty());
        tx.execute(
            "INSERT INTO read_progress (
                book_id, chapter_id, chapter_url, chapter_index, chapter_offset,
                chapter_title, device_id, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(book_id) DO UPDATE SET
                chapter_id = excluded.chapter_id,
                chapter_url = excluded.chapter_url,
                chapter_index = excluded.chapter_index,
                chapter_offset = excluded.chapter_offset,
                chapter_title = excluded.chapter_title,
                device_id = excluded.device_id,
                updated_at = excluded.updated_at",
            params![
                progress.book_id,
                chapter_id,
                progress.anchor.chapter_url,
                progress.anchor.chapter_index,
                progress.anchor.chapter_offset,
                progress.chapter_title,
                progress.device_id,
                progress.updated_at,
            ],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(SaveProgressOutcome::Saved)
    }
}
