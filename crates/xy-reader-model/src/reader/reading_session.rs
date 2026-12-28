use crate::settings::{GoalProgress, ReadingGoal};
use crate::shared::BookId;

/// 首页最近阅读上限（XY-SPEC-004 P4：≤3，且先过滤已删除/不存在的书再截断）。
pub const HOME_RECENT_LIMIT: i64 = 3;

/// 一次阅读会话明细（权威数据）；汇总表由会话重建。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingSession {
    pub id: String,
    pub device_id: String,
    pub book_id: Option<BookId>,
    pub book_key: String,
    pub book_name: String,
    pub book_author: String,
    pub chapter_index: Option<i64>,
    pub start_at: i64,
    pub end_at: i64,
    pub word_count: i64,
    pub created_at: i64,
}

/// 作品级阅读汇总（由 reading_sessions 重建）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingBookTotal {
    pub book_id: Option<BookId>,
    pub book_key: String,
    pub book_name: String,
    pub book_author: String,
    pub total_read_ms: i64,
    pub last_read_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReadingStatsOverview {
    pub total_books: i64,
    pub total_read_ms: i64,
    pub total_read_words: i64,
}

/// 首页最近阅读条目：会话统计 + 书籍读模型 + 当前进度的只读组合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentReadingItem {
    pub book_id: BookId,
    pub book_name: String,
    pub book_author: String,
    pub chapter_title: Option<String>,
    pub last_read_at: i64,
    pub total_read_ms: i64,
}

/// 某个本地日历日的阅读累计（`reading_daily_stats` 当日聚合）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DailyReadingTotals {
    pub stat_date: String,
    pub read_ms: i64,
    pub read_words: i64,
    pub book_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReadingHomeView {
    pub overview: ReadingStatsOverview,
    pub today: DailyReadingTotals,
    pub goal: Option<ReadingGoal>,
    pub goal_error: Option<crate::ReadingError>,
    pub goal_progress: Option<GoalProgress>,
    pub recent: Vec<RecentReadingItem>,
    pub records: Vec<ReadingSession>,
    /// 每条阅读记录对应书籍仍存在时的 book_id；已删除书籍为 None（GAP-018）。
    pub record_book_ids: Vec<Option<String>>,
}
