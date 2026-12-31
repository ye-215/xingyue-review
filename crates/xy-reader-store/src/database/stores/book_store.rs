use crate::{BookStore, DataError};
use rusqlite::{params, OptionalExtension};
use xy_reader_model::*;

use crate::database::connection::{db_err, SqliteReaderStore};
use crate::database::mappers::*;
use rusqlite::Transaction;

impl BookStore for SqliteReaderStore {
    fn list_books(&self) -> Result<Vec<Book>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!("SELECT {BOOK_COLUMNS} FROM books ORDER BY manual_order DESC, updated_at DESC, name ASC, id ASC");
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement.query_map([], map_book).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn get_book(&self, book_id: &str) -> Result<Option<Book>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!("SELECT {BOOK_COLUMNS} FROM books WHERE id = ?1");
        conn.query_row(&sql, params![book_id], map_book)
            .optional()
            .map_err(db_err)
    }

    fn find_book_by_source_url(
        &self,
        source_key: &str,
        book_url: &str,
    ) -> Result<Option<Book>, DataError> {
        let conn = self.lock_read()?;
        let sql =
            format!("SELECT {BOOK_COLUMNS} FROM books WHERE source_key = ?1 AND book_url = ?2");
        conn.query_row(&sql, params![source_key, book_url], map_book)
            .optional()
            .map_err(db_err)
    }

    fn upsert_book(&self, book: &Book) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO books (
                id, source_id, source_key, source_name, book_url, toc_url, name, author,
                book_type, cover_url, intro, total_chapter_count, latest_chapter_title,
                created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
             ON CONFLICT(id) DO UPDATE SET
                source_id = excluded.source_id,
                source_key = excluded.source_key,
                source_name = excluded.source_name,
                book_url = excluded.book_url,
                toc_url = excluded.toc_url,
                name = excluded.name,
                author = excluded.author,
                book_type = excluded.book_type,
                cover_url = excluded.cover_url,
                intro = excluded.intro,
                total_chapter_count = excluded.total_chapter_count,
                latest_chapter_title = excluded.latest_chapter_title,
                updated_at = excluded.updated_at",
            params![
                book.id,
                book.source_id,
                book.source_key,
                book.source_name,
                book.book_url,
                book.toc_url,
                book.name,
                book.author,
                book.book_type,
                book.cover_url,
                book.intro,
                book.total_chapter_count,
                book.latest_chapter_title,
                book.created_at,
                book.updated_at,
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn replace_book_with_chapters(
        &self,
        book: &Book,
        chapters: &[Chapter],
        progress: Option<&ReadingProgress>,
        bookmarks: &[Bookmark],
        local_file: Option<&LocalBookFile>,
        now_ms: i64,
    ) -> Result<(), DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        upsert_book_tx(&tx, book)?;
        insert_chapters_tx(&tx, &book.id, chapters, now_ms)?;
        if let Some(file) = local_file {
            save_local_file_tx(&tx, file, now_ms)?;
        }
        if let Some(progress) = progress {
            save_progress_tx(&tx, progress)?;
        }
        update_bookmarks_tx(&tx, &book.id, bookmarks)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    fn set_book_manual_order(
        &self,
        book_id: &str,
        manual_order: i64,
        _now_ms: i64,
    ) -> Result<bool, DataError> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE books SET manual_order = ?2 WHERE id = ?1",
                params![book_id, manual_order],
            )
            .map_err(db_err)?;
        Ok(changed > 0)
    }

    fn delete_book(&self, book_id: &str) -> Result<bool, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        tx.execute(
            "DELETE FROM content_cache_entries WHERE book_id = ?1",
            params![book_id],
        )
        .map_err(db_err)?;
        let changed = tx
            .execute("DELETE FROM books WHERE id = ?1", params![book_id])
            .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(changed > 0)
    }

    fn set_book_pinned(&self, book_id: &str, pinned: bool) -> Result<bool, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let exists: Option<String> = tx
            .query_row(
                "SELECT id FROM books WHERE id = ?1",
                params![book_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        if exists.is_none() {
            tx.commit().map_err(db_err)?;
            return Ok(false);
        }
        let order = if pinned {
            let max_order: i64 = tx
                .query_row(
                    "SELECT COALESCE(MAX(manual_order), 0) FROM books",
                    [],
                    |row| row.get(0),
                )
                .map_err(db_err)?;
            BOOK_PIN_BASE.max(max_order.saturating_add(1))
        } else {
            0
        };
        tx.execute(
            "UPDATE books SET manual_order = ?2 WHERE id = ?1",
            params![book_id, order],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(true)
    }

    fn set_books_manual_order(&self, ordered_book_ids: &[String]) -> Result<bool, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        for (index, book_id) in ordered_book_ids.iter().enumerate() {
            let order = BOOK_PIN_BASE - 1 - index as i64;
            let changed = tx
                .execute(
                    "UPDATE books SET manual_order = ?2 WHERE id = ?1",
                    params![book_id, order],
                )
                .map_err(db_err)?;
            if changed != 1 {
                return Err(DataError::Invalid(format!("书籍不存在：{book_id}")));
            }
        }
        tx.commit().map_err(db_err)?;
        Ok(true)
    }

    fn delete_books(&self, book_ids: &[String]) -> Result<usize, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let mut deleted = 0usize;
        for book_id in book_ids {
            tx.execute(
                "DELETE FROM content_cache_entries WHERE book_id = ?1",
                params![book_id],
            )
            .map_err(db_err)?;
            deleted += tx
                .execute("DELETE FROM books WHERE id = ?1", params![book_id])
                .map_err(db_err)?;
        }
        tx.commit().map_err(db_err)?;
        Ok(deleted)
    }
}

