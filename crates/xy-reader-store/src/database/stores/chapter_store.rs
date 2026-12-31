use crate::{ChapterStore, DataError};
use rusqlite::{params, OptionalExtension};
use xy_reader_model::*;

use crate::database::connection::{db_err, unix_now_ms, SqliteReaderStore};
use crate::database::mappers::*;

impl ChapterStore for SqliteReaderStore {
    fn list_chapters(&self, book_id: &str) -> Result<Vec<Chapter>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {CHAPTER_COLUMNS} FROM chapters WHERE book_id = ?1 ORDER BY chapter_index ASC"
        );
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement
            .query_map(params![book_id], map_chapter)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn get_chapter(&self, chapter_id: &str) -> Result<Option<Chapter>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!("SELECT {CHAPTER_COLUMNS} FROM chapters WHERE id = ?1");
        conn.query_row(&sql, params![chapter_id], map_chapter)
            .optional()
            .map_err(db_err)
    }

    fn replace_chapters(&self, book_id: &str, chapters: &[Chapter]) -> Result<(), DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        tx.execute("DELETE FROM chapters WHERE book_id = ?1", params![book_id])
            .map_err(db_err)?;
        let now = unix_now_ms();
        {
            let mut statement = tx
                .prepare(
                    "INSERT INTO chapters (
                        id, book_id, chapter_index, url, title, is_volume, base_url,
                        created_at, updated_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                )
                .map_err(db_err)?;
            for chapter in chapters {
                if chapter.book_id != book_id {
                    return Err(DataError::Invalid(format!(
                        "chapter {} belongs to {}, expected {}",
                        chapter.id, chapter.book_id, book_id
                    )));
                }
                statement
                    .execute(params![
                        chapter.id,
                        chapter.book_id,
                        chapter.chapter_index,
                        chapter.url,
                        chapter.title,
                        i64::from(chapter.is_volume),
                        chapter.base_url,
                        now,
                        now,
                    ])
                    .map_err(db_err)?;
            }
        }
        tx.commit().map_err(db_err)?;
        Ok(())
    }
}
