use std::path::PathBuf;
use std::sync::Arc;

use rusqlite::Connection;
use xy_reader_model::{DiagnosticSnapshot, DiagnosticsPort, ReadingError};

use crate::database::SqliteReaderStore;

pub struct DiagnosticService {
    store: Arc<SqliteReaderStore>,
    dir: PathBuf,
}

impl DiagnosticService {
    pub fn new(store: Arc<SqliteReaderStore>, dir: impl Into<PathBuf>) -> Self {
        Self {
            store,
            dir: dir.into(),
        }
    }
}

fn count(conn: &Connection, table: &str) -> Result<i64, ReadingError> {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .map_err(|error| ReadingError::Storage(error.to_string()))
}

impl DiagnosticsPort for DiagnosticService {
    fn collect_snapshot(&self) -> Result<DiagnosticSnapshot, ReadingError> {
        let conn = self
            .store
            .lock()
            .map_err(|error| ReadingError::Storage(error.to_string()))?;
        let schema_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|error| ReadingError::Storage(error.to_string()))?;
        Ok(DiagnosticSnapshot {
            schema_version,
            books: count(&conn, "books")?,
            chapters: count(&conn, "chapters")?,
            bookmarks: count(&conn, "bookmarks")?,
            book_sources: count(&conn, "book_sources")?,
            subscription_sources: count(&conn, "subscription_sources")?,
            subscription_articles: count(&conn, "subscription_articles")?,
            reading_sessions: count(&conn, "reading_sessions")?,
            replace_rules: count(&conn, "replace_rules")?,
            txt_toc_rules: count(&conn, "txt_toc_rules")?,
            dict_rules: count(&conn, "dict_rules")?,
            local_books: count(&conn, "local_book_files")?,
        })
    }

    fn write_report(&self, file_name: &str, content: &str) -> Result<String, ReadingError> {
        if file_name.trim().is_empty()
            || file_name.contains('/')
            || file_name.contains('\\')
            || file_name.contains("..")
        {
            return Err(ReadingError::InvalidInput("诊断文件名无效".into()));
        }
        std::fs::create_dir_all(&self.dir)
            .map_err(|error| ReadingError::Storage(format!("创建诊断目录失败：{error}")))?;
        let path = self.dir.join(file_name);
        std::fs::write(&path, content)
            .map_err(|error| ReadingError::Storage(format!("写入诊断报告失败：{error}")))?;
        Ok(path.to_string_lossy().to_string())
    }
}
