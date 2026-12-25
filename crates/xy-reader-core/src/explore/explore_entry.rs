use serde::{Deserialize, Serialize};

use crate::source::BookSourceType;

/// 发现页展示的可用书源入口；只包含已启用且开启探索的源。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExploreEntry {
    pub source_id: String,
    pub name: String,
    pub source_type: BookSourceType,
    pub source_url: String,
    pub explore_url: String,
    pub comment: String,
    pub group_names: Vec<String>,
    pub is_pinned: bool,
    pub is_enabled: bool,
    pub is_explore_enabled: bool,
}
