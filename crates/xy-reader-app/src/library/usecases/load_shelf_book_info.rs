use std::sync::Arc;

use crate::library::{BookRepository, ChapterRepository, ReadingProgressRepository, ShelfBookInfo};
use crate::ReadingError;

pub struct LoadShelfBookInfo {
    books: Arc<dyn BookRepository>,
    chapters: Arc<dyn ChapterRepository>,
    progress: Arc<dyn ReadingProgressRepository>,
}

impl LoadShelfBookInfo {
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

    pub fn execute(&self, book_id: &str) -> Result<ShelfBookInfo, ReadingError> {
        if book_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书籍 ID 不能为空".into()));
        }
        let book = self
            .books
            .get_book(book_id)?
            .ok_or_else(|| ReadingError::BookNotFound(book_id.to_string()))?;
        let chapters = self.chapters.list_chapters(book_id)?;
        let chapter_count = chapters.iter().filter(|chapter| !chapter.is_volume).count() as i64;
        let latest_chapter_title = chapters
            .iter()
            .rev()
            .find(|chapter| !chapter.is_volume)
            .map(|chapter| chapter.title.clone());
        let progress = self.progress.get_progress(book_id)?;
        let current_chapter_index = progress.as_ref().map(|item| item.anchor.chapter_index);
        let (progress_chapter_title, progress_percent) = match progress {
            Some(progress) => {
                let percent = if chapter_count > 0 {
                    let position = progress.anchor.chapter_index.max(0) + 1;
                    Some(((position * 100) / chapter_count).clamp(0, 100) as u8)
                } else {
                    None
                };
                (Some(progress.chapter_title), percent)
            }
            None => (None, None),
        };
        Ok(ShelfBookInfo {
            book_id: book.id,
            name: book.name,
            author: book.author,
            source_name: book.source_name,
            chapter_count,
            progress_chapter_title,
            progress_percent,
            current_chapter_index,
            latest_chapter_title,
            added_at: book.created_at,
        })
    }
}
