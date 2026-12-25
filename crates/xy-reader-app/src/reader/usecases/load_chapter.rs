use std::sync::Arc;

use crate::library::{Book, Chapter, ChapterContent};
use crate::reader::rules::clamp_offset;
use crate::reader::{
    ChapterContentPort, ChapterLayout, ChapterLayoutPort, ChapterTextFilterPort,
    FilteredChapterText, LayoutSpec,
};
use crate::ReadingError;

pub struct LoadChapterResult {
    pub chapter: Chapter,
    pub content: ChapterContent,
    pub offset: i64,
    pub layout: ChapterLayout,
    pub page: usize,
}

#[derive(Clone)]
pub struct LoadChapter {
    content: Arc<dyn ChapterContentPort>,
    layout: Arc<dyn ChapterLayoutPort>,
    text_filter: Option<Arc<dyn ChapterTextFilterPort>>,
}

impl LoadChapter {
    pub fn new(content: Arc<dyn ChapterContentPort>, layout: Arc<dyn ChapterLayoutPort>) -> Self {
        Self {
            content,
            layout,
            text_filter: None,
        }
    }

    pub fn with_text_filter(mut self, text_filter: Arc<dyn ChapterTextFilterPort>) -> Self {
        self.text_filter = Some(text_filter);
        self
    }

    pub fn update_viewport(&self, width: f32, height: f32) -> Result<(), ReadingError> {
        self.layout.update_viewport(width, height)
    }

    /// 只对内存中已加载（含文本净化结果）的章节按新排版规格重排，不触网也不重读缓存。
    pub fn reflow(
        &self,
        chapter: &Chapter,
        content: &ChapterContent,
        requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<LoadChapterResult, ReadingError> {
        let offset = clamp_offset(requested_offset, content.char_len());
        let layout = self
            .layout
            .layout_chapter(&chapter.title, &content.text, offset, spec)?;
        let page = layout.page_for_offset(offset);
        Ok(LoadChapterResult {
            chapter: chapter.clone(),
            content: content.clone(),
            offset,
            layout,
            page,
        })
    }

    pub fn execute(
        &self,
        book: &Book,
        chapter: &Chapter,
        requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<LoadChapterResult, ReadingError> {
        let content = self.content.load_content(book, chapter)?;
        let filtered = match &self.text_filter {
            Some(filter) => filter.filter_chapter(book, chapter, &content.title, &content.text),
            None => FilteredChapterText {
                title: content.title.clone(),
                text: content.text.clone(),
            },
        };
        let mut display_chapter = chapter.clone();
        display_chapter.title = filtered.title.clone();
        let content = ChapterContent {
            chapter_id: content.chapter_id,
            title: filtered.title,
            text: filtered.text,
            cached: content.cached,
        };
        let offset = clamp_offset(requested_offset, content.char_len());
        let layout =
            self.layout
                .layout_chapter(&display_chapter.title, &content.text, offset, spec)?;
        let page = layout.page_for_offset(offset);
        Ok(LoadChapterResult {
            chapter: display_chapter,
            content,
            offset,
            layout,
            page,
        })
    }
}
