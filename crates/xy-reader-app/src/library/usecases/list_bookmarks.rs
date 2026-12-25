use std::sync::Arc;

use crate::library::{Bookmark, BookmarkRepository};
use crate::ReadingError;

pub struct ListBookmarks {
    bookmarks: Arc<dyn BookmarkRepository>,
}

impl ListBookmarks {
    pub fn new(bookmarks: Arc<dyn BookmarkRepository>) -> Self {
        Self { bookmarks }
    }

    pub fn execute(&self, book_id: Option<&str>) -> Result<Vec<Bookmark>, ReadingError> {
        self.bookmarks.list_bookmarks(book_id)
    }
}
