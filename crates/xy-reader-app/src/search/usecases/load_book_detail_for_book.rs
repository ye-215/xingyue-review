use std::sync::Arc;

use crate::library::{BookRepository, ChapterRepository};
use crate::search::{BookDetail, ChapterDraft};
use crate::ReadingError;

/// 首页/最近阅读进入详情：直接从书架权威数据（books + chapters）组装详情，不依赖网络发现源。
pub struct LoadBookDetailForBook {
    books: Arc<dyn BookRepository>,
    chapters: Arc<dyn ChapterRepository>,
}

impl LoadBookDetailForBook {
    pub fn new(books: Arc<dyn BookRepository>, chapters: Arc<dyn ChapterRepository>) -> Self {
        Self { books, chapters }
    }

    pub fn execute(&self, book_id: &str) -> Result<BookDetail, ReadingError> {
        let book = self
            .books
            .get_book(book_id)?
            .ok_or_else(|| ReadingError::BookNotFound(book_id.to_string()))?;
        let chapters = self
            .chapters
            .list_chapters(book_id)?
            .into_iter()
            .map(|chapter| ChapterDraft {
                url: chapter.url,
                title: chapter.title,
                is_volume: chapter.is_volume,
            })
            .collect();
        Ok(BookDetail {
            detail_key: format!("shelf:{book_id}"),
            source_id: book.source_id,
            source_key: book.source_key,
            source_name: book.source_name,
            book_url: book.book_url,
            toc_url: book.toc_url,
            name: book.name,
            author: book.author,
            book_type: book.book_type,
            cover_url: book.cover_url,
            intro: book.intro,
            chapters,
        })
    }
}
