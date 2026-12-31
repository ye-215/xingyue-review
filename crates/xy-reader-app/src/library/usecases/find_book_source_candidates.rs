use std::sync::Arc;

use crate::library::{BookRepository, SourceSwitchCandidate};
use crate::search::{BookDiscoveryPort, SourceRequestContext};
use crate::ReadingError;

/// 换源候选列表：按当前书名搜索，再排除与当前书源+书籍 URL 相同的目标。
#[derive(Clone)]
pub struct FindBookSourceCandidates {
    books: Arc<dyn BookRepository>,
    discovery: Arc<dyn BookDiscoveryPort>,
}

impl FindBookSourceCandidates {
    pub fn new(books: Arc<dyn BookRepository>, discovery: Arc<dyn BookDiscoveryPort>) -> Self {
        Self { books, discovery }
    }

    pub fn execute(&self, book_id: &str) -> Result<Vec<SourceSwitchCandidate>, ReadingError> {
        let book = self
            .books
            .get_book(book_id)?
            .ok_or_else(|| ReadingError::BookNotFound(book_id.to_string()))?;
        if book.name.trim().is_empty() {
            return Ok(Vec::new());
        }
        let ctx = SourceRequestContext::default();
        let results = self.discovery.search_books(book.name.trim(), &ctx)?;
        let mut candidates = Vec::new();
        for result in results.items {
            let Ok(detail) = self.discovery.load_book_detail(&result.detail_key, &ctx) else {
                continue;
            };
            if detail.source_key == book.source_key && detail.book_url == book.book_url {
                continue;
            }
            let chapter_count = if detail.chapters.is_empty() {
                let toc_url = if detail.toc_url.trim().is_empty() {
                    None
                } else {
                    Some(detail.toc_url.as_str())
                };
                self.discovery
                    .fetch_chapters(&detail.source_key, &detail.book_url, toc_url, &ctx)
                    .map(|chapters| chapters.len())
                    .unwrap_or(0)
            } else {
                detail.chapters.len()
            };
            candidates.push(SourceSwitchCandidate {
                detail_key: detail.detail_key,
                source_key: detail.source_key,
                source_name: detail.source_name,
                book_url: detail.book_url,
                name: detail.name,
                author: detail.author,
                chapter_count,
                detail_pending: false,
            });
        }
        Ok(candidates)
    }
}
