use crate::{BookmarkStore, DataError};
use rusqlite::{params, Row};
use xy_reader_model::library::Bookmark;

use crate::database::connection::db_err;
use crate::database::SqliteReaderStore;

const SELECT_COLUMNS: &str = "id, book_id, book_name, book_author, chapter_id, chapter_index, \
    chapter_offset, chapter_title, excerpt, note, created_at, updated_at";

fn map_bookmark(row: &Row<'_>) -> rusqlite::Result<Bookmark> {
    Ok(Bookmark {
        id: row.get(0)?,
        book_id: row.get(1)?,
        book_name: row.get(2)?,
        book_author: row.get(3)?,
        chapter_id: row.get(4)?,
        chapter_index: row.get(5)?,
        chapter_offset: row.get(6)?,
        chapter_title: row.get(7)?,
        excerpt: row.get(8)?,
        note: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

impl BookmarkStore for SqliteReaderStore {
    fn find_bookmark_by_anchor(
        &self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> Result<Option<Bookmark>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {SELECT_COLUMNS} FROM bookmarks
             WHERE book_id = ?1 AND chapter_index = ?2 AND chapter_offset = ?3
             ORDER BY created_at ASC LIMIT 1"
        );
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let mut rows = stmt
            .query_map(
                params![book_id, chapter_index, chapter_offset],
                map_bookmark,
            )
            .map_err(db_err)?;
        match rows.next() {
            Some(row) => Ok(Some(row.map_err(db_err)?)),
            None => Ok(None),
        }
    }

    fn insert_bookmark(&self, bookmark: &Bookmark) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO bookmarks (
                id, book_id, book_name, book_author, chapter_id, chapter_index,
                chapter_offset, chapter_title, excerpt, note, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                bookmark.id,
                bookmark.book_id,
                bookmark.book_name,
                bookmark.book_author,
                bookmark.chapter_id,
                bookmark.chapter_index,
                bookmark.chapter_offset,
                bookmark.chapter_title,
                bookmark.excerpt,
                bookmark.note,
                bookmark.created_at,
                bookmark.updated_at,
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn delete_bookmark(&self, bookmark_id: &str) -> Result<bool, DataError> {
        let conn = self.lock()?;
        let affected = conn
            .execute("DELETE FROM bookmarks WHERE id = ?1", params![bookmark_id])
            .map_err(db_err)?;
        Ok(affected > 0)
    }

    fn list_bookmarks(&self, book_id: Option<&str>) -> Result<Vec<Bookmark>, DataError> {
        let conn = self.lock_read()?;
        let mut bookmarks = Vec::new();
        if let Some(book_id) = book_id {
            let sql = format!(
                "SELECT {SELECT_COLUMNS} FROM bookmarks
                 WHERE book_id = ?1
                 ORDER BY chapter_index ASC, chapter_offset ASC, created_at ASC"
            );
            let mut stmt = conn.prepare(&sql).map_err(db_err)?;
            let rows = stmt
                .query_map(params![book_id], map_bookmark)
                .map_err(db_err)?;
            for row in rows {
                bookmarks.push(row.map_err(db_err)?);
            }
        } else {
            let sql = format!(
                "SELECT {SELECT_COLUMNS} FROM bookmarks
                 ORDER BY updated_at DESC, created_at DESC"
            );
            let mut stmt = conn.prepare(&sql).map_err(db_err)?;
            let rows = stmt.query_map([], map_bookmark).map_err(db_err)?;
            for row in rows {
                bookmarks.push(row.map_err(db_err)?);
            }
        }
        Ok(bookmarks)
    }
}
