use std::sync::Arc;

use crate::library::BookmarkRepository;
use crate::ReadingError;

pub struct RemoveBookmark {
    bookmarks: Arc<dyn BookmarkRepository>,
}

impl RemoveBookmark {
    pub fn new(bookmarks: Arc<dyn BookmarkRepository>) -> Self {
        Self { bookmarks }
    }

    pub fn execute(&self, bookmark_id: &str) -> Result<bool, ReadingError> {
        self.bookmarks.delete_bookmark(bookmark_id)
    }
}
