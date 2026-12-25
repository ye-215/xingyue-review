use std::sync::Arc;

use xy_reader_model::library::{Bookmark, BookmarkRepository};
use xy_reader_model::ReadingError;

use crate::library::source::BookmarkStore;
use crate::DataError;

pub struct DefaultBookmarkRepository {
    store: Arc<dyn BookmarkStore>,
}

impl DefaultBookmarkRepository {
    pub fn new(store: Arc<dyn BookmarkStore>) -> Self {
        Self { store }
    }
}

impl BookmarkRepository for DefaultBookmarkRepository {
    fn find_by_anchor(
        &self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> Result<Option<Bookmark>, ReadingError> {
        self.store
            .find_bookmark_by_anchor(book_id, chapter_index, chapter_offset)
            .map_err(DataError::into_reading_error)
    }

    fn insert_bookmark(&self, bookmark: &Bookmark) -> Result<(), ReadingError> {
        self.store
            .insert_bookmark(bookmark)
            .map_err(DataError::into_reading_error)
    }

    fn delete_bookmark(&self, bookmark_id: &str) -> Result<bool, ReadingError> {
        self.store
            .delete_bookmark(bookmark_id)
            .map_err(DataError::into_reading_error)
    }

    fn list_bookmarks(&self, book_id: Option<&str>) -> Result<Vec<Bookmark>, ReadingError> {
        self.store
            .list_bookmarks(book_id)
            .map_err(DataError::into_reading_error)
    }
}
