use std::sync::Mutex;

use xy_reader_model::{
    ChapterLayout, ChapterLayoutPort, LayoutSpec, PageSpan, ReadingError,
    FONT_FAMILY_SOURCE_HAN_SERIF_CN, FONT_FAMILY_SYSTEM_DEFAULT, LEGACY_FONT_FAMILY_DEFAULT,
    LEGACY_FONT_FAMILY_SERIF,
};
use xy_text::{Block, ChapterDoc, LayoutEngine, LayoutOptions, RichText, DEFAULT_FONT_FAMILY};

const DEFAULT_FONT_DATA: &[u8] = include_bytes!("../../../../assets/fonts/XingYueTestSans.otf");
const SERIF_FONT_DATA: &[u8] = include_bytes!("../../../../assets/fonts/XingYueSerif.otf");
const SERIF_FONT_FAMILY: &str = "Noto Serif CJK SC";

/// 基于 `xy-text` 的章节排版适配器：只输出页与字符偏移的映射，不生成像素。
pub struct TextChapterLayout {
    engine: Mutex<LayoutEngine>,
    serif_engine: Mutex<LayoutEngine>,
    options: Mutex<LayoutOptions>,
}

impl TextChapterLayout {
    pub fn new() -> Result<Self, ReadingError> {
        Self::with_options(LayoutOptions::default())
    }

    pub fn with_options(options: LayoutOptions) -> Result<Self, ReadingError> {
        let engine = LayoutEngine::new(DEFAULT_FONT_DATA)
            .map_err(|error| ReadingError::LayoutFailed(error.to_string()))?;
        let serif_engine = LayoutEngine::with_family(SERIF_FONT_DATA, SERIF_FONT_FAMILY)
            .map_err(|error| ReadingError::LayoutFailed(error.to_string()))?;
        Ok(Self {
            engine: Mutex::new(engine),
            serif_engine: Mutex::new(serif_engine),
            options: Mutex::new(options),
        })
    }

    pub fn options(&self) -> Result<LayoutOptions, ReadingError> {
        self.options
            .lock()
            .map(|options| options.clone())
            .map_err(|_| ReadingError::LayoutFailed("layout options lock poisoned".into()))
    }

    fn effective_options(&self, spec: &LayoutSpec) -> Result<LayoutOptions, ReadingError> {
        let mut options = self.options()?;
        options.font_size_px = spec.font_size_px;
        let font_id = spec.font_family.trim().to_ascii_lowercase();
        options.font_family = match font_id.as_str() {
            FONT_FAMILY_SYSTEM_DEFAULT | LEGACY_FONT_FAMILY_DEFAULT => {
                DEFAULT_FONT_FAMILY.to_string()
            }
            FONT_FAMILY_SOURCE_HAN_SERIF_CN | LEGACY_FONT_FAMILY_SERIF => {
                SERIF_FONT_FAMILY.to_string()
            }
            // Phase 1 尚无字体注册表：已登记但暂未接入的字体显式报错，不静默回退系统默认。
            id if id.starts_with("builtin:") || id.starts_with("imported:") => {
                return Err(ReadingError::LayoutFailed(format!(
                    "字体 {font_id} 尚未接入字体注册表（XY-PLAN-015 Phase 3）"
                )));
            }
            "" => {
                return Err(ReadingError::LayoutFailed(
                    "字体逻辑 ID 不能为空".to_string(),
                ));
            }
            _ => {
                return Err(ReadingError::LayoutFailed(format!(
                    "未知字体逻辑 ID：{font_id}"
                )));
            }
        };
        options.line_height = spec.line_height;
        options.paragraph_spacing_em = spec.paragraph_spacing_em;
        options.first_line_indent_em = spec.first_line_indent_em;
        options.letter_spacing_em = spec.letter_spacing_em;
        options.heading_gap_em = spec.heading_gap_em;
        Ok(options)
    }

