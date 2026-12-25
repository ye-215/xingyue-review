use std::sync::Arc;

use crate::library::BookRepository;
use crate::ReadingError;

/// 从书架删除书籍：删除 books 行，由外键级联清理目录、进度、书签与分组成员。
pub struct DeleteShelfBook {
    books: Arc<dyn BookRepository>,
}

impl DeleteShelfBook {
    pub fn new(books: Arc<dyn BookRepository>) -> Self {
        Self { books }
    }

    pub fn execute(&self, book_id: &str) -> Result<bool, ReadingError> {
        if book_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书籍 ID 不能为空".into()));
        }
        self.books.delete_book(book_id)
    }
}
