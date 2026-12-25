use xy_reader_model::Chapter;

use crate::DataError;

pub trait ChapterStore: Send + Sync {
    fn list_chapters(&self, book_id: &str) -> Result<Vec<Chapter>, DataError>;
    fn get_chapter(&self, chapter_id: &str) -> Result<Option<Chapter>, DataError>;
    fn replace_chapters(&self, book_id: &str, chapters: &[Chapter]) -> Result<(), DataError>;
}