    fn layout_inner(
        &self,
        text: &str,
        options: &LayoutOptions,
    ) -> Result<(ChapterDoc, Vec<usize>, xy_text::LayoutResult), ReadingError> {
        let mut blocks = Vec::new();
        let mut line_starts = Vec::new();
        let mut offset = 0usize;
        for line in text.lines() {
            line_starts.push(offset);
            offset += line.chars().count() + 1;
            blocks.push(Block::Paragraph(RichText::plain(line)));
        }
        let doc = ChapterDoc { blocks };
        let engine_cell = if options.font_family == SERIF_FONT_FAMILY {
            &self.serif_engine
        } else {
            &self.engine
        };
        let mut engine = engine_cell
            .lock()
            .map_err(|_| ReadingError::LayoutFailed("layout engine lock poisoned".into()))?;
        let layout = engine
            .try_layout(&doc, options)
            .map_err(|error| ReadingError::LayoutFailed(error.to_string()))?;
        Ok((doc, line_starts, layout))
    }

    fn anchor_to_text_offset(
        anchor: xy_text::Anchor,
        line_starts: &[usize],
        char_count: usize,
    ) -> usize {
        let line_start = line_starts
            .get(anchor.block_idx)
            .copied()
            .unwrap_or(char_count);
        (line_start + anchor.char_offset).min(char_count)
    }
}

impl ChapterLayoutPort for TextChapterLayout {
    fn update_viewport(&self, width: f32, height: f32) -> Result<(), ReadingError> {
        let mut options = self
            .options
            .lock()
            .map_err(|_| ReadingError::LayoutFailed("layout options lock poisoned".into()))?;
        options.viewport = (width.max(1.0), height.max(1.0));
        Ok(())
    }

