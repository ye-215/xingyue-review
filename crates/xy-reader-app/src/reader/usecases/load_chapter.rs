use std::sync::{Arc, Mutex};

use crate::library::{Book, Chapter, ChapterContent, ChapterImageRef};
use crate::reader::rules::clamp_offset;
use crate::reader::{
    ChapterContentPort, ChapterLayout, ChapterLayoutPort, ChapterTextFilterPort,
    FilteredChapterText, LayoutSpec,
};
use crate::shared::{ConvertedText, OffsetMap, ScriptConversionCache};
use crate::ReadingError;

pub struct LoadChapterResult {
    pub chapter: Chapter,
    pub content: ChapterContent,
    pub offset: i64,
    pub layout: ChapterLayout,
    pub page: usize,
    /// 排版使用的显示文本（繁简转换后）；`content.text` 始终保留转换前原文。
    pub display_text: String,
    /// 显示偏移 → 原文偏移映射（与 `display_text` 对应；无转换时为恒等映射）。
    pub offset_map: OffsetMap,
    /// 替换净化非阻断降级原因（顶部警告条用）；重新排版沿用当前内容，不重新净化。
    pub filter_warning: Option<String>,
    /// OBS-019：书签摘录在锚点附近无法恢复时，回退章节开头并给出提示。
    pub anchor_warning: Option<String>,
}

#[path = "load_chapter_prelayout.rs"]
mod prelayout;

#[derive(Clone)]
pub struct LoadChapter {
    content: Arc<dyn ChapterContentPort>,
    layout: Arc<dyn ChapterLayoutPort>,
    text_filter: Option<Arc<dyn ChapterTextFilterPort>>,
    script_cache: Arc<Mutex<ScriptConversionCache>>,
}

impl LoadChapter {
    pub fn new(content: Arc<dyn ChapterContentPort>, layout: Arc<dyn ChapterLayoutPort>) -> Self {
        Self {
            content,
            layout,
            text_filter: None,
            script_cache: Arc::new(Mutex::new(ScriptConversionCache::default())),
        }
    }

    pub fn with_text_filter(mut self, text_filter: Arc<dyn ChapterTextFilterPort>) -> Self {
        self.text_filter = Some(text_filter);
        self
    }

    /// 当前已启用替换净化规则数（未注入过滤器时为 0）。
    pub fn enabled_replace_rule_count(&self) -> usize {
        self.text_filter
            .as_ref()
            .map(|filter| filter.enabled_rule_count())
            .unwrap_or(0)
    }

    pub fn update_viewport(&self, width: f32, height: f32) -> Result<(), ReadingError> {
        self.layout.update_viewport(width, height)
    }

    /// 排版前按 `spec.script_mode/script_convert` 生成显示文本（不写回原文），并缓存结果。
    fn convert_for_layout(
        &self,
        text: &str,
        spec: &LayoutSpec,
    ) -> Result<Arc<ConvertedText>, ReadingError> {
        let mut cache = self.script_cache.lock().map_err(|_| {
            ReadingError::LayoutFailed("script conversion cache lock poisoned".into())
        })?;
        Ok(cache.convert(text, spec.script_mode, spec.script_convert))
    }

