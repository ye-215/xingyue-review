use crate::library::{Book, Chapter, ChapterContent};
use crate::ReadingError;

pub trait ChapterContentPort: Send + Sync {
    fn load_content(&self, book: &Book, chapter: &Chapter) -> Result<ChapterContent, ReadingError>;
}
