use std::sync::Arc;

use crate::library::content_relocation::{relocate_bookmarks, relocate_progress};
use crate::library::usecases::add_book_to_shelf::build_chapters;
use crate::library::{
    BookRepository, BookmarkRepository, ReadingProgressRepository, SwitchBookSourceResult,
};
use crate::search::{BookDiscoveryPort, SourceRequestContext};
use crate::ReadingError;

/// 换源：拉取目标详情与目录，单事务替换来源、目录并重定位进度与书签，
/// 保留 book_id 与书架关系。
#[derive(Clone)]
pub struct SwitchBookSource {
    books: Arc<dyn BookRepository>,
    progress: Arc<dyn ReadingProgressRepository>,
    bookmarks: Arc<dyn BookmarkRepository>,
    discovery: Arc<dyn BookDiscoveryPort>,
}

impl SwitchBookSource {
    pub fn new(
        books: Arc<dyn BookRepository>,
        progress: Arc<dyn ReadingProgressRepository>,
        bookmarks: Arc<dyn BookmarkRepository>,
        discovery: Arc<dyn BookDiscoveryPort>,
    ) -> Self {
        Self {
            books,
            progress,
            bookmarks,
            discovery,
        }
    }

    pub fn execute(
        &self,
        book_id: &str,
        detail_key: &str,
        now_ms: i64,
    ) -> Result<SwitchBookSourceResult, ReadingError> {
        if detail_key.trim().is_empty() {
            return Err(ReadingError::InvalidInput("目标书源标识不能为空".into()));
        }
        let mut book = self
            .books
            .get_book(book_id)?
            .ok_or_else(|| ReadingError::BookNotFound(book_id.to_string()))?;
        let ctx = SourceRequestContext::default();
        let detail = self.discovery.load_book_detail(detail_key, &ctx)?;
        if detail.source_key == book.source_key && detail.book_url == book.book_url {
            return Err(ReadingError::InvalidInput("目标书源与当前书源相同".into()));
        }
        let drafts = if detail.chapters.is_empty() {
            let toc_url = if detail.toc_url.trim().is_empty() {
                None
            } else {
                Some(detail.toc_url.as_str())
            };
            self.discovery
                .fetch_chapters(&detail.source_key, &detail.book_url, toc_url, &ctx)?
        } else {
            detail.chapters.clone()
        };
        if drafts.is_empty() {
            return Err(ReadingError::InvalidInput(
                "目标书源目录为空，已保留原书源与目录".into(),
            ));
        }
        let chapters = build_chapters(&book.id, &drafts);
        let latest = chapters
            .iter()
            .rev()
            .find(|chapter| !chapter.is_volume)
            .or_else(|| chapters.last())
            .map(|chapter| chapter.title.clone());

        // book_id / created_at 不变，只替换来源与元数据。
        let name = if detail.name.trim().is_empty() {
            book.name.clone()
        } else {
            detail.name.trim().to_string()
        };
        let author = if detail.author.trim().is_empty() {
            book.author.clone()
        } else {
            detail.author.trim().to_string()
        };
        book.source_id = detail.source_id.clone().or(book.source_id);
        book.source_key = detail.source_key.clone();
        book.source_name = detail.source_name.clone();
        book.book_url = detail.book_url.clone();
        book.toc_url = detail.toc_url.clone();
        book.name = name;
        book.author = author;
        book.book_type = detail.book_type.clone();
        if detail.cover_url.is_some() {
            book.cover_url = detail.cover_url.clone();
        }
        if detail.intro.is_some() {
            book.intro = detail.intro.clone();
        }
        book.total_chapter_count = chapters.len() as i64;
        book.latest_chapter_title = latest.clone();
        book.updated_at = now_ms;

        let relocated_progress = self
            .progress
            .get_progress(book_id)?
            .as_ref()
            .map(|old| relocate_progress(old, &chapters, now_ms));
        let old_bookmarks = self.bookmarks.list_bookmarks(Some(book_id))?;
        let relocated_bookmarks = relocate_bookmarks(&old_bookmarks, &chapters, now_ms);

        self.books.replace_book_with_chapters(
            &book,
            &chapters,
            relocated_progress.as_ref(),
            &relocated_bookmarks,
            None,
            now_ms,
        )?;

        Ok(SwitchBookSourceResult {
            book_id: book.id,
            book_name: book.name,
            source_name: book.source_name,
            chapter_count: chapters.len(),
            latest_chapter_title: latest,
        })
    }
}
