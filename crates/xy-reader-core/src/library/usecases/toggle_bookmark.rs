use std::sync::Arc;

use crate::library::{AddBookmarkCommand, BookmarkRepository, BookmarkToggleOutcome};
use crate::ReadingError;

pub struct ToggleBookmark {
    bookmarks: Arc<dyn BookmarkRepository>,
}

impl ToggleBookmark {
    pub fn new(bookmarks: Arc<dyn BookmarkRepository>) -> Self {
        Self { bookmarks }
    }

    pub fn execute(
        &self,
        command: AddBookmarkCommand,
    ) -> Result<BookmarkToggleOutcome, ReadingError> {
        let chapter_index = command.chapter_index.max(0);
        let chapter_offset = command.chapter_offset.max(0);
        if let Some(existing) =
            self.bookmarks
                .find_by_anchor(&command.book_id, chapter_index, chapter_offset)?
        {
            self.bookmarks.delete_bookmark(&existing.id)?;
            return Ok(BookmarkToggleOutcome::Removed(existing));
        }
        let bookmark = command.into_bookmark();
        self.bookmarks.insert_bookmark(&bookmark)?;
        Ok(BookmarkToggleOutcome::Added(bookmark))
    }
}
