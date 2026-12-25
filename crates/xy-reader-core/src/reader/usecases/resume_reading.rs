use std::sync::Arc;

use crate::library::{
    Book, BookRepository, Chapter, ChapterRepository, ReadingAnchor, ReadingProgressRepository,
};
use crate::reader::rules::resolve_reading_anchor;
use crate::ReadingError;

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum ReadingStart {
    Ready {
        book: Book,
        chapters: Vec<Chapter>,
        chapter: Chapter,
        anchor: ReadingAnchor,
    },
    EmptyBook {
        book: Book,
    },
}

pub struct ResumeReading {
    books: Arc<dyn BookRepository>,
    chapters: Arc<dyn ChapterRepository>,
    progress: Arc<dyn ReadingProgressRepository>,
}

impl ResumeReading {
    pub fn new(
        books: Arc<dyn BookRepository>,
        chapters: Arc<dyn ChapterRepository>,
        progress: Arc<dyn ReadingProgressRepository>,
    ) -> Self {
        Self {
            books,
            chapters,
            progress,
        }
    }

    pub fn execute(&self, book_id: &str) -> Result<ReadingStart, ReadingError> {
        let book = self
            .books
            .get_book(book_id)?
            .ok_or_else(|| ReadingError::BookNotFound(book_id.to_string()))?;
        let chapters = self.chapters.list_chapters(book_id)?;
        if chapters.is_empty() {
            return Ok(ReadingStart::EmptyBook { book });
        }

        let progress = self.progress.get_progress(book_id)?;
        let (index, anchor) = resolve_reading_anchor(progress.as_ref(), &chapters)
            .ok_or_else(|| ReadingError::EmptyBook(book_id.to_string()))?;
        let chapter = chapters[index].clone();

        Ok(ReadingStart::Ready {
            book,
            chapters,
            chapter,
            anchor,
        })
    }
}
