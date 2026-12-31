use std::collections::BTreeMap;

use crate::{DataError, ReadingSessionStore};
use rusqlite::{params, Transaction};
use xy_reader_model::reader::{
    DailyReadingTotals, ReadingBookTotal, ReadingSession, ReadingStatsOverview,
};
use xy_reader_model::LocalDateProvider;

use crate::database::connection::db_err;
use crate::database::SqliteReaderStore;

#[derive(Default)]
struct DailyAggregate {
    read_ms: i64,
    read_words: i64,
    first_read_at: i64,
    last_read_at: i64,
    updated_at: i64,
}

/// 按本地日期重算 `reading_daily_stats`：在 Rust 用注入的 `LocalDateProvider` 对每条会话
/// `start_at` 归日，再按 `(device_id, book_key, stat_date)` 聚合；不使用 SQLite `localtime`。
fn rebuild_daily_stats_tx(
    tx: &Transaction<'_>,
    local_date: &dyn LocalDateProvider,
    device_id: Option<&str>,
) -> Result<(), DataError> {
    let mut aggregates: BTreeMap<(String, String, String), DailyAggregate> = BTreeMap::new();
    {
        let mut stmt = tx
            .prepare(
                "SELECT device_id, book_key, start_at, end_at, word_count, created_at
                 FROM reading_sessions
                 WHERE (?1 IS NULL OR device_id = ?1)",
            )
            .map_err(db_err)?;
        let mut rows = stmt.query(params![device_id]).map_err(db_err)?;
        while let Some(row) = rows.next().map_err(db_err)? {
            let session_device: String = row.get(0).map_err(db_err)?;
            let book_key: String = row.get(1).map_err(db_err)?;
            let start_at: i64 = row.get(2).map_err(db_err)?;
            let end_at: i64 = row.get(3).map_err(db_err)?;
            let word_count: i64 = row.get(4).map_err(db_err)?;
            let created_at: i64 = row.get(5).map_err(db_err)?;
            let stat_date = local_date.local_date(start_at);
            let entry = aggregates
                .entry((session_device, book_key, stat_date))
                .or_insert_with(|| DailyAggregate {
                    read_ms: 0,
                    read_words: 0,
                    first_read_at: start_at,
                    last_read_at: end_at,
                    updated_at: created_at,
                });
            entry.read_ms = entry.read_ms.saturating_add((end_at - start_at).max(0));
            entry.read_words = entry.read_words.saturating_add(word_count);
            entry.first_read_at = entry.first_read_at.min(start_at);
            entry.last_read_at = entry.last_read_at.max(end_at);
            entry.updated_at = entry.updated_at.max(created_at);
        }
    }
    match device_id {
        Some(device_id) => {
            tx.execute(
                "DELETE FROM reading_daily_stats WHERE device_id = ?1",
                params![device_id],
            )
            .map_err(db_err)?;
        }
        None => {
            tx.execute("DELETE FROM reading_daily_stats", [])
                .map_err(db_err)?;
        }
    }
    let mut insert = tx
        .prepare(
            "INSERT INTO reading_daily_stats (
                device_id, book_key, stat_date, read_ms, read_words,
                first_read_at, last_read_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .map_err(db_err)?;
    for ((device, book_key, stat_date), aggregate) in aggregates {
        insert
            .execute(params![
                device,
                book_key,
                stat_date,
                aggregate.read_ms,
                aggregate.read_words,
                aggregate.first_read_at,
                aggregate.last_read_at,
                aggregate.updated_at,
            ])
            .map_err(db_err)?;
    }
    Ok(())
}

pub(crate) fn rebuild_device_summaries_tx(
    tx: &Transaction<'_>,
    device_id: &str,
    local_date: &dyn LocalDateProvider,
) -> Result<(), DataError> {
    tx.execute(
        "DELETE FROM reading_book_totals WHERE device_id = ?1",
        params![device_id],
    )
    .map_err(db_err)?;
    tx.execute(
        "INSERT INTO reading_book_totals (
            device_id, book_key, book_id, book_name, book_author,
            total_read_ms, last_read_at, updated_at
         )
         SELECT ?1, s.book_key,
            (SELECT x.book_id FROM reading_sessions x
             WHERE x.device_id = ?1 AND x.book_key = s.book_key AND x.book_id IS NOT NULL
             ORDER BY x.end_at DESC, x.created_at DESC LIMIT 1),
            (SELECT x.book_name FROM reading_sessions x
             WHERE x.device_id = ?1 AND x.book_key = s.book_key
             ORDER BY x.end_at DESC, x.created_at DESC LIMIT 1),
            (SELECT x.book_author FROM reading_sessions x
             WHERE x.device_id = ?1 AND x.book_key = s.book_key
             ORDER BY x.end_at DESC, x.created_at DESC LIMIT 1),
            COALESCE(SUM(MAX(s.end_at - s.start_at, 0)), 0),
            MAX(s.end_at),
            MAX(s.created_at)
         FROM reading_sessions s
         WHERE s.device_id = ?1
         GROUP BY s.book_key",
        params![device_id],
    )
    .map_err(db_err)?;
    rebuild_daily_stats_tx(tx, local_date, Some(device_id))?;
    Ok(())
}

