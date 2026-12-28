use std::collections::BTreeSet;
use std::sync::Arc;

use xy_reader_model::CacheRepository;

use crate::library::BookRepository;
use crate::ReadingError;

pub struct BatchDeleteBooks {
    books: Arc<dyn BookRepository>,
    cache: Arc<dyn CacheRepository>,
}

impl BatchDeleteBooks {
    pub fn new(books: Arc<dyn BookRepository>, cache: Arc<dyn CacheRepository>) -> Self {
        Self { books, cache }
    }

    pub fn execute(&self, book_ids: &[String]) -> Result<usize, ReadingError> {
        if book_ids.is_empty() {
            return Err(ReadingError::InvalidInput("请先选择要删除的书籍".into()));
        }
        let unique: BTreeSet<&str> = book_ids.iter().map(String::as_str).collect();
        if unique.len() != book_ids.len() {
            return Err(ReadingError::InvalidInput("书籍列表不能包含重复项".into()));
        }
        if book_ids.iter().any(|id| id.trim().is_empty()) {
            return Err(ReadingError::InvalidInput("书籍 ID 不能为空".into()));
        }
        for book_id in book_ids {
            self.cache.clear_book(book_id)?;
        }
        self.books.delete_books(book_ids)
    }
}
