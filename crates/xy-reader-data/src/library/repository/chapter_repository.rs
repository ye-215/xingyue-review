use std::sync::Arc;

use xy_reader_model::{Chapter, ChapterRepository, ReadingError};

use crate::library::source::ChapterStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

pub struct DefaultChapterRepository {
    store: Arc<dyn ChapterStore>,
}

impl DefaultChapterRepository {
    pub fn new(store: Arc<dyn ChapterStore>) -> Self {
        Self { store }
    }
}

impl ChapterRepository for DefaultChapterRepository {
    fn list_chapters(&self, book_id: &str) -> Result<Vec<Chapter>, ReadingError> {
        self.store.list_chapters(book_id).map_err(map_err)
    }

    fn get_chapter(&self, chapter_id: &str) -> Result<Option<Chapter>, ReadingError> {
        self.store.get_chapter(chapter_id).map_err(map_err)
    }

    fn replace_chapters(&self, book_id: &str, chapters: &[Chapter]) -> Result<(), ReadingError> {
        self.store
            .replace_chapters(book_id, chapters)
            .map_err(map_err)
    }
}
