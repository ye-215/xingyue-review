use std::sync::{Arc, Mutex};

use super::parley_adapter::{FixedFontStackProvider, FontStackProvider, ParleyChapterAdapter};
use xy_reader_model::{
    ChapterLayout, ChapterLayoutPort, LayoutSpec, PageSpan, ReadingError,
    FONT_FAMILY_SOURCE_HAN_SERIF_CN, FONT_FAMILY_SYSTEM_DEFAULT, LEGACY_FONT_FAMILY_DEFAULT,
    LEGACY_FONT_FAMILY_SERIF,
};
use xy_text::{
    Block, ChapterDoc, ContinuousLayout, FontStack, LayoutEngine, LayoutOptions, RichText,
    DEFAULT_FONT_FAMILY,
};

const DEFAULT_FONT_DATA: &[u8] = include_bytes!("../../../../assets/fonts/XingYueTestSans.otf");
const SERIF_FONT_DATA: &[u8] = include_bytes!("../../../../assets/fonts/XingYueSerif.otf");
const SERIF_FONT_FAMILY: &str = "Noto Serif CJK SC";

/// 最近一次成功章节排版的渲染快照（Phase 5 渲染桥）。
///
/// 只保留场景、字体字节与身份指纹，不反向进入 ReaderUiState；进度仍由 `ChapterLayout` 管理。
#[derive(Clone)]
pub struct PageRenderSnapshot {
    pub chapter_title: String,
    pub scene: Arc<xy_text::LayoutResult>,
    /// 整章连续布局（Parley 主链路）；旧兼容布局为 `None`，滚动模式不可用。
    pub continuous: Option<Arc<ContinuousLayout>>,
    /// 章节块起点表与原文：滚动偏移 ↔ 正文字符偏移 / 选区文本共用。
    pub line_starts: Arc<Vec<usize>>,
    pub chapter_text: Arc<str>,
    pub primary_font: Arc<[u8]>,
    pub fallback_font: Option<Arc<[u8]>>,
    pub font_fingerprint: String,
    pub script_fingerprint: u64,
}

impl PageRenderSnapshot {
    pub fn page_count(&self) -> usize {
        self.scene.scenes.len()
    }

    pub fn page_scene(&self, page: usize) -> Option<&xy_text::PageScene> {
        self.scene.scenes.iter().find(|scene| scene.page == page)
    }

    pub fn char_count(&self) -> usize {
        self.chapter_text.chars().count()
    }

    /// 滚动模式总高度（整章连续布局）；旧兼容布局或尚无快照时返回 `None`。
    pub fn continuous_height(&self) -> Option<f32> {
        self.continuous.as_ref().map(|layout| layout.height)
    }

    /// 视口顶部可滚动上限。
    pub fn continuous_max_scroll(&self, viewport_height: f32) -> Option<f32> {
        self.continuous
            .as_ref()
            .map(|layout| layout.max_scroll(viewport_height))
    }

    /// 原文锚点（章节字符偏移）→ 滚动视口 y；用于模式切换、恢复阅读与设置/宽度重排。
    pub fn continuous_scroll_y_for_offset(
        &self,
        char_offset: usize,
        viewport_height: f32,
    ) -> Option<f32> {
        let layout = self.continuous.as_ref()?;
        layout.scroll_y_for_char_offset(char_offset, &self.line_starts, viewport_height)
    }

    /// 滚动视口 y → 视口顶部正文行的章节字符偏移。
    pub fn continuous_offset_for_scroll_y(&self, scroll_y: f32) -> Option<usize> {
        let layout = self.continuous.as_ref()?;
        Some(layout.char_offset_for_scroll_y(scroll_y, &self.line_starts, self.char_count()))
    }

    /// 按滚动偏移切片当前视口场景；不重排整章，只克隆可见行盒/图片/分隔线。
    pub fn continuous_viewport_scene(
        &self,
        scroll_y: f32,
        viewport_height: f32,
    ) -> Option<xy_text::PageScene> {
        let layout = self.continuous.as_ref()?;
        Some(layout.viewport_scene(scroll_y, viewport_height, 0))
    }

    /// 按章节字符偏移取原文子串（滚动选区跨出视口时仍取完整原文）。
    pub fn chapter_text_range(&self, start: usize, end: usize) -> String {
        let total = self.char_count();
        let start = start.min(total);
        let end = end.min(total).max(start);
        self.chapter_text
            .chars()
            .skip(start)
            .take(end - start)
            .collect()
    }
}

fn fnv_bytes(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash
}

fn legacy_script_fingerprint(spec: &LayoutSpec) -> u64 {
    let mode = match spec.script_mode {
        xy_reader_model::ScriptMode::Simplified => "simplified",
        xy_reader_model::ScriptMode::Traditional => "traditional",
    };
    fnv_bytes(
        0xcbf2_9ce4_8422_2325,
        format!("{mode}:{}:legacy", spec.script_convert).as_bytes(),
    )
}

/// 基于 `xy-text` 的章节排版适配器：进度映射输出 `ChapterLayout`，并保留最近页场景供页图渲染。
pub struct TextChapterLayout {
    engine: Mutex<LayoutEngine>,
    serif_engine: Mutex<LayoutEngine>,
    options: Mutex<LayoutOptions>,
    parley: Option<ParleyChapterAdapter>,
    last_render: Mutex<Option<PageRenderSnapshot>>,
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
            last_render: Mutex::new(None),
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

    /// 取最近一次成功排版的页面场景/字体快照；供壳层组合根渲染当前页，不进入核心状态。
    pub fn last_render_snapshot(&self) -> Option<PageRenderSnapshot> {
        self.last_render.lock().ok().and_then(|guard| guard.clone())
    }

    fn remember_render(&self, snapshot: PageRenderSnapshot) {
        if let Ok(mut guard) = self.last_render.lock() {
            *guard = Some(snapshot);
        }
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
            let output =
                parley.layout_chapter_with_scene(_chapter_title, text, _requested_offset, spec)?;
            let snapshot = PageRenderSnapshot {
                chapter_title: _chapter_title.to_string(),
                scene: output.scene.clone(),
                continuous: Some(Arc::new(output.continuous)),
                line_starts: output.line_starts.clone(),
                chapter_text: output.chapter_text.clone(),
                primary_font: output.stack.primary().bytes.clone(),
                fallback_font: output.stack.system_default().map(|face| face.bytes.clone()),
                font_fingerprint: output.stack.fingerprint_sha256(),
                script_fingerprint: output.script_fingerprint,
            };
            self.remember_render(snapshot);
            return Ok(output.chapter);
        }
        let char_count = text.chars().count();
        let options = self.effective_options(spec)?;
        let (_doc, line_starts, layout) = self.layout_inner(text, &options)?;
        let is_serif = options.font_family == SERIF_FONT_FAMILY;
        let snapshot = PageRenderSnapshot {
            chapter_title: _chapter_title.to_string(),
            scene: Arc::new(layout.clone()),
            continuous: None,
            line_starts: Arc::new(line_starts.clone()),
            chapter_text: Arc::from(text),
            primary_font: Arc::from(if is_serif {
                SERIF_FONT_DATA
            } else {
                DEFAULT_FONT_DATA
            }),
            fallback_font: None,
            font_fingerprint: if is_serif {
                "legacy:serif".to_string()
            } else {
                "legacy:default".to_string()
            },
            script_fingerprint: legacy_script_fingerprint(spec),
        };
        self.remember_render(snapshot);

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
