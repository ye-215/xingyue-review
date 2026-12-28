use std::sync::Arc;

use crate::library::content_relocation::{relocate_bookmarks, relocate_progress};
use crate::library::{
    validate_book_group_name, Book, BookGroupRepository, BookRepository, BookmarkRepository,
    Chapter, ReadingProgressRepository,
};
use crate::search::{BookDetail, ChapterDraft};
use crate::shared::BookId;
use crate::ReadingError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddBookResult {
    pub book_id: BookId,
    pub created: bool,
    pub chapter_count: usize,
}

/// B 主路径：加入书架由单一 UseCase 组合写入书籍元数据与初始目录。
#[derive(Clone)]
pub struct AddBookToShelf {
    books: Arc<dyn BookRepository>,
    groups: Arc<dyn BookGroupRepository>,
    progress: Arc<dyn ReadingProgressRepository>,
    bookmarks: Arc<dyn BookmarkRepository>,
}

impl AddBookToShelf {
    pub fn new(
        books: Arc<dyn BookRepository>,
        groups: Arc<dyn BookGroupRepository>,
        progress: Arc<dyn ReadingProgressRepository>,
        bookmarks: Arc<dyn BookmarkRepository>,
    ) -> Self {
        Self {
            books,
            groups,
            progress,
            bookmarks,
        }
    }

    pub fn execute(&self, detail: &BookDetail, now_ms: i64) -> Result<AddBookResult, ReadingError> {
        self.execute_with_group(detail, None, now_ms)
    }

    pub fn execute_with_group(
        &self,
        detail: &BookDetail,
        group_name: Option<&str>,
        now_ms: i64,
    ) -> Result<AddBookResult, ReadingError> {
        if detail.name.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书名不能为空".into()));
        }
        if detail.book_url.trim().is_empty() || detail.source_key.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书源或书籍 URL 不能为空".into()));
        }
        // GAP-008：分组名在写入书籍/目录之前完成归一化与校验，非法分组不产生任何半写入。
        let normalized_group = match group_name.map(str::trim).filter(|name| !name.is_empty()) {
            Some(name) => Some(validate_book_group_name(name)?),
            None => None,
        };

        let existing = self
            .books
            .find_by_source_url(&detail.source_key, &detail.book_url)?;
        let created = existing.is_none();
        let mut book = match existing {
            Some(book) => book,
            None => Book::new(
                detail.name.trim(),
                detail.author.trim(),
                &detail.source_key,
                &detail.source_name,
                &detail.book_url,
                &detail.toc_url,
                now_ms,
            ),
        };

        book.name = detail.name.trim().to_string();
        book.author = detail.author.trim().to_string();
        book.source_id = detail.source_id.clone().or(book.source_id);
        book.source_name = detail.source_name.clone();
        book.toc_url = detail.toc_url.clone();
        book.book_type = detail.book_type.clone();
        book.cover_url = detail.cover_url.clone();
        book.intro = detail.intro.clone();
        let chapter_count = if !detail.chapters.is_empty() {
            let readable = detail
                .chapters
                .iter()
                .filter(|draft| !draft.is_volume)
                .count();
            if readable > 0 {
                readable
            } else {
                detail.chapters.len()
            }
        } else {
            book.total_chapter_count.max(0) as usize
        };
        book.total_chapter_count = chapter_count as i64;
        if let Some(last) = detail
            .chapters
            .iter()
            .rev()
            .find(|draft| !draft.is_volume)
            .or_else(|| detail.chapters.last())
        {
            book.latest_chapter_title = Some(last.title.clone());
        }
        book.updated_at = now_ms;

        if detail.chapters.is_empty() {
            self.books.upsert_book(&book)?;
        } else {
            let chapters = build_chapters(&book.id, &detail.chapters);
            // GAP-049：重复添加且新目录替换时，按标题/URL/顺序重定位旧进度与书签，避免 FK 置空。
            let old_progress = if created {
                None
            } else {
                self.progress.get_progress(&book.id)?
            };
            let relocated_progress = old_progress
                .as_ref()
                .map(|old| relocate_progress(old, &chapters, now_ms));
            let old_bookmarks = if created {
                Vec::new()
            } else {
                self.bookmarks.list_bookmarks(Some(&book.id))?
            };
            let relocated_bookmarks = relocate_bookmarks(&old_bookmarks, &chapters, now_ms);
            // 书籍元数据、初始目录与重定位后的进度/书签在同一事务内写入。
            self.books.replace_book_with_chapters(
                &book,
                &chapters,
                relocated_progress.as_ref(),
                &relocated_bookmarks,
                None,
                now_ms,
            )?;
        }
        if let Some(group_name) = normalized_group.as_deref() {
            let group = self.groups.ensure_group(group_name, now_ms)?;
            self.groups.assign_book(&book.id, &group.id, now_ms)?;
        }
        Ok(AddBookResult {
            book_id: book.id,
            created,
            chapter_count,
        })
    }
}

pub(crate) fn build_chapters(book_id: &str, drafts: &[ChapterDraft]) -> Vec<Chapter> {
    drafts
        .iter()
        .enumerate()
        .map(|(index, draft)| {
            let mut chapter = Chapter::new(
                book_id,
                index as i64,
                draft.url.clone(),
                draft.title.clone(),
            );
            chapter.is_volume = draft.is_volume;
            chapter
        })
        .collect()
}
