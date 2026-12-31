use serde::{Deserialize, Serialize};

/// 搜索结果是派生数据：不写入权威书架表。detail_key 只用于向发现端口取详情。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSearchResult {
    pub detail_key: String,
    #[serde(default)]
    pub source_key: String,
    pub name: String,
    pub author: String,
    pub source_name: String,
    pub book_type: String,
    pub cover_url: Option<String>,
    pub intro: Option<String>,
    /// 书源列表规则 `lastChapter` 的可选投影；缺失时由 UI 兜底，不伪造。
    #[serde(default)]
    pub latest_chapter_title: Option<String>,
}
