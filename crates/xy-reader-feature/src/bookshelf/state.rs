use std::collections::BTreeSet;

use xy_reader_core::{BookGroupSummary, BookSummary, ShelfBookInfo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookshelfState {
    Idle,
    Loading,
    Ready(Vec<BookSummary>),
    Empty,
    Error(String),
}

/// 当前书架筛选：全部 / 默认（无自定义分组）/ 自定义分组。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ShelfGroupFilter {
    #[default]
    All,
    Default,
    Custom(String),
}

impl ShelfGroupFilter {
    pub fn group_id(&self) -> Option<&str> {
        match self {
            Self::Custom(id) => Some(id.as_str()),
            _ => None,
        }
    }

    pub fn is_all(&self) -> bool {
        matches!(self, Self::All)
    }
}

/// 书架编辑态与分组汇总的只读快照；Binder 据此投影 UI，不自行拼装计数。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BookshelfUiSnapshot {
    pub summaries: Vec<BookGroupSummary>,
    pub filter: ShelfGroupFilter,
    pub selection_mode: bool,
    pub selected_book_ids: BTreeSet<String>,
    pub shelf_info: Option<ShelfBookInfo>,
    pub message: Option<String>,
    pub error: Option<String>,
}
