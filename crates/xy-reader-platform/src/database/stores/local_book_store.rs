use rusqlite::{params, OptionalExtension};
use xy_reader_data::{DataError, LocalBookStore};
use xy_reader_model::LocalBookFile;

use crate::database::connection::{db_err, SqliteReaderStore};

impl LocalBookStore for SqliteReaderStore {
    fn save_local_book_file(&self, file: &LocalBookFile, now_ms: i64) -> Result<(), DataError> {
        let conn = self.lock()?;
        conn.execute(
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
                now_ms
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn get_local_book_file(&self, book_id: &str) -> Result<Option<LocalBookFile>, DataError> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT book_id, file_path, encoding, file_len
             FROM local_book_files WHERE book_id = ?1",
            params![book_id],
            |row| {
                Ok(LocalBookFile {
                    book_id: row.get(0)?,
                    file_path: row.get(1)?,
                    encoding: row.get(2)?,
                    file_len: row.get(3)?,
                })
            },
        )
        .optional()
        .map_err(db_err)
    }
}