    fn layout_chapter(
        &self,
        _chapter_title: &str,
        text: &str,
        _requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<ChapterLayout, ReadingError> {
        let char_count = text.chars().count();
        let options = self.effective_options(spec)?;
        let (_doc, line_starts, layout) = self.layout_inner(text, &options)?;

        if layout.pages.is_empty() {
            return Ok(ChapterLayout {
                pages: vec![PageSpan {
                    page_index: 0,
                    start_offset: 0,
                    end_offset: char_count as i64,
                }],
                char_count,
            });
        }

        let mut page_starts: Vec<usize> = layout
            .pages
            .iter()
            .map(|page| Self::anchor_to_text_offset(page.first, &line_starts, char_count))
            .collect();
        if let Some(first) = page_starts.first_mut() {
            *first = 0;
        }
        for index in 1..page_starts.len() {
            if page_starts[index] < page_starts[index - 1] {
                page_starts[index] = page_starts[index - 1];
            }
        }

        let pages = (0..page_starts.len())
            .map(|index| {
                let start = page_starts[index];
                let end = page_starts
                    .get(index + 1)
                    .copied()
                    .unwrap_or(char_count)
                    .max(start)
                    .min(char_count);
                PageSpan {
                    page_index: index,
                    start_offset: start as i64,
                    end_offset: end as i64,
                }
            })
            .collect();

        Ok(ChapterLayout { pages, char_count })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_text::{EdgeInsets, LayoutOptions};

    fn default_spec() -> LayoutSpec {
        LayoutSpec::default()
    }

    fn small_layout() -> TextChapterLayout {
        let options = LayoutOptions {
            viewport: (360.0, 640.0),
            margins: EdgeInsets::all(24.0),
            font_size_px: 20.0,
            line_height: 1.6,
            ..LayoutOptions::default()
        };
        TextChapterLayout::with_options(options).unwrap()
    }

    #[test]
    fn page_spans_cover_the_whole_canonical_text() {
        let layout = small_layout();
        let text = (0..60)
            .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
            .collect::<Vec<_>>()
            .join("\n");
        let result = layout
            .layout_chapter("标题", &text, 0, &default_spec())
            .unwrap();
        assert!(result.page_count() > 1);
        assert_eq!(result.char_count, text.chars().count());
        assert_eq!(result.pages.first().unwrap().start_offset, 0);
        assert_eq!(
            result.pages.last().unwrap().end_offset,
            text.chars().count() as i64
        );
        for pair in result.pages.windows(2) {
            assert_eq!(pair[0].end_offset, pair[1].start_offset);
        }
    }

    #[test]
    fn viewport_update_changes_pagination() {
        let layout = small_layout();
        let text = (0..60)
            .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
            .collect::<Vec<_>>()
            .join("\n");
        let narrow_pages = layout
            .layout_chapter("标题", &text, 0, &default_spec())
            .unwrap()
            .page_count();
        layout.update_viewport(720.0, 1200.0).unwrap();
        let wide_pages = layout
            .layout_chapter("标题", &text, 0, &default_spec())
            .unwrap()
            .page_count();
        assert!(wide_pages < narrow_pages);
        assert_eq!(layout.options().unwrap().viewport, (720.0, 1200.0));
    }

    #[test]
    fn layout_spec_changes_pagination() {
        let layout = small_layout();
        let text = (0..60)
            .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut large = default_spec();
        large.font_size_px = 28.0;
        large.line_height = 2.0;
        let small_pages = layout
            .layout_chapter("标题", &text, 0, &default_spec())
            .unwrap()
            .page_count();
        let large_pages = layout
            .layout_chapter("标题", &text, 0, &large)
            .unwrap()
            .page_count();
        assert!(large_pages > small_pages);
    }

    #[test]
    fn serif_font_family_layouts_text() {
        let layout = small_layout();
        let mut spec = default_spec();
        spec.font_family = "serif".into();
        let text = "宋体排版测试：星阅基础阅读设置支持默认字体与宋体。";
        let result = layout.layout_chapter("标题", text, 0, &spec).unwrap();
        assert_eq!(result.char_count, text.chars().count());
        assert_eq!(result.page_count(), 1);
    }

    #[test]
    fn page_for_offset_maps_edges_and_end() {
        let layout = small_layout();
        let text = (0..60)
            .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
            .collect::<Vec<_>>()
            .join("\n");
        let result = layout
            .layout_chapter("标题", &text, 0, &default_spec())
            .unwrap();
        let second = result.page_span(1).unwrap();
        assert_eq!(result.page_for_offset(second.start_offset), 1);
        assert_eq!(
            result.page_for_offset(result.pages.last().unwrap().end_offset),
            result.page_count() - 1
        );
    }

    #[test]
    fn effective_options_forwards_all_layout_spec_fields() {
        let layout = small_layout();
        let mut spec = default_spec();
        spec.font_family = FONT_FAMILY_SOURCE_HAN_SERIF_CN.to_string();
        spec.font_size_px = 21.0;
        spec.line_height = 1.9;
        spec.paragraph_spacing_em = 1.1;
        spec.first_line_indent_em = 1.5;
        spec.letter_spacing_em = 0.2;
        spec.heading_gap_em = 1.8;
        let options = layout.effective_options(&spec).unwrap();
        assert_eq!(options.font_family, SERIF_FONT_FAMILY);
        assert_eq!(options.font_size_px, 21.0);
        assert_eq!(options.line_height, 1.9);
        assert_eq!(options.paragraph_spacing_em, 1.1);
        assert_eq!(options.first_line_indent_em, 1.5);
        assert_eq!(options.letter_spacing_em, 0.2);
        assert_eq!(options.heading_gap_em, 1.8);

        spec.font_family = FONT_FAMILY_SYSTEM_DEFAULT.to_string();
        let options = layout.effective_options(&spec).unwrap();
        assert_eq!(options.font_family, DEFAULT_FONT_FAMILY);
    }

    #[test]
    fn unknown_or_unregistered_font_ids_do_not_silently_fallback() {
        let layout = small_layout();
        for font_id in [
            "",
            "comic",
            "builtin:lxgw-wenkai-gb",
            "builtin:lxgw-wenkai-gb-screen",
            "imported:abc123",
        ] {
            let mut spec = default_spec();
            spec.font_family = font_id.to_string();
            let error = layout.effective_options(&spec).unwrap_err();
            assert!(
                matches!(error, ReadingError::LayoutFailed(_)),
                "font_id={font_id:?} error={error:?}"
            );
        }
    }
}
