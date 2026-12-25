use serde::{Deserialize, Serialize};

/// 发现源内的分类入口；`category_key` 在同一源内稳定且非空。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExploreCategory {
    pub source_id: String,
    pub category_key: String,
    pub title: String,
    pub order: i32,
}
