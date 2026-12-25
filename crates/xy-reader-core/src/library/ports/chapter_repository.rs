use crate::library::Chapter;
use crate::ReadingError;

pub trait ChapterRepository: Send + Sync {
    fn list_chapters(&self, book_id: &str) -> Result<Vec<Chapter>, ReadingError>;
    fn get_chapter(&self, chapter_id: &str) -> Result<Option<Chapter>, ReadingError>;
    fn replace_chapters(&self, book_id: &str, chapters: &[Chapter]) -> Result<(), ReadingError>;
}
