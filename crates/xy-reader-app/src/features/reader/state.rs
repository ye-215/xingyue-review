use crate::SaveProgressOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReaderStatus {
    Idle,
    Loading,
    Ready,
    Empty,
    Error,
}

/// UI 层只消费这个快照，不接触内容/排版内部结构。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderState {
    pub status: ReaderStatus,
    pub book_title: Option<String>,
    pub chapter_title: Option<String>,
    pub chapter_index: Option<usize>,
    pub page: usize,
    pub page_count: usize,
    pub page_text: String,
    pub offset: i64,
    pub can_previous_page: bool,
    pub can_next_page: bool,
    pub can_previous_chapter: bool,
    pub can_next_chapter: bool,
    pub last_save: Option<SaveProgressOutcome>,
    pub error: Option<String>,
    pub filter_warning: Option<String>,
}
