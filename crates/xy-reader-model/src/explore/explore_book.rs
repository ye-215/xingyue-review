use serde::{Deserialize, Serialize};

use crate::source::BookSourceType;

/// 分类书单条目；`detail_key` 交给发现端口继续加载详情。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExploreBook {
    pub detail_key: String,
    pub source_key: String,
    pub name: String,
    pub author: String,
    pub source_name: String,
    pub book_type: BookSourceType,
    pub cover_url: Option<String>,
    pub intro: String,
    /// 书源列表规则 `lastChapter` 的可选投影；缺失时由 UI 兜底。
    #[serde(default)]
    pub latest_chapter_title: Option<String>,
}
