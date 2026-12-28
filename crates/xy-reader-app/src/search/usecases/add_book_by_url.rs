use std::sync::Arc;

use crate::library::{AddBookResult, AddBookToShelf};
use crate::search::{BookDiscoveryPort, SourceRequestContext};
use crate::shared::BookId;
use crate::ReadingError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddBookByUrlResult {
    pub book_id: BookId,
    pub book_name: String,
    pub created: bool,
    pub chapter_count: usize,
}

/// 添加 URL：解析书籍页 URL → 拉取详情与目录 → 走统一加书架用例。
#[derive(Clone)]
pub struct AddBookByUrl {
    discovery: Arc<dyn BookDiscoveryPort>,
    add_book: AddBookToShelf,
}

impl AddBookByUrl {
    pub fn new(discovery: Arc<dyn BookDiscoveryPort>, add_book: AddBookToShelf) -> Self {
        Self {
            discovery,
            add_book,
        }
    }

    pub fn execute(&self, url: &str, now_ms: i64) -> Result<AddBookByUrlResult, ReadingError> {
        let url = url.trim();
        if url.is_empty() {
            return Err(ReadingError::InvalidInput("书籍 URL 不能为空".into()));
        }
        if url.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
            return Err(ReadingError::InvalidInput(
                "书籍 URL 不能包含空白或控制字符".into(),
            ));
        }
        let Some((scheme, rest)) = url.split_once("://") else {
            return Err(ReadingError::InvalidInput(
                "URL 格式无效，应包含 scheme://".into(),
            ));
        };
        if scheme.is_empty() || rest.is_empty() {
            return Err(ReadingError::InvalidInput(
                "URL 格式无效，应包含 scheme://".into(),
            ));
        }
        let ctx = SourceRequestContext::default();
        let detail = self.discovery.resolve_book_url(url, &ctx)?;
        let result: AddBookResult = self.add_book.execute(&detail, now_ms)?;
        Ok(AddBookByUrlResult {
            book_id: result.book_id,
            book_name: detail.name,
            created: result.created,
            chapter_count: result.chapter_count,
        })
    }
}
