use std::sync::Arc;

use crate::library::{Bookmark, BookmarkRepository};
use crate::ReadingError;

pub struct FindBookmarkAt {
    bookmarks: Arc<dyn BookmarkRepository>,
}

impl FindBookmarkAt {
    pub fn new(bookmarks: Arc<dyn BookmarkRepository>) -> Self {
        Self { bookmarks }
    }

    pub fn execute(
        &self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> Result<Option<Bookmark>, ReadingError> {
        self.bookmarks
            .find_by_anchor(book_id, chapter_index.max(0), chapter_offset.max(0))
    }
}
