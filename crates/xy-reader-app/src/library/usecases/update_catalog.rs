use std::sync::Arc;

use crate::library::usecases::add_book_to_shelf::build_chapters;
use crate::library::{BookRepository, ChapterRepository};
use crate::search::{BookDiscoveryPort, SourceRequestContext};
use crate::shared::BookId;
use crate::ReadingError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCatalogResult {
    pub book_id: BookId,
    pub chapter_count: usize,
    pub latest_chapter_title: Option<String>,
}

/// B 主路径：更新目录只替换目录与书籍元数据，不清空 read_progress。
#[derive(Clone)]
pub struct UpdateCatalog {
    books: Arc<dyn BookRepository>,
    chapters: Arc<dyn ChapterRepository>,
    discovery: Arc<dyn BookDiscoveryPort>,
}

impl UpdateCatalog {
    pub fn new(
        books: Arc<dyn BookRepository>,
        chapters: Arc<dyn ChapterRepository>,
        discovery: Arc<dyn BookDiscoveryPort>,
    ) -> Self {
        Self {
            books,
            chapters,
            discovery,
        }
    }

    pub fn execute(&self, book_id: &str, now_ms: i64) -> Result<UpdateCatalogResult, ReadingError> {
        let mut book = self
            .books
            .get_book(book_id)?
            .ok_or_else(|| ReadingError::BookNotFound(book_id.to_string()))?;
        let ctx = SourceRequestContext::default();
        let toc_url = if book.toc_url.trim().is_empty() {
            None
        } else {
            Some(book.toc_url.as_str())
        };
        let drafts =
            self.discovery
                .fetch_chapters(&book.source_key, &book.book_url, toc_url, &ctx)?;
        if drafts.is_empty() {
            return Err(ReadingError::InvalidInput(
                "目录为空，已保留现有目录".into(),
            ));
        }
        let chapters = build_chapters(&book.id, &drafts);
        self.chapters.replace_chapters(&book.id, &chapters)?;
        let latest = chapters
            .iter()
            .rev()
            .find(|chapter| !chapter.is_volume)
            .or_else(|| chapters.last())
            .map(|chapter| chapter.title.clone());
        book.total_chapter_count = chapters.len() as i64;
        book.latest_chapter_title = latest.clone();
        book.updated_at = now_ms;
        self.books.upsert_book(&book)?;
        Ok(UpdateCatalogResult {
            book_id: book.id,
            chapter_count: chapters.len(),
            latest_chapter_title: latest,
        })
    }
}
