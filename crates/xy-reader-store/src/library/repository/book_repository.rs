use std::sync::Arc;

use xy_reader_model::{
    Book, BookRepository, BookSummary, Bookmark, Chapter, LocalBookFile, ReadingError,
    ReadingProgress,
};

use crate::library::source::BookStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

pub struct DefaultBookRepository {
    store: Arc<dyn BookStore>,
}

impl DefaultBookRepository {
    pub fn new(store: Arc<dyn BookStore>) -> Self {
        Self { store }
    }
}

impl BookRepository for DefaultBookRepository {
    fn list_bookshelf(&self) -> Result<Vec<BookSummary>, ReadingError> {
        let books = self.store.list_books().map_err(map_err)?;
        Ok(books.iter().map(BookSummary::from).collect())
    }

    fn get_book(&self, book_id: &str) -> Result<Option<Book>, ReadingError> {
        self.store.get_book(book_id).map_err(map_err)
    }

    fn find_by_source_url(
        &self,
        source_key: &str,
        book_url: &str,
    ) -> Result<Option<Book>, ReadingError> {
        self.store
            .find_book_by_source_url(source_key, book_url)
            .map_err(map_err)
    }

    fn upsert_book(&self, book: &Book) -> Result<(), ReadingError> {
        self.store.upsert_book(book).map_err(map_err)
    }

    fn replace_book_with_chapters(
        &self,
        book: &Book,
        chapters: &[Chapter],
        progress: Option<&ReadingProgress>,
        bookmarks: &[Bookmark],
        local_file: Option<&LocalBookFile>,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.store
            .replace_book_with_chapters(book, chapters, progress, bookmarks, local_file, now_ms)
            .map_err(map_err)
    }

    fn set_book_manual_order(
        &self,
        book_id: &str,
        manual_order: i64,
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        self.store
            .set_book_manual_order(book_id, manual_order, now_ms)
            .map_err(map_err)
    }

    fn delete_book(&self, book_id: &str) -> Result<bool, ReadingError> {
        self.store.delete_book(book_id).map_err(map_err)
    }

    fn set_book_pinned(&self, book_id: &str, pinned: bool) -> Result<bool, ReadingError> {
        self.store.set_book_pinned(book_id, pinned).map_err(map_err)
    }

    fn set_books_manual_order(&self, ordered_book_ids: &[String]) -> Result<bool, ReadingError> {
        self.store
            .set_books_manual_order(ordered_book_ids)
            .map_err(map_err)
    }

    fn delete_books(&self, book_ids: &[String]) -> Result<usize, ReadingError> {
        self.store.delete_books(book_ids).map_err(map_err)
    }
}