fn upsert_book_tx(tx: &Transaction<'_>, book: &Book) -> Result<(), DataError> {
    tx.execute(
        "INSERT INTO books (
            id, source_id, source_key, source_name, book_url, toc_url, name, author,
            book_type, cover_url, intro, total_chapter_count, latest_chapter_title,
            created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
         ON CONFLICT(id) DO UPDATE SET
            source_id = excluded.source_id,
            source_key = excluded.source_key,
            source_name = excluded.source_name,
            book_url = excluded.book_url,
            toc_url = excluded.toc_url,
            name = excluded.name,
            author = excluded.author,
            book_type = excluded.book_type,
            cover_url = excluded.cover_url,
            intro = excluded.intro,
            total_chapter_count = excluded.total_chapter_count,
            latest_chapter_title = excluded.latest_chapter_title,
            updated_at = excluded.updated_at",
        params![
            book.id,
            book.source_id,
            book.source_key,
            book.source_name,
            book.book_url,
            book.toc_url,
            book.name,
            book.author,
            book.book_type,
            book.cover_url,
            book.intro,
            book.total_chapter_count,
            book.latest_chapter_title,
            book.created_at,
            book.updated_at,
        ],
    )
    .map_err(db_err)?;
    Ok(())
}

fn insert_chapters_tx(
    tx: &Transaction<'_>,
    book_id: &str,
    chapters: &[Chapter],
    now_ms: i64,
) -> Result<(), DataError> {
    tx.execute("DELETE FROM chapters WHERE book_id = ?1", params![book_id])
        .map_err(db_err)?;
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
                now_ms,
                now_ms,
            ])
            .map_err(db_err)?;
    }
    Ok(())
}

fn save_local_file_tx(
    tx: &Transaction<'_>,
    file: &LocalBookFile,
    now_ms: i64,
) -> Result<(), DataError> {
    tx.execute(
        "INSERT INTO local_book_files (
            book_id, file_path, encoding, file_len, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?5)
         ON CONFLICT(book_id) DO UPDATE SET
            file_path = excluded.file_path,
            encoding = excluded.encoding,
            file_len = excluded.file_len,
            updated_at = excluded.updated_at",
        params![
            file.book_id,
            file.file_path,
            file.encoding,
            file.file_len,
            now_ms,
        ],
    )
    .map_err(db_err)?;
    Ok(())
}

fn save_progress_tx(tx: &Transaction<'_>, progress: &ReadingProgress) -> Result<(), DataError> {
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
    Ok(())
}

fn update_bookmarks_tx(
    tx: &Transaction<'_>,
    book_id: &str,
    bookmarks: &[Bookmark],
) -> Result<(), DataError> {
    for bookmark in bookmarks {
        tx.execute(
            "UPDATE bookmarks SET
                chapter_id = ?2, chapter_index = ?3, chapter_title = ?4, updated_at = ?5
             WHERE id = ?1 AND book_id = ?6",
            params![
                bookmark.id,
                bookmark.chapter_id,
                bookmark.chapter_index,
                bookmark.chapter_title,
                bookmark.updated_at,
                book_id,
            ],
        )
        .map_err(db_err)?;
    }
    Ok(())
}
