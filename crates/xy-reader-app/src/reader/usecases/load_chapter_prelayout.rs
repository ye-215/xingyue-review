//! `LoadChapter` 相邻章后台预排（XY-PLAN-025 §7.1）。
use super::LoadChapter;
use crate::library::{Book, Chapter, ChapterImageRef};
use crate::reader::{FilteredChapterText, LayoutSpec};
use crate::ReadingError;

impl LoadChapter {
    /// 相邻章后台预排（XY-PLAN-025 §7.1）：复用与当前章一致的净化/繁简/图片锚点链路，
    /// 只把排版结果写入几何窗口（current±1）；失败不打断阅读，由调用方忽略错误。
    pub fn prelayout_neighbor(
        &self,
        book: &Book,
        chapter: &Chapter,
        scope: &str,
        chapter_index: usize,
        spec: &LayoutSpec,
    ) -> Result<(), ReadingError> {
        // 仅预排已有正文缓存的相邻章（本地 TXT 无网络副作用，可直接区间读取），
        // 避免后台预排对网络书隐式触发请求。
        let local = book.book_type == crate::LOCAL_TXT_BOOK_TYPE;
        if !local && !self.content.is_cached(book, chapter).unwrap_or(false) {
            return Ok(());
        }
        let content = self.content.load_content(book, chapter)?;
        let filtered = match &self.text_filter {
            Some(filter) => filter.filter_chapter(book, chapter, &content.title, &content.text),
            None => FilteredChapterText {
                title: content.title.clone(),
                text: content.text.clone(),
                warning: None,
            },
        };
        let mut resources = content.resources;
        if filtered.text != content.text {
            let limit = filtered.text.chars().count();
            for image in &mut resources {
                image.anchor_char = image.anchor_char.min(limit);
            }
        }
        let converted = self.convert_for_layout(&filtered.text, spec)?;
        let display_images: Vec<ChapterImageRef> = resources
            .iter()
            .map(|image| {
                let mut mapped = image.clone();
                mapped.anchor_char = converted.map_source_to_display(image.anchor_char);
                mapped
            })
            .collect();
        self.layout.prelayout_chapter_with_images(
            scope,
            chapter_index,
            &filtered.title,
            &converted.display_text,
            &display_images,
            spec,
        )
    }
}