    /// 对原文执行排版，并把 display 页偏移映射回原文偏移；返回 (原文坐标分页, 显示文本, 映射)。
    fn layout_with_script(
        &self,
        chapter_title: &str,
        source_text: &str,
        images: &[ChapterImageRef],
        requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<(ChapterLayout, Arc<ConvertedText>), ReadingError> {
        let converted = self.convert_for_layout(source_text, spec)?;
        let display_images: Vec<ChapterImageRef> = images
            .iter()
            .map(|image| {
                let mut mapped = image.clone();
                mapped.anchor_char = converted.map_source_to_display(image.anchor_char);
                mapped
            })
            .collect();
        let display_layout = self.layout.layout_chapter_with_images(
            chapter_title,
            &converted.display_text,
            &display_images,
            requested_offset,
            spec,
        )?;
        let layout =
            map_layout_to_source(display_layout, &converted.map, source_text.chars().count());
        Ok((layout, converted))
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
        let (layout, converted) = self.layout_with_script(
            &chapter.title,
            &content.text,
            &content.resources,
            offset,
            spec,
        )?;
        let page = layout.page_for_offset(offset);
        Ok(LoadChapterResult {
            chapter: chapter.clone(),
            content: content.clone(),
            offset,
            layout,
            page,
            display_text: converted.display_text.clone(),
            offset_map: converted.map.clone(),
            filter_warning: None,
            anchor_warning: None,
        })
    }

    pub fn execute(
        &self,
        book: &Book,
        chapter: &Chapter,
        requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<LoadChapterResult, ReadingError> {
        self.execute_with_anchor(book, chapter, requested_offset, None, spec)
    }

    /// OBS-019：按书签摘录恢复锚点；无摘录时保持既有偏移 clamp 行为。
    pub fn execute_with_anchor(
        &self,
        book: &Book,
        chapter: &Chapter,
        requested_offset: i64,
        excerpt: Option<&str>,
        spec: &LayoutSpec,
    ) -> Result<LoadChapterResult, ReadingError> {
        self.execute_inner(book, chapter, requested_offset, excerpt, spec, false)
    }

    /// 手动刷新/重下：强制绕过读取缓存并覆盖当前源缓存；失败保留旧缓存。
    pub fn execute_with_anchor_force(
        &self,
        book: &Book,
        chapter: &Chapter,
        requested_offset: i64,
        excerpt: Option<&str>,
        spec: &LayoutSpec,
        force_refresh: bool,
    ) -> Result<LoadChapterResult, ReadingError> {
        self.execute_inner(
            book,
            chapter,
            requested_offset,
            excerpt,
            spec,
            force_refresh,
        )
    }

    fn execute_inner(
        &self,
        book: &Book,
        chapter: &Chapter,
        requested_offset: i64,
        excerpt: Option<&str>,
        spec: &LayoutSpec,
        force_refresh: bool,
    ) -> Result<LoadChapterResult, ReadingError> {
        let content = if force_refresh {
            self.content.load_content_force(book, chapter)?
        } else {
            self.content.load_content(book, chapter)?
        };
        let filtered = match &self.text_filter {
            Some(filter) => filter.filter_chapter(book, chapter, &content.title, &content.text),
            None => FilteredChapterText {
                title: content.title.clone(),
                text: content.text.clone(),
                warning: None,
            },
        };
        let filter_warning = filtered.warning;
        let mut display_chapter = chapter.clone();
        display_chapter.title = filtered.title.clone();
        let mut resources = content.resources;
        if filtered.text != content.text {
            let limit = filtered.text.chars().count();
            for image in &mut resources {
                image.anchor_char = image.anchor_char.min(limit);
            }
        }
        let content = ChapterContent {
            chapter_id: content.chapter_id,
            title: filtered.title,
            text: filtered.text,
            resources,
            resource_diagnostics: content.resource_diagnostics,
            cached: content.cached,
            cache_source_key: content.cache_source_key,
        };
        let (offset, anchor_warning) =
            resolve_anchor_offset(&content.text, requested_offset, excerpt);
        let (layout, converted) = self.layout_with_script(
            &display_chapter.title,
            &content.text,
            &content.resources,
            offset,
            spec,
        )?;
        let page = layout.page_for_offset(offset);
        Ok(LoadChapterResult {
            chapter: display_chapter,
            content,
            offset,
            layout,
            page,
            display_text: converted.display_text.clone(),
            offset_map: converted.map.clone(),
            filter_warning,
            anchor_warning,
        })
    }
}

/// 书签/高亮锚点恢复（XY-SPEC-001 §3）：先按偏移命中，再在 ±200 字窗口按摘录模糊匹配，
/// 仍失败退回章节开头并返回提示；摘录匹配忽略空白差异。
fn resolve_anchor_offset(
    text: &str,
    requested_offset: i64,
    excerpt: Option<&str>,
) -> (i64, Option<String>) {
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    let Some(excerpt) = excerpt.map(str::trim).filter(|value| !value.is_empty()) else {
        return (clamp_offset(requested_offset, total), None);
    };
    let needle: Vec<char> = excerpt.chars().filter(|ch| !ch.is_whitespace()).collect();
    if needle.is_empty() {
        return (clamp_offset(requested_offset, total), None);
    }
    let requested = clamp_offset(requested_offset, total) as usize;
    let window_start = requested.saturating_sub(200);
    let window_end = (requested + 200).min(chars.len());
    let (compact, mapping) = compact_window(&chars[window_start..window_end]);
    if let Some(position) = find_chars(&compact, &needle) {
        return ((window_start + mapping[position]) as i64, None);
    }
    (0, Some("未找到书签摘录，已定位到章节开头".to_string()))
}

fn compact_window(window: &[char]) -> (Vec<char>, Vec<usize>) {
    let mut compact = Vec::new();
    let mut mapping = Vec::new();
    for (index, ch) in window.iter().enumerate() {
        if !ch.is_whitespace() {
            compact.push(*ch);
            mapping.push(index);
        }
    }
    (compact, mapping)
}

fn find_chars(haystack: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// 分页由显示文本字符偏移回映到原文偏移；保证首 0、末原文长度、单调且连续。
fn map_layout_to_source(
    display_layout: ChapterLayout,
    map: &OffsetMap,
    source_chars: usize,
) -> ChapterLayout {
    if display_layout.pages.is_empty() {
        return ChapterLayout {
            pages: vec![crate::reader::PageSpan {
                page_index: 0,
                start_offset: 0,
                end_offset: source_chars as i64,
            }],
            char_count: source_chars,
        };
    }
    let mut starts: Vec<usize> = display_layout
        .pages
        .iter()
        .map(|page| {
            map.map_display_to_source(page.start_offset.max(0) as usize)
                .min(source_chars)
        })
        .collect();
    if let Some(first) = starts.first_mut() {
        *first = 0;
    }
    for index in 1..starts.len() {
        if starts[index] < starts[index - 1] {
            starts[index] = starts[index - 1];
        }
    }
    let pages = (0..starts.len())
        .map(|index| {
            let start = starts[index];
            let end = starts
                .get(index + 1)
                .copied()
                .unwrap_or(source_chars)
                .max(start)
                .min(source_chars);
            crate::reader::PageSpan {
                page_index: index,
                start_offset: start as i64,
                end_offset: end as i64,
            }
        })
        .collect();
    ChapterLayout {
        pages,
        char_count: source_chars,
    }
}

#[cfg(test)]
mod anchor_tests {
    use super::resolve_anchor_offset;

    #[test]
    fn anchor_uses_offset_when_excerpt_matches() {
        let (offset, warning) = resolve_anchor_offset("前缀摘录正文后缀", 2, Some("摘录正文"));
        assert_eq!(offset, 2);
        assert!(warning.is_none());
    }

    #[test]
    fn anchor_recovers_within_window_ignoring_whitespace() {
        let text = format!("{}书签 摘录{}", "甲".repeat(100), "乙".repeat(200));
        let (offset, warning) = resolve_anchor_offset(&text, 0, Some("书签摘录"));
        assert_eq!(offset, 100);
        assert!(warning.is_none());
    }

    #[test]
    fn anchor_falls_back_to_chapter_start_with_warning() {
        let (offset, warning) = resolve_anchor_offset("完全不同的正文", 3, Some("不存在的摘录"));
        assert_eq!(offset, 0);
        assert_eq!(warning.as_deref(), Some("未找到书签摘录，已定位到章节开头"));
    }
}
