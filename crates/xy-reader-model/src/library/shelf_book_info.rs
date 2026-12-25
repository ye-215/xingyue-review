use serde::{Deserialize, Serialize};

/// 书籍信息只读视图：聚合书籍元数据、目录数与阅读进度，不写库、不伪造进度。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfBookInfo {
    pub book_id: String,
    pub name: String,
    pub author: String,
    pub source_name: String,
    pub chapter_count: i64,
    pub progress_chapter_title: Option<String>,
    pub progress_percent: Option<u8>,
    pub added_at: i64,
}