/// 全量重建汇总（备份恢复/时区偏移变化时没有单设备参数时使用）。
pub(crate) fn rebuild_all_summaries_tx(
    tx: &Transaction<'_>,
    local_date: &dyn LocalDateProvider,
) -> Result<(), DataError> {
    tx.execute("DELETE FROM reading_book_totals", [])
        .map_err(db_err)?;
    tx.execute(
        "INSERT INTO reading_book_totals (
            device_id, book_key, book_id, book_name, book_author,
            total_read_ms, last_read_at, updated_at
         )
         SELECT s.device_id, s.book_key,
            (SELECT x.book_id FROM reading_sessions x
             WHERE x.device_id = s.device_id AND x.book_key = s.book_key AND x.book_id IS NOT NULL
             ORDER BY x.end_at DESC, x.created_at DESC LIMIT 1),
            (SELECT x.book_name FROM reading_sessions x
             WHERE x.device_id = s.device_id AND x.book_key = s.book_key
             ORDER BY x.end_at DESC, x.created_at DESC LIMIT 1),
            (SELECT x.book_author FROM reading_sessions x
             WHERE x.device_id = s.device_id AND x.book_key = s.book_key
             ORDER BY x.end_at DESC, x.created_at DESC LIMIT 1),
            COALESCE(SUM(MAX(s.end_at - s.start_at, 0)), 0),
            MAX(s.end_at),
            MAX(s.created_at)
         FROM reading_sessions s
         GROUP BY s.device_id, s.book_key",
        [],
    )
    .map_err(db_err)?;
    rebuild_daily_stats_tx(tx, local_date, None)?;
    Ok(())
}

fn map_session(row: &rusqlite::Row<'_>) -> rusqlite::Result<ReadingSession> {
    Ok(ReadingSession {
        id: row.get(0)?,
        device_id: row.get(1)?,
        book_id: row.get(2)?,
        book_key: row.get(3)?,
        book_name: row.get(4)?,
        book_author: row.get(5)?,
        chapter_index: row.get(6)?,
        start_at: row.get(7)?,
        end_at: row.get(8)?,
        word_count: row.get(9)?,
        created_at: row.get(10)?,
    })
}

impl SqliteReaderStore {
    /// 用当前本地日期端口全量重建所有设备汇总（事务内原子完成）。
    pub fn rebuild_all_summaries(&self) -> Result<(), DataError> {
        let local_date = self.local_date_provider();
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        rebuild_all_summaries_tx(&tx, local_date.as_ref())?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }
}

