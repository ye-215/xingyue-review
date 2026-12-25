use std::collections::BTreeSet;
use std::sync::Arc;

use crate::library::{BookRepository, BOOK_PIN_BASE};
use crate::ReadingError;

/// 拖拽排序：仅允许对「全部」中全部非置顶书给出完整、无重复的排列。
pub struct ReorderShelfBooks {
    books: Arc<dyn BookRepository>,
}

impl ReorderShelfBooks {
    pub fn new(books: Arc<dyn BookRepository>) -> Self {
        Self { books }
    }

    pub fn execute(&self, ordered_book_ids: &[String]) -> Result<bool, ReadingError> {
        if ordered_book_ids.is_empty() {
            return Err(ReadingError::InvalidInput("排序列表不能为空".into()));
        }
        let unique: BTreeSet<&str> = ordered_book_ids.iter().map(String::as_str).collect();
        if unique.len() != ordered_book_ids.len() {
            return Err(ReadingError::InvalidInput(
                "排序列表不能包含重复书籍".into(),
            ));
        }
        let shelf = self.books.list_bookshelf()?;
        let unpinned: BTreeSet<&str> = shelf
            .iter()
            .filter(|book| book.manual_order < BOOK_PIN_BASE)
            .map(|book| book.id.as_str())
            .collect();
        let provided: BTreeSet<&str> = ordered_book_ids.iter().map(String::as_str).collect();
        if unpinned != provided {
            return Err(ReadingError::InvalidInput(
                "排序列表必须恰好包含全部非置顶书籍，且不能包含置顶书".into(),
            ));
        }
        self.books.set_books_manual_order(ordered_book_ids)
    }
}
