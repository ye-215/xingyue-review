use crate::reader::{DailyReadingTotals, ReadingBookTotal, ReadingSession, ReadingStatsOverview};
use crate::ReadingError;

pub trait ReadingSessionRepository: Send + Sync {
    fn insert_session(&self, session: &ReadingSession) -> Result<(), ReadingError>;

    fn rebuild_summaries(&self, device_id: &str) -> Result<(), ReadingError>;

    fn load_overview(&self, device_id: &str) -> Result<ReadingStatsOverview, ReadingError>;

    fn list_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, ReadingError>;

    /// 某个本地日历日的累计（无记录时全 0，`book_count` 取不同 `book_key` 数）。
    fn load_daily_totals(
        &self,
        device_id: &str,
        stat_date: &str,
    ) -> Result<DailyReadingTotals, ReadingError>;

    /// 仅返回书架仍存在的书的作品汇总（先过滤已删/不存在的书，再按 `last_read_at` 截断）。
    fn list_existing_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, ReadingError>;

    fn list_recent_sessions(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingSession>, ReadingError>;
}