impl ReadingSessionStore for SqliteReaderStore {
    fn insert_session(&self, session: &ReadingSession) -> Result<(), DataError> {
        let local_date = self.local_date_provider();
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        tx.execute(
            "INSERT INTO reading_sessions (
                id, device_id, book_id, book_key, book_name, book_author,
                chapter_index, start_at, end_at, word_count, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                session.id,
                session.device_id,
                session.book_id,
                session.book_key,
                session.book_name,
                session.book_author,
                session.chapter_index,
                session.start_at,
                session.end_at,
                session.word_count,
                session.created_at,
            ],
        )
        .map_err(db_err)?;
        rebuild_device_summaries_tx(&tx, &session.device_id, local_date.as_ref())?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    fn rebuild_summaries(&self, device_id: &str) -> Result<(), DataError> {
        let local_date = self.local_date_provider();
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        rebuild_device_summaries_tx(&tx, device_id, local_date.as_ref())?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    fn load_stats_overview(&self, device_id: &str) -> Result<ReadingStatsOverview, DataError> {
        let conn = self.lock_read()?;
        let (total_books, total_read_ms): (i64, i64) = conn
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(total_read_ms), 0)
                 FROM reading_book_totals WHERE device_id = ?1",
                params![device_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(db_err)?;
        let total_read_words: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(read_words), 0)
                 FROM reading_daily_stats WHERE device_id = ?1",
                params![device_id],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        Ok(ReadingStatsOverview {
            total_books,
            total_read_ms,
            total_read_words,
        })
    }

    fn list_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, DataError> {
        let conn = self.lock_read()?;
        let mut stmt = conn
            .prepare(
                "SELECT book_id, book_key, book_name, book_author, total_read_ms, last_read_at
                 FROM reading_book_totals
                 WHERE device_id = ?1
                 ORDER BY last_read_at DESC, book_key ASC
                 LIMIT ?2",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![device_id, limit.max(1)], |row| {
                Ok(ReadingBookTotal {
                    book_id: row.get(0)?,
                    book_key: row.get(1)?,
                    book_name: row.get(2)?,
                    book_author: row.get(3)?,
                    total_read_ms: row.get(4)?,
                    last_read_at: row.get(5)?,
                })
            })
            .map_err(db_err)?;
        let mut totals = Vec::new();
        for row in rows {
            totals.push(row.map_err(db_err)?);
        }
        Ok(totals)
    }

    fn list_existing_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, DataError> {
        let conn = self.lock_read()?;
        let mut stmt = conn
            .prepare(
                "SELECT t.book_id, t.book_key, t.book_name, t.book_author,
                        t.total_read_ms, t.last_read_at
                 FROM reading_book_totals t
                 INNER JOIN books b ON b.id = t.book_id
                 WHERE t.device_id = ?1 AND t.book_id IS NOT NULL
                 ORDER BY t.last_read_at DESC, t.book_key ASC
                 LIMIT ?2",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![device_id, limit.max(1)], |row| {
                Ok(ReadingBookTotal {
                    book_id: row.get(0)?,
                    book_key: row.get(1)?,
                    book_name: row.get(2)?,
                    book_author: row.get(3)?,
                    total_read_ms: row.get(4)?,
                    last_read_at: row.get(5)?,
                })
            })
            .map_err(db_err)?;
        let mut totals = Vec::new();
        for row in rows {
            totals.push(row.map_err(db_err)?);
        }
        Ok(totals)
    }

    fn list_recent_sessions(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingSession>, DataError> {
        let conn = self.lock_read()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, device_id, book_id, book_key, book_name, book_author,
                        chapter_index, start_at, end_at, word_count, created_at
                 FROM reading_sessions
                 WHERE device_id = ?1
                 ORDER BY start_at DESC, id DESC
                 LIMIT ?2",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![device_id, limit.max(1)], map_session)
            .map_err(db_err)?;
        let mut sessions = Vec::new();
        for row in rows {
            sessions.push(row.map_err(db_err)?);
        }
        Ok(sessions)
    }

    fn load_daily_totals(
        &self,
        device_id: &str,
        stat_date: &str,
    ) -> Result<DailyReadingTotals, DataError> {
        let conn = self.lock_read()?;
        let (read_ms, read_words, book_count): (i64, i64, i64) = conn
            .query_row(
                "SELECT COALESCE(SUM(read_ms), 0), COALESCE(SUM(read_words), 0),
                        COUNT(DISTINCT book_key)
                 FROM reading_daily_stats
                 WHERE device_id = ?1 AND stat_date = ?2",
                params![device_id, stat_date],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(db_err)?;
        Ok(DailyReadingTotals {
            stat_date: stat_date.to_string(),
            read_ms,
            read_words,
            book_count,
        })
    }
}
