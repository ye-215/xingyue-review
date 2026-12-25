use serde::{Deserialize, Serialize};

use crate::shared::{new_entity_id, BookId};

/// 书架置顶分界：普通拖拽排序值域 `1..=BOOK_PIN_BASE-1`，置顶与旧版毫秒置顶值 `>= BOOK_PIN_BASE`。
pub const BOOK_PIN_BASE: i64 = 1_000_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    pub id: BookId,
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
    pub total_chapter_count: i64,
    pub latest_chapter_title: Option<String>,
    pub manual_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Book {
    pub fn new(
        name: impl Into<String>,
        author: impl Into<String>,
        source_key: impl Into<String>,
        source_name: impl Into<String>,
        book_url: impl Into<String>,
        toc_url: impl Into<String>,
        now_ms: i64,
    ) -> Self {
        Self {
            id: new_entity_id(),
            source_id: None,
            source_key: source_key.into(),
            source_name: source_name.into(),
            book_url: book_url.into(),
            toc_url: toc_url.into(),
            name: name.into(),
            author: author.into(),
            book_type: "text".to_string(),
            cover_url: None,
            intro: None,
            total_chapter_count: 0,
            latest_chapter_title: None,
            manual_order: 0,
            created_at: now_ms,
            updated_at: now_ms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSummary {
    pub id: BookId,
    pub name: String,
    pub author: String,
    pub source_name: String,
    pub book_type: String,
    /// 书籍封面 URL（来自书源详情）；未提供时为 `None`，UI 不得伪造封面。
    pub cover_url: Option<String>,
    pub total_chapter_count: i64,
    pub latest_chapter_title: Option<String>,
    pub manual_order: i64,
    pub updated_at: i64,
}

impl From<&Book> for BookSummary {
    fn from(book: &Book) -> Self {
        Self {
            id: book.id.clone(),
            name: book.name.clone(),
            author: book.author.clone(),
            source_name: book.source_name.clone(),
            book_type: book.book_type.clone(),
            cover_url: book.cover_url.clone(),
            total_chapter_count: book.total_chapter_count,
            latest_chapter_title: book.latest_chapter_title.clone(),
            manual_order: book.manual_order,
            updated_at: book.updated_at,
        }
    }
}
