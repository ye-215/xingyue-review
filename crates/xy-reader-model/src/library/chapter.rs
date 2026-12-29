use serde::{Deserialize, Serialize};

use crate::shared::{new_entity_id, BookId, ChapterId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub id: ChapterId,
    pub book_id: BookId,
    /// 0 起连续目录序号（XY-SPEC-007：chapter_index INTEGER，0 起）。
    pub chapter_index: i64,
    pub url: String,
    pub title: String,
    pub is_volume: bool,
    pub base_url: Option<String>,
}

impl Chapter {
    pub fn new(
        book_id: impl Into<String>,
        chapter_index: i64,
        url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: new_entity_id(),
            book_id: book_id.into(),
            chapter_index,
            url: url.into(),
            title: title.into(),
            is_volume: false,
            base_url: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterContent {
    pub chapter_id: ChapterId,
    pub title: String,
    pub text: String,
    #[serde(default)]
    pub resources: Vec<super::ChapterImageRef>,
    #[serde(default)]
    pub resource_diagnostics: Vec<String>,
    /// 本次读取是否命中章节正文缓存。
    pub cached: bool,
    /// 命中缓存时记录写入该正文的 `source_key`；新抓取为 `None`。换源回退时据此标明旧源来源。
    #[serde(default)]
    pub cache_source_key: Option<String>,
}

impl ChapterContent {
    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }
}
