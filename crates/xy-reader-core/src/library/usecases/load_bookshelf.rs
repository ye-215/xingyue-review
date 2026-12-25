use std::sync::Arc;

use crate::library::{BookRepository, BookSummary};
use crate::ReadingError;

pub struct LoadBookshelf {
    books: Arc<dyn BookRepository>,
}

impl LoadBookshelf {
    pub fn new(books: Arc<dyn BookRepository>) -> Self {
        Self { books }
    }

    pub fn execute(&self) -> Result<Vec<BookSummary>, ReadingError> {
        self.books.list_bookshelf()
    }
}
