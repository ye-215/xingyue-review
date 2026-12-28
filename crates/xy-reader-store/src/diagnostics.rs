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

fn recent_errors(conn: &Connection) -> Result<Vec<String>, ReadingError> {
    let mut stmt = conn
        .prepare(
            "SELECT name, last_update_error FROM subscription_sources
             WHERE last_update_error IS NOT NULL AND trim(last_update_error) != ''
             ORDER BY updated_at DESC LIMIT 5",
        )
        .map_err(|error| ReadingError::Storage(error.to_string()))?;
    let rows = stmt
        .query_map([], |row| {
            let name: String = row.get(0)?;
            let error: String = row.get(1)?;
            Ok((name, error))
        })
        .map_err(|error| ReadingError::Storage(error.to_string()))?;
    let mut items = Vec::new();
    for row in rows {
        let (name, error) = row.map_err(|error| ReadingError::Storage(error.to_string()))?;
        let mut short: String = error.chars().take(120).collect();
        if error.chars().count() > 120 {
            short.push('…');
        }
        items.push(format!("订阅源「{}」：{}", name.trim(), short));
    }
    Ok(items)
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
            book_series: count(&conn, "book_series")?,
            read_progress: count(&conn, "read_progress")?,
            content_cache_entries: count(&conn, "content_cache_entries")?,
            app_settings: count(&conn, "app_settings")?,
            book_source_groups: count(&conn, "book_source_groups")?,
            book_source_group_members: count(&conn, "book_source_group_members")?,
            book_groups: count(&conn, "book_groups")?,
            book_group_members: count(&conn, "book_group_members")?,
            reading_book_totals: count(&conn, "reading_book_totals")?,
            reading_daily_stats: count(&conn, "reading_daily_stats")?,
            cache_entries: count(&conn, "cache_entries")?,
            recent_errors: recent_errors(&conn)?,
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
