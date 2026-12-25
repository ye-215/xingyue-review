use xy_reader_model::reader::{
    DailyReadingTotals, ReadingBookTotal, ReadingSession, ReadingStatsOverview,
};

use crate::DataError;

/// 阅读会话与汇总的窄数据源端口；Platform 负责事务与汇总重建。
pub trait ReadingSessionStore: Send + Sync {
    /// 写入会话明细并同步重建该设备汇总（单事务）。
    fn insert_session(&self, session: &ReadingSession) -> Result<(), DataError>;

    fn rebuild_summaries(&self, device_id: &str) -> Result<(), DataError>;

    fn load_stats_overview(&self, device_id: &str) -> Result<ReadingStatsOverview, DataError>;

    fn list_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, DataError>;

    fn list_recent_sessions(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingSession>, DataError>;

    /// 某个本地日历日的累计（无记录全 0）。
    fn load_daily_totals(
        &self,
        device_id: &str,
        stat_date: &str,
    ) -> Result<DailyReadingTotals, DataError>;

    /// 仅返回书架仍存在的书的作品汇总（过滤已删/不存在的书后再截断）。
    fn list_existing_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, DataError>;
}
