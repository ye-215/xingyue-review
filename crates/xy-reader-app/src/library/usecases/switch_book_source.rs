use std::sync::Arc;

use crate::library::content_relocation::{relocate_bookmarks, relocate_progress};
use crate::library::usecases::add_book_to_shelf::build_chapters;
use crate::library::{
    BookRepository, BookmarkRepository, ReadingProgressRepository, SwitchBookSourceResult,
};
use crate::library::{ReadingAnchor, ReadingProgress};
use crate::search::{BookDiscoveryPort, SourceRequestContext};
use crate::ReadingError;
use xy_reader_model::CacheRepository;

/// 换源：拉取目标详情与目录，单事务替换来源、目录并重定位进度与书签，
/// 保留 book_id 与书架关系。
#[derive(Clone)]
pub struct SwitchBookSource {
    books: Arc<dyn BookRepository>,
    progress: Arc<dyn ReadingProgressRepository>,
    bookmarks: Arc<dyn BookmarkRepository>,
    cache: Arc<dyn CacheRepository>,
    discovery: Arc<dyn BookDiscoveryPort>,
}

impl SwitchBookSource {
    pub fn new(
        books: Arc<dyn BookRepository>,
        progress: Arc<dyn ReadingProgressRepository>,
        bookmarks: Arc<dyn BookmarkRepository>,
        cache: Arc<dyn CacheRepository>,
        discovery: Arc<dyn BookDiscoveryPort>,
    ) -> Self {
        Self {
            books,
            progress,
            bookmarks,
            cache,
            discovery,
        }
    }

    /// 兼容入口：使用默认口径（进度/分组排序/作者；默认保留正文缓存，不勾选删除已下载章节）。
    pub fn execute(
        &self,
        book_id: &str,
        detail_key: &str,
        now_ms: i64,
    ) -> Result<SwitchBookSourceResult, ReadingError> {
        self.execute_with_options(book_id, detail_key, DEFAULT_SWITCH_OPTIONS, now_ms)
    }

    /// GAP-035：按换源选项掩码执行；仅 bit0/1/5/7 生效，其余位忽略。
    pub fn execute_with_options(
        &self,
        book_id: &str,
        detail_key: &str,
        options: i32,
        now_ms: i64,
    ) -> Result<SwitchBookSourceResult, ReadingError> {
        let options = options & SUPPORTED_SWITCH_OPTIONS;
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
        let author = if (options & SWITCH_OPTION_AUTHOR) != 0 && !detail.author.trim().is_empty() {
            detail.author.trim().to_string()
        } else {
            book.author.clone()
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
        let readable_count = chapters.iter().filter(|chapter| !chapter.is_volume).count();
        let chapter_count = if readable_count > 0 {
            readable_count
        } else {
            chapters.len()
        };
        book.total_chapter_count = chapter_count as i64;
        book.latest_chapter_title = latest.clone();
        book.updated_at = now_ms;

        let old_progress = self.progress.get_progress(book_id)?;
        let relocated_progress = old_progress.as_ref().map(|old| {
            if (options & SWITCH_OPTION_PROGRESS) != 0 {
                relocate_progress(old, &chapters, now_ms)
            } else {
                // 关闭「阅读进度」时不保留旧偏移：落到新目录首个正文章开头。
                let first = chapters
                    .iter()
                    .find(|chapter| !chapter.is_volume)
                    .unwrap_or(&chapters[0]);
                ReadingProgress {
                    book_id: old.book_id.clone(),
                    anchor: ReadingAnchor::from_chapter(first, 0),
                    chapter_title: first.title.clone(),
                    device_id: old.device_id.clone(),
                    updated_at: now_ms.max(old.updated_at),
                }
            }
        });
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
        // XY-PLAN-025 Phase 4：默认保留正文缓存以便新源按逻辑章节序号回退旧源；
        // 仅显式勾选「删除已下载章节」时才清理当前书全部正文缓存。
        if (options & SWITCH_OPTION_DELETE_CACHE) != 0 {
            self.cache.clear_book(book_id)?;
        }

        Ok(SwitchBookSourceResult {
            book_id: book.id,
            book_name: book.name,
            source_name: book.source_name,
            chapter_count,
            latest_chapter_title: latest,
        })
    }
}

/// 换源选项位（对齐 ReaderSourceOptionSheet/GAP-035 口径 B）。
pub const SUPPORTED_SWITCH_OPTIONS: i32 = 1 | 2 | 32 | 128;
pub const DEFAULT_SWITCH_OPTIONS: i32 = 1 | 2 | 32;
pub const SWITCH_OPTION_PROGRESS: i32 = 1;
pub const SWITCH_OPTION_GROUP_ORDER: i32 = 2;
pub const SWITCH_OPTION_AUTHOR: i32 = 32;
pub const SWITCH_OPTION_DELETE_CACHE: i32 = 128;
