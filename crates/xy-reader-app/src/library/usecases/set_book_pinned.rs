use std::sync::Arc;

use crate::library::BookRepository;
use crate::ReadingError;

/// 书架置顶/取消置顶：置顶由 Data/Platform 单事务写 `max(PIN_BASE, max+1)`，
/// 取消写 0 且不改 `updated_at`（修复 12-2 / 12-3）。
pub struct SetBookPinned {
    books: Arc<dyn BookRepository>,
}

impl SetBookPinned {
    pub fn new(books: Arc<dyn BookRepository>) -> Self {
        Self { books }
    }

    pub fn execute(&self, book_id: &str, pinned: bool, _now_ms: i64) -> Result<(), ReadingError> {
        if book_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书籍 ID 不能为空".into()));
        }
        if !self.books.set_book_pinned(book_id, pinned)? {
            return Err(ReadingError::BookNotFound(book_id.to_string()));
        }
        Ok(())
    }
}
