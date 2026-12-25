use std::collections::{BTreeMap, BTreeSet};

use xy_reader_core::{ExploreBook, ExploreCategory, ExploreEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExploreStatus {
    #[default]
    Idle,
    Loading,
    Ready,
    Empty,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExploreBooksState {
    pub items: Vec<ExploreBook>,
    pub loaded_page: u32,
    pub has_more: bool,
}

/// 发现页状态快照：失败只更新 error/stale，不覆盖已有数据。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExploreState {
    pub entries: Vec<ExploreEntry>,
    pub entries_status: ExploreStatus,
    pub categories_by_source: BTreeMap<String, Vec<ExploreCategory>>,
    pub categories_status_by_source: BTreeMap<String, ExploreStatus>,
    pub expanded_source_ids: BTreeSet<String>,
    pub group_filter: Option<String>,
    pub books_by_category: BTreeMap<String, ExploreBooksState>,
    pub books_status: ExploreStatus,
    pub selected_source_id: Option<String>,
    pub selected_category_key: Option<String>,
    pub message: Option<String>,
    pub error: Option<String>,
    pub stale: bool,
}
