use std::sync::Arc;

use xy_reader_model::CacheRepository;

use crate::library::BookRepository;
use crate::ReadingError;

/// 从书架删除书籍：先清理章节缓存，再删 books 行并由外键级联清理目录、进度、书签与分组成员。
pub struct DeleteShelfBook {
    books: Arc<dyn BookRepository>,
    cache: Arc<dyn CacheRepository>,
}

impl DeleteShelfBook {
    pub fn new(books: Arc<dyn BookRepository>, cache: Arc<dyn CacheRepository>) -> Self {
        Self { books, cache }
    }

    pub fn execute(&self, book_id: &str) -> Result<bool, ReadingError> {
        if book_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书籍 ID 不能为空".into()));
        }
        self.cache.clear_book(book_id)?;
        self.books.delete_book(book_id)
    }
}
