use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterDraft {
    pub url: String,
    pub title: String,
    pub is_volume: bool,
}

impl ChapterDraft {
    pub fn new(url: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            title: title.into(),
            is_volume: false,
        }
    }
}

/// 发现端口返回的书籍详情与初始目录草稿。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookDetail {
    pub detail_key: String,
    pub source_id: Option<String>,
    pub source_key: String,
    pub source_name: String,
    pub book_url: String,
    pub toc_url: String,
    pub name: String,
    pub author: String,
    pub book_type: String,
    pub cover_url: Option<String>,
    pub intro: Option<String>,
    pub chapters: Vec<ChapterDraft>,
}
