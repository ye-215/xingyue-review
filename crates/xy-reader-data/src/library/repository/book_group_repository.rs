use std::sync::Arc;

use xy_reader_model::{
    BookGroup, BookGroupRepository, BookGroupSummary, BookSummary, ReadingError,
};

use crate::library::source::BookGroupStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

pub struct DefaultBookGroupRepository {
    store: Arc<dyn BookGroupStore>,
}

impl DefaultBookGroupRepository {
    pub fn new(store: Arc<dyn BookGroupStore>) -> Self {
        Self { store }
    }
}

impl BookGroupRepository for DefaultBookGroupRepository {
    fn list_groups(&self) -> Result<Vec<BookGroup>, ReadingError> {
        self.store.list_book_groups().map_err(map_err)
    }

    fn list_group_summaries(&self) -> Result<Vec<BookGroupSummary>, ReadingError> {
        self.store.list_group_summaries().map_err(map_err)
    }

    fn ensure_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, ReadingError> {
        self.store.ensure_book_group(name, now_ms).map_err(map_err)
    }

    fn create_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, ReadingError> {
        self.store.create_book_group(name, now_ms).map_err(map_err)
    }

    fn rename_group(&self, group_id: &str, name: &str, now_ms: i64) -> Result<bool, ReadingError> {
        self.store
            .rename_book_group(group_id, name, now_ms)
            .map_err(map_err)
    }

    fn reorder_groups(
        &self,
        ordered_group_ids: &[String],
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        self.store
            .reorder_book_groups(ordered_group_ids, now_ms)
            .map_err(map_err)
    }

    fn delete_group(&self, group_id: &str) -> Result<bool, ReadingError> {
        self.store.delete_book_group(group_id).map_err(map_err)
    }

    fn move_books_to_group(
        &self,
        book_ids: &[String],
        target_group_id: Option<&str>,
        now_ms: i64,
    ) -> Result<usize, ReadingError> {
        self.store
            .move_books_to_group(book_ids, target_group_id, now_ms)
            .map_err(map_err)
    }

    fn assign_book(&self, book_id: &str, group_id: &str, now_ms: i64) -> Result<(), ReadingError> {
        self.store
            .assign_book_to_group(book_id, group_id, now_ms)
            .map_err(map_err)
    }

    fn list_books_in_group(&self, group_id: &str) -> Result<Vec<BookSummary>, ReadingError> {
        let books = self.store.list_books_in_group(group_id).map_err(map_err)?;
        Ok(books.iter().map(BookSummary::from).collect())
    }

    fn list_default_group_books(&self) -> Result<Vec<BookSummary>, ReadingError> {
        let books = self.store.list_default_group_books().map_err(map_err)?;
        Ok(books.iter().map(BookSummary::from).collect())
    }
}
