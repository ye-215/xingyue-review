//! OBS-019 书签摘录锚点恢复与后台章节任务承载；避免继续膨胀既有 ReaderFeature 文件。
use crate::{Book, Chapter, LoadChapter, ReadingError};

use super::{ReaderFeature, ReaderOpenAction};

/// 后台章节加载任务：抓取/净化/排版都只读 Core 端口，结果由 `ReaderFeature` 在 UI 线程提交。
pub struct ReaderChapterTask {
    pub(super) load_chapter: LoadChapter,
    book: Book,
    chapter: Chapter,
    requested_offset: i64,
    anchor_excerpt: Option<String>,
    spec: crate::LayoutSpec,
    force_refresh: bool,
}

/// 章节任务产物：保留目标任务与请求偏移，供失败时恢复打开错误态/保留原章节语义。
pub struct ReaderChapterOutcome {
    pub chapter: Chapter,
    pub requested_offset: i64,
    pub result: Result<crate::LoadChapterResult, ReadingError>,
}

impl ReaderChapterTask {
    pub fn run(self) -> ReaderChapterOutcome {
        let chapter = self.chapter.clone();
        let requested_offset = self.requested_offset;
        let result = self.load_chapter.execute_with_anchor_force(
            &self.book,
            &self.chapter,
            requested_offset,
            self.anchor_excerpt.as_deref(),
            &self.spec,
            self.force_refresh,
        );
        ReaderChapterOutcome {
            chapter,
            requested_offset,
            result,
        }
    }
}

pub(super) fn merge_warnings(anchor: Option<String>, filter: Option<String>) -> Option<String> {
    match (anchor, filter) {
        (Some(anchor), Some(filter)) => Some(format!("{anchor}；{filter}")),
        (Some(anchor), None) => Some(anchor),
        (None, filter) => filter,
    }
}

pub(super) fn new_chapter_task(
    feature: &ReaderFeature,
    book: Book,
    chapter: Chapter,
    requested_offset: i64,
    anchor_excerpt: Option<String>,
) -> ReaderChapterTask {
    ReaderChapterTask {
        load_chapter: feature.load_chapter.clone(),
        book,
        chapter,
        requested_offset,
        anchor_excerpt,
        spec: feature.settings.layout_spec(),
        force_refresh: false,
    }
}

/// 手动刷新当前章：强制绕过读取缓存，成功后覆盖当前书源缓存。
pub(super) fn new_force_chapter_task(
    feature: &ReaderFeature,
    book: Book,
    chapter: Chapter,
    requested_offset: i64,
) -> ReaderChapterTask {
    ReaderChapterTask {
        force_refresh: true,
        ..new_chapter_task(feature, book, chapter, requested_offset, None)
    }
}

impl ReaderFeature {
    pub(super) fn make_chapter_task_force(
        &self,
        book: Book,
        chapter: Chapter,
        requested_offset: i64,
    ) -> ReaderChapterTask {
        new_force_chapter_task(self, book, chapter, requested_offset)
    }
}

impl ReaderFeature {
    /// OBS-019：带书签摘录打开目标章节，用于锚点失效时的模糊恢复。
    pub fn begin_open_at_with_excerpt(
        &mut self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
        excerpt: Option<&str>,
    ) -> ReaderOpenAction {
        self.begin_open_inner(
            book_id,
            Some((chapter_index, chapter_offset, excerpt.map(str::to_string))),
        )
    }

    /// OBS-019：同书跳转支持携带书签摘录，命中后精确定位，失败回退章节开头并提示。
    pub fn begin_jump_in_book_with_excerpt(
        &mut self,
        chapter_index: i64,
        chapter_offset: i64,
        excerpt: Option<&str>,
    ) -> Option<ReaderChapterTask> {
        let book = self.book.clone()?;
        let target_index = Self::select_chapter_index(&self.chapters, chapter_index)?;
        let chapter = self.chapters.get(target_index)?.clone();
        Some(new_chapter_task(
            self,
            book,
            chapter,
            chapter_offset.max(0),
            excerpt.map(str::to_string),
        ))
    }
}
