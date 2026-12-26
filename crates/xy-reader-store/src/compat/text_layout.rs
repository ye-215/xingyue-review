use std::sync::{Arc, Mutex};

use super::parley_adapter::{FixedFontStackProvider, FontStackProvider, ParleyChapterAdapter};
use xy_reader_model::{
    ChapterLayout, ChapterLayoutPort, LayoutSpec, PageSpan, ReadingError,
    FONT_FAMILY_SOURCE_HAN_SERIF_CN, FONT_FAMILY_SYSTEM_DEFAULT, LEGACY_FONT_FAMILY_DEFAULT,
    LEGACY_FONT_FAMILY_SERIF,
};
use xy_text::{
    Block, ChapterDoc, FontStack, LayoutEngine, LayoutOptions, RichText, DEFAULT_FONT_FAMILY,
};

const DEFAULT_FONT_DATA: &[u8] = include_bytes!("../../../../assets/fonts/XingYueTestSans.otf");
const SERIF_FONT_DATA: &[u8] = include_bytes!("../../../../assets/fonts/XingYueSerif.otf");
const SERIF_FONT_FAMILY: &str = "Noto Serif CJK SC";

/// 基于 `xy-text` 的章节排版适配器：只输出页与字符偏移的映射，不生成像素。
pub struct TextChapterLayout {
    engine: Mutex<LayoutEngine>,
    serif_engine: Mutex<LayoutEngine>,
    options: Mutex<LayoutOptions>,
    parley: Option<ParleyChapterAdapter>,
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
            parley: None,
        })
    }

    /// Parley 主链路模式：字体逻辑 ID 经 `FontStackProvider`（平台字体注册表）解析为
    /// 受限字体栈（选中字体 + 系统默认回退）；每次按字体指纹复用引擎。
    pub fn with_font_provider(
        options: LayoutOptions,
        provider: Arc<dyn FontStackProvider>,
        opencc_version: impl Into<String>,
    ) -> Result<Self, ReadingError> {
        let mut layout = Self::with_options(options.clone())?;
        layout.parley = Some(ParleyChapterAdapter::new(options, provider, opencc_version));
        Ok(layout)
    }

    /// Parley 主链路固定字体栈便利构造（单字体测试/装配）。
    pub fn with_font_stack(
        options: LayoutOptions,
        stack: FontStack,
        opencc_version: impl Into<String>,
    ) -> Result<Self, ReadingError> {
        Self::with_font_provider(
            options,
            Arc::new(FixedFontStackProvider(stack)),
            opencc_version,
        )
    }

    pub fn is_parley(&self) -> bool {
        self.parley.is_some()
    }

    pub fn options(&self) -> Result<LayoutOptions, ReadingError> {
        if let Some(parley) = &self.parley {
            return parley.options();
        }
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
        if let Some(parley) = &self.parley {
            return parley.update_viewport(width, height);
        }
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
        if let Some(parley) = &self.parley {
            return parley.layout_chapter(_chapter_title, text, _requested_offset, spec);
        }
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
#[path = "text_layout_tests.rs"]
mod tests;
