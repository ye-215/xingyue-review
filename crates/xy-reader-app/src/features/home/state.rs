use crate::reader::{ReadingSession, ReadingStatsOverview, RecentReadingItem};
use crate::{BookSearchResult, GoalProgress};

/// 推荐源筛选项：以 `source_key` 为稳定标识，显示名仅用于展示（同名源不合并）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeSourceOption {
    pub source_key: String,
    pub source_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HomeState {
    pub loaded: bool,
    pub overview: ReadingStatsOverview,
    pub today_read_ms: i64,
    pub today_read_words: i64,
    pub goal_minutes: Option<u32>,
    pub goal_words: Option<u32>,
    pub goal_progress: Option<GoalProgress>,
    pub goal_editing: bool,
    pub goal_input_minutes: String,
    pub goal_input_words: String,
    pub recent: Vec<RecentReadingItem>,
    pub records: Vec<ReadingSession>,
    pub record_book_ids: Vec<Option<String>>,
    pub recommendations: Vec<BookSearchResult>,
    pub sources: Vec<HomeSourceOption>,
    pub active_source_key: Option<String>,
    /// 上次成功推荐源筛选结果（刷新失败时用于保留旧推荐/源/选中 key）。
    pub last_success_recommendations: Vec<BookSearchResult>,
    pub last_success_sources: Vec<HomeSourceOption>,
    pub error: Option<String>,
    pub stale: bool,
}
