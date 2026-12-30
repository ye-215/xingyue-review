//! 星阅 `xy-reader-text` 文本与排版层：Block → Parley 整形/断行 → 分页/`PageScene`/连续布局，坐标单位为逻辑像素（CSS px），基线 y 向下。
use serde::{Deserialize, Serialize};
use thiserror::Error;

mod fonts;
mod geometry_cache;
mod layout_cache;
mod parley_adapter;
mod parley_continuous;
mod parley_contract;
mod parley_images;
mod parley_layout;
mod parley_line;
mod parley_pages;
mod parley_punct;
mod parley_scene;
mod parley_title;
mod text_layout;

pub use fonts::{
    font_sha256, inspect_font, sha256_hex, FontError, FontFace, FontFingerprint, FontMetadata,
    FontSource, FontStack, BUILTIN_LXGW_WENKAI_GB, BUILTIN_LXGW_WENKAI_GB_SCREEN,
    BUILTIN_SOURCE_HAN_SERIF_CN, PRIMARY_FAMILY_ALIAS, SYSTEM_DEFAULT_FONT_ID,
};
pub use geometry_cache::*;
pub use layout_cache::{layout_cache_key, layout_cache_key_sha256, LayoutCacheKey};
pub use parley_adapter::{FixedFontStackProvider, FontStackProvider, ParleyChapterAdapter};
pub use parley_continuous::{ContinuousLayout, ContinuousLineRef};
pub use parley_contract::{layout_chapter_parley, ScriptIdentity, PARLEY_PIPELINE_VERSION};
pub use parley_layout::ParleyLayoutEngine;
pub use text_layout::{PageRenderSnapshot, TextChapterLayout};

pub const DEFAULT_FONT_FAMILY: &str = "Noto Sans CJK SC";

/// 行首/行尾禁则（闭合/开启标点）。
pub const NO_LINE_START: &str = "，。、；：？！）】》」』〉…—～·,.;:?!)]}%％”’";
pub const NO_LINE_END: &str = "（【《「『〈([{“‘";
const STOP_PUNCT: &str = "。，、；：？！";
const CLOSE_PUNCT: &str = "」』）》】”’";

#[derive(Debug, Error)]
pub enum LayoutError {
    #[error("font data is empty")]
    EmptyFont,
    #[error("invalid layout options: {0}")]
    InvalidOptions(String),
    #[error("layout failed: {0}")]
    Internal(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EdgeInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeInsets {
    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    #[default]
    Left,
    Justify,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutOptions {
    /// 视口宽高（逻辑像素）
    pub viewport: (f32, f32),
    pub margins: EdgeInsets,
    pub font_family: String,
    pub font_size_px: f32,
    /// 行高倍数（相对字号）
    pub line_height: f32,
    pub paragraph_spacing_em: f32,
    pub first_line_indent_em: f32,
    pub alignment: TextAlign,
    pub letter_spacing_em: f32,
    /// 标题块最后一行行盒底边到正文首行行盒顶边的间距（按正文字号计，1.0–2.0em）
    pub heading_gap_em: f32,
    pub columns: u8,
    pub kinsoku: bool,
    pub punctuation_compression: bool,
    /// 段末行孤行控制（最后一行不单独落到页首）
    pub widow_control: bool,
    /// 标题不落页尾（至少与下一块首行同页）
    pub keep_heading_with_next: bool,
    pub heading_scale: f32,
}

impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            viewport: (1080.0, 2400.0),
            margins: EdgeInsets {
                top: 120.0,
                right: 90.0,
                bottom: 150.0,
                left: 90.0,
            },
            font_family: DEFAULT_FONT_FAMILY.to_string(),
            font_size_px: 44.0,
            line_height: 1.75,
            paragraph_spacing_em: 0.8,
            first_line_indent_em: 2.0,
            alignment: TextAlign::Justify,
            letter_spacing_em: 0.0,
            heading_gap_em: 1.5,
            columns: 1,
            kinsoku: true,
            punctuation_compression: true,
            widow_control: true,
            keep_heading_with_next: true,
            heading_scale: 1.0,
        }
    }
}

impl LayoutOptions {
    pub fn content_rect(&self) -> (f32, f32, f32, f32) {
        let x = self.margins.left;
        let y = self.margins.top;
        let w = (self.viewport.0 - self.margins.left - self.margins.right).max(1.0);
        let h = (self.viewport.1 - self.margins.top - self.margins.bottom).max(1.0);
        (x, y, w, h)
    }

    /// 基本设置：页面逻辑尺寸（双端按同一 CSS px 口径）。
    pub fn with_viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = (width, height);
        self
    }

    pub fn with_margins(mut self, margins: EdgeInsets) -> Self {
        self.margins = margins;
        self
    }

    /// 基本设置：正文字号（逻辑像素）。标题字号按 `heading_scale` 与级别推导。
    pub fn with_font_size(mut self, px: f32) -> Self {
        self.font_size_px = px;
        self
    }

    /// 基本设置：行高倍数（相对字号）。
    pub fn with_line_height(mut self, multiplier: f32) -> Self {
        self.line_height = multiplier;
        self
    }

    /// 基本设置：字体族逻辑 ID，由调用方通过 `FontStackProvider` 解析为受限字体栈。
    pub fn with_font_family(mut self, family: impl Into<String>) -> Self {
        self.font_family = family.into();
        self
    }

    pub fn with_alignment(mut self, alignment: TextAlign) -> Self {
        self.alignment = alignment;
        self
    }

    /// 标题块与正文首段之间的间距（em，按正文字号计）。
    pub fn with_heading_gap(mut self, em: f32) -> Self {
        self.heading_gap_em = em;
        self
    }

    /// 校验版面参数；服务层应在布局前调用，避免非法值产生退化布局或 panic。
    pub fn validate(&self) -> Result<(), LayoutError> {
        let finite = |v: f32| v.is_finite();
        if !finite(self.viewport.0)
            || !finite(self.viewport.1)
            || self.viewport.0 <= 0.0
            || self.viewport.1 <= 0.0
        {
            return Err(LayoutError::InvalidOptions(format!(
                "viewport 必须为正有限值，实际 {:?}",
                self.viewport
            )));
        }
        let m = self.margins;
        if ![m.top, m.right, m.bottom, m.left]
            .iter()
            .all(|v| finite(*v) && *v >= 0.0)
        {
            return Err(LayoutError::InvalidOptions(format!(
                "margins 必须为非负有限值，实际 {m:?}"
            )));
        }
        if self.viewport.0 - m.left - m.right <= 0.0 || self.viewport.1 - m.top - m.bottom <= 0.0 {
            return Err(LayoutError::InvalidOptions(
                "viewport 减去边距后内容区必须大于 0".to_string(),
            ));
        }
        if !finite(self.font_size_px) || self.font_size_px <= 0.0 {
            return Err(LayoutError::InvalidOptions(format!(
                "font_size_px 必须为正有限值，实际 {}",
                self.font_size_px
            )));
        }
        if !finite(self.line_height) || self.line_height <= 0.0 {
            return Err(LayoutError::InvalidOptions(format!(
                "line_height 必须为正有限值，实际 {}",
                self.line_height
            )));
        }
        if !finite(self.paragraph_spacing_em) || self.paragraph_spacing_em < 0.0 {
            return Err(LayoutError::InvalidOptions(format!(
                "paragraph_spacing_em 必须为非负有限值，实际 {}",
                self.paragraph_spacing_em
            )));
        }
        if !finite(self.first_line_indent_em) || self.first_line_indent_em < 0.0 {
            return Err(LayoutError::InvalidOptions(format!(
                "first_line_indent_em 必须为非负有限值，实际 {}",
                self.first_line_indent_em
            )));
        }
        if !finite(self.letter_spacing_em) || !(0.0..=0.5).contains(&self.letter_spacing_em) {
            return Err(LayoutError::InvalidOptions(format!(
                "letter_spacing_em 必须在 0.0–0.5em 内且为有限值，实际 {}",
                self.letter_spacing_em
            )));
        }
        if !finite(self.heading_gap_em) || !(1.0..=2.0).contains(&self.heading_gap_em) {
            return Err(LayoutError::InvalidOptions(format!(
                "heading_gap_em 必须在 1.0–2.0em 内且为有限值，实际 {}",
                self.heading_gap_em
            )));
        }
        if !finite(self.heading_scale) || self.heading_scale <= 0.0 {
            return Err(LayoutError::InvalidOptions(format!(
                "heading_scale 必须为正有限值，实际 {}",
                self.heading_scale
            )));
        }
        if self.columns != 1 {
            return Err(LayoutError::InvalidOptions(format!(
                "暂仅支持单栏（columns=1），实际 {}",
                self.columns
            )));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpanStyle {
    pub bold: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Span {
    pub text: String,
    #[serde(default)]
    pub style: SpanStyle,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RichText {
    pub spans: Vec<Span>,
}

impl RichText {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            spans: vec![Span {
                text: text.into(),
                style: SpanStyle::default(),
            }],
        }
    }

    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }

    /// 块内字符数（Unicode 标量，非 UTF-8 字节），与锚点偏移口径一致。
    pub fn char_len(&self) -> usize {
        self.spans.iter().map(|s| s.text.chars().count()).sum()
    }
}

impl From<&str> for RichText {
    fn from(s: &str) -> Self {
        Self::plain(s)
    }
}

impl From<String> for RichText {
    fn from(s: String) -> Self {
        Self::plain(s)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Block {
    Paragraph(RichText),
    Heading {
        level: u8,
        text: RichText,
    },
    /// 图片占位：宽 = 内容宽 * width_ratio，高 = 宽 * height_over_width
    Image {
        id: String,
        width_ratio: f32,
        height_over_width: f32,
    },
    Divider,
}

impl Block {
    /// 文本块的富文本内容；图片/分隔线返回 `None`。
    pub fn text(&self) -> Option<&RichText> {
        match self {
            Block::Paragraph(text) => Some(text),
            Block::Heading { text, .. } => Some(text),
            Block::Image { .. } | Block::Divider => None,
        }
    }

    /// 块内字符数（非文本块为 0）。
    pub fn char_len(&self) -> usize {
        self.text().map(RichText::char_len).unwrap_or(0)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChapterDoc {
    pub blocks: Vec<Block>,
}

impl ChapterDoc {
    /// 章节可定位文本的总字符数（仅文本块，按块顺序拼接；非文本块贡献 0）。
    pub fn char_len(&self) -> usize {
        self.blocks.iter().map(Block::char_len).sum()
    }

    /// 仅文本块拼接后的纯文本（用于章节字符偏移投影，不插入块间分隔符）。
    pub fn plain_text(&self) -> String {
        let mut out = String::new();
        for block in &self.blocks {
            if let Some(text) = block.text() {
                out.push_str(&text.text());
            }
        }
        out
    }

    /// 章节级字符偏移 → 排版块锚点。
    ///
    /// - 偏移夹到 `[0, char_len()]`；
    /// - 恰好落在文本块边界时归属下一个文本块起点（跳过中间的图片/分隔线/空块）；
    /// - 等于章节长度时返回最后一个文本块的块末偏移；无文本块返回 `(0, 0)`。
    pub fn anchor_for_char_offset(&self, char_offset: usize) -> Anchor {
        let total = self.char_len();
        let off = char_offset.min(total);
        let mut acc = 0usize;
        let mut last_text: Option<(usize, usize)> = None;
        for (block_idx, block) in self.blocks.iter().enumerate() {
            let len = block.char_len();
            if len == 0 {
                continue;
            }
            last_text = Some((block_idx, len));
            if off < acc + len {
                return Anchor {
                    block_idx,
                    char_offset: off - acc,
                };
            }
            acc += len;
        }
        match last_text {
            Some((block_idx, len)) => Anchor {
                block_idx,
                char_offset: len,
            },
            None => Anchor::new(0, 0),
        }
    }

    /// 排版块锚点 → 章节级字符偏移（块内偏移夹到块文本长度；越界块返回 `None`）。
    pub fn char_offset_for_anchor(&self, anchor: Anchor) -> Option<usize> {
        if self.blocks.is_empty() {
            return (anchor == Anchor::new(0, 0)).then_some(0);
        }
        if anchor.block_idx >= self.blocks.len() {
            return None;
        }
        let mut acc = 0usize;
        for (idx, block) in self.blocks.iter().enumerate() {
            if idx == anchor.block_idx {
                let local = anchor.char_offset.min(block.char_len());
                return Some(acc + local);
            }
            acc += block.char_len();
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Anchor {
    pub block_idx: usize,
    /// 块内 Unicode 标量字符偏移（非字节）
    pub char_offset: usize,
}

impl Anchor {
    pub const fn new(block_idx: usize, char_offset: usize) -> Self {
        Self {
            block_idx,
            char_offset,
        }
    }
}

/// 行级定位结果（锚点恢复/命中测试使用；坐标为页面逻辑像素）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LineLocation {
    pub page: usize,
    pub block_idx: usize,
    pub line_idx: usize,
    /// 行内字符半开区间 `[start_char, end_char)`（块内偏移）
    pub start_char: usize,
    pub end_char: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub baseline: f32,
}

impl LineLocation {
    fn from_line(page: usize, line: &TextLine) -> Self {
        Self {
            page,
            block_idx: line.block_idx,
            line_idx: line.line_idx,
            start_char: line.start_char,
            end_char: line.end_char,
            x: line.x,
            y: line.y,
            width: line.width,
            height: line.height,
            baseline: line.baseline,
        }
    }

    pub fn line_anchor(&self) -> Anchor {
        Anchor::new(self.block_idx, self.start_char)
    }
}

/// 锚点定位结果：同时给出章节级字符偏移、块锚点、页码与所在行。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnchorLocation {
    /// 章节级字符偏移（可由 `ChapterDoc::char_offset_for_anchor` 往返）
    pub chapter_char_offset: usize,
    /// 块内锚点（保持调用方语义；块末偏移按块内最后一个字符定位页面）
    pub anchor: Anchor,
    pub page: usize,
    /// 锚点所在文本行；非文本块或空页为 `None`
    pub line: Option<LineLocation>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PositionedGlyph {
    pub glyph_id: u32,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
    /// 字形实际使用的字体槽位：0=主字体，1=系统默认回退，2=异常字体（诊断）。
    /// 旧场景反序列化缺省为 0；为 0 时不写入 JSON，保持既有快照兼容。
    #[serde(default, skip_serializing_if = "is_zero_font_slot")]
    pub font_slot: u16,
}

pub(crate) fn is_zero_font_slot(slot: &u16) -> bool {
    *slot == 0
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TextLine {
    pub block_idx: usize,
    pub line_idx: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub baseline: f32,
    pub start_char: usize,
    pub end_char: usize,
    pub text: String,
    pub font_size: f32,
    pub glyphs: Vec<PositionedGlyph>,
    /// 是否为排版输入合成的章首标题（不占正文字符偏移，不参与选区/复制/查词）。
    #[serde(default)]
    pub synthetic: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImageBox {
    pub block_idx: usize,
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DividerBox {
    pub block_idx: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub thickness: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PageItem {
    Line(TextLine),
    Image(ImageBox),
    Divider(DividerBox),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PageIndex {
    pub page: usize,
    pub first: Anchor,
    pub last: Anchor,
    pub line_count: usize,
    pub y_start: f32,
    pub y_end: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PageScene {
    pub page: usize,
    pub width: f32,
    pub height: f32,
    pub items: Vec<PageItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LayoutResult {
    pub pages: Vec<PageIndex>,
    pub scenes: Vec<PageScene>,
    /// 本结果实际解析到的字体（族/face/SHA-256/字重样式）。
    #[serde(default)]
    pub resolved_fonts: Vec<FontFingerprint>,
    /// 有序回退链指纹（选中字体 → 系统默认字体）。
    #[serde(default)]
    pub fallback_chain: Vec<FontFingerprint>,
    /// 缺字（glyph id 0）总数（诊断用）。
    #[serde(default)]
    pub missing_glyphs: usize,
}

impl LayoutResult {
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// 找到包含锚点的页；超出末尾时返回最后一页。
    ///
    /// 低层规则与 XY-SPEC-002 §7 一致：返回首个 `anchor <= page.last` 的页。
    /// 块末/章末等边界锚点需要归一化时请使用 [`LayoutResult::locate_anchor`] 或
    /// [`LayoutResult::locate_char_offset`]。
    pub fn page_for_anchor(&self, anchor: Anchor) -> Option<usize> {
        if self.pages.is_empty() {
            return None;
        }
        self.pages
            .iter()
            .find(|p| anchor <= p.last)
            .map(|p| p.page)
            .or_else(|| self.pages.last().map(|p| p.page))
    }

    /// 按章节级字符偏移恢复阅读位置（0-based；允许等于 `doc.char_len()` 表示章末）。
    ///
    /// 普通偏移映射到包含该字符的页与行；章末偏移落到最后一页（若末页有文本则附最后一行）。
    /// 空文档/无文本块返回第 1 页且 `line=None`。
    pub fn locate_char_offset(
        &self,
        doc: &ChapterDoc,
        char_offset: usize,
    ) -> Option<AnchorLocation> {
        let first_page = self.pages.first()?.page;
        let total = doc.char_len();
        if total == 0 {
            return Some(AnchorLocation {
                chapter_char_offset: 0,
                anchor: Anchor::new(0, 0),
                page: first_page,
                line: None,
            });
        }
        if char_offset >= total {
            let page = self.pages.last()?.page;
            let line = self.last_text_line_on_page(page);
            return Some(AnchorLocation {
                chapter_char_offset: total,
                anchor: doc.anchor_for_char_offset(total),
                page,
                line,
            });
        }
        let anchor = doc.anchor_for_char_offset(char_offset);
        let page = self.page_for_anchor(anchor)?;
        let line = self
            .line_in_page(page, anchor.block_idx, Some(anchor.char_offset))
            .or_else(|| self.line_anywhere(anchor.block_idx, Some(anchor.char_offset)));
        Some(AnchorLocation {
            chapter_char_offset: char_offset,
            anchor,
            page,
            line,
        })
    }

    /// 按块锚点恢复阅读位置；块下标越界返回 `None`，块内偏移夹到块文本长度。
    ///
    /// 块末偏移（`char_offset == block.char_len()`）按该块最后一个字符定位页面；
    /// 若块是全文最后一个文本块，则与章末一致落到最后一页。
    pub fn locate_anchor(&self, doc: &ChapterDoc, anchor: Anchor) -> Option<AnchorLocation> {
        let first_page = self.pages.first()?.page;
        if doc.blocks.is_empty() {
            return (anchor == Anchor::new(0, 0)).then_some(AnchorLocation {
                chapter_char_offset: 0,
                anchor: Anchor::new(0, 0),
                page: first_page,
                line: None,
            });
        }
        let block = doc.blocks.get(anchor.block_idx)?;
        let block_len = block.char_len();
        let local = anchor.char_offset.min(block_len);
        let clamped = Anchor::new(anchor.block_idx, local);
        let chapter_off = doc.char_offset_for_anchor(clamped)?;
        let total = doc.char_len();
        if total > 0 && block_len > 0 && local >= block_len && chapter_off >= total {
            let page = self.pages.last()?.page;
            return Some(AnchorLocation {
                chapter_char_offset: total,
                anchor: clamped,
                page,
                line: self.last_text_line_on_page(page),
            });
        }
        let lookup = if block_len > 0 && local >= block_len {
            block_len - 1
        } else {
            local
        };
        let lookup_anchor = Anchor::new(anchor.block_idx, lookup);
        let page = self.page_for_anchor(lookup_anchor)?;
        let line = self
            .line_in_page(page, anchor.block_idx, Some(lookup))
            .or_else(|| self.line_anywhere(anchor.block_idx, Some(lookup)));
        Some(AnchorLocation {
            chapter_char_offset: chapter_off,
            anchor: clamped,
            page,
            line,
        })
    }

    fn line_in_page(
        &self,
        page: usize,
        block_idx: usize,
        char_offset: Option<usize>,
    ) -> Option<LineLocation> {
        let scene = self.scenes.iter().find(|s| s.page == page)?;
        let mut last = None;
        for item in &scene.items {
            if let PageItem::Line(line) = item {
                if line.synthetic || line.block_idx != block_idx {
                    continue;
                }
                if let Some(off) = char_offset {
                    if line.start_char <= off && off < line.end_char {
                        return Some(LineLocation::from_line(page, line));
                    }
                }
                last = Some(LineLocation::from_line(page, line));
            }
        }
        last
    }

    fn line_anywhere(&self, block_idx: usize, char_offset: Option<usize>) -> Option<LineLocation> {
        let mut last = None;
        for scene in &self.scenes {
            for item in &scene.items {
                if let PageItem::Line(line) = item {
                    if line.synthetic || line.block_idx != block_idx {
                        continue;
                    }
                    if let Some(off) = char_offset {
                        if line.start_char <= off && off < line.end_char {
                            return Some(LineLocation::from_line(scene.page, line));
                        }
                    }
                    last = Some(LineLocation::from_line(scene.page, line));
                }
            }
        }
        last
    }

    fn last_text_line_on_page(&self, page: usize) -> Option<LineLocation> {
        let scene = self.scenes.iter().find(|s| s.page == page)?;
        scene.items.iter().rev().find_map(|item| match item {
            PageItem::Line(line) if !line.synthetic => Some(LineLocation::from_line(page, line)),
            _ => None,
        })
    }

    /// 页内所有文本行的字符范围（供选区/命中测试扩展）
    pub fn page_text(&self, page: usize) -> Option<String> {
        let scene = self.scenes.iter().find(|s| s.page == page)?;
        let mut out = String::new();
        for item in &scene.items {
            if let PageItem::Line(l) = item {
                if !l.synthetic {
                    out.push_str(&l.text);
                }
            }
        }
        Some(out)
    }

    pub fn page_index_json(&self) -> String {
        serde_json::to_string_pretty(&self.pages).unwrap_or_default()
    }
}

/// 排版引擎：持有一个不可变的 FontContext（单字体）和可复用的 LayoutContext。
/// Phase 0 真机统一验收用的样例文档（与 `spikes/s3-render` 曾用的 sample_doc 一致）。
pub fn phase0_sample_doc() -> ChapterDoc {
    let mut blocks = vec![Block::Heading {
        level: 1,
        text: RichText::plain("第一章 星阅排版验证"),
    }];
    let paragraphs = [
        "星阅是一款兼容 Legado 生态的跨平台阅读软件。本段用于验证中文断行、首行缩进、标点挤压与两端对齐。“避头尾”规则要求行首不能出现句号、逗号等停顿标点，行尾不能出现前引号或前括号。",
        "第二段继续测试：数字 3.14159 与英文 XingYue Reader 不应被拆开；连续标点（如“。”）应当可以压缩。在较长段落中，排版引擎需要把剩余宽度均匀分配到行内字间，保持左右边缘整齐。",
        "标题、图片、分隔线、页码都与 Block 模型一一对应。每一行都会记录字符区间，供后续进度锚点、划词与笔记定位使用。",
        "当一段文字接近页面底部时，引擎必须避免标题单独留在页尾，也要避免段落的最后一行孤零零落到下一页。若整段放不下，宁可把整段挪到下一页，也不留下孤行。",
        "这一页之后的图片与分隔线用于验证非文本块的分页行为：图片整块移动，若本页剩余空间不足则另起一页，不会从中间截断。",
        "最后一段用来填满页面。中文排版里，两端对齐会拉伸字与字之间的空隙，而不是拉伸标点内部的空白；句号、逗号与前引号之间的挤压可以腾出半字宽度，让行尾更稳定。",
        "再补一些测试文本以便触发第二页。星阅的排版管线分为归一化、样式、字体回退、整形、断行与分页六段；本切片实现的是其中最小但可验证的闭环。",
        "同一段文字在不同平台上必须得到完全一致的断行点与每页字符区间，因此行宽、字距、缩进和避头尾规则都要以确定性的浮点预算固定下来。",
        "这一段继续延长，确保示例文档至少跨两页，方便肉眼检查分页锚点与页首页尾的标点。",
    ];
    for p in paragraphs {
        blocks.push(Block::Paragraph(RichText::plain(p)));
    }
    blocks.push(Block::Divider);
    blocks.push(Block::Image {
        id: "cover-placeholder".into(),
        width_ratio: 0.8,
        height_over_width: 0.5,
    });
    blocks.push(Block::Paragraph(RichText::plain(
        "图片之后应当继续正常排版。",
    )));
    ChapterDoc { blocks }
}

/// 性能基准用长文（3000 字 / 20 万字等）。
pub fn long_doc(chars: usize) -> ChapterDoc {
    let base = "星阅排版引擎最小纵向切片用于验证中文断行首行缩进标点挤压两端对齐避头尾规则与分页锚点映射。";
    let unit: String = base.chars().cycle().take(100).collect();
    let n = chars.div_ceil(100);
    let mut blocks = Vec::with_capacity(n + 1);
    blocks.push(Block::Heading {
        level: 1,
        text: RichText::plain("性能基准：三千字"),
    });
    for i in 0..n {
        blocks.push(Block::Paragraph(RichText::plain(format!(
            "{}{}",
            i % 97,
            unit
        ))));
    }
    ChapterDoc { blocks }
}

/// 跨端一致性指纹（S3-E）：对每页字符区间与每一行的字符范围/文本做 SHA-256。
/// 不含平台有关的像素/字形指标，专门验证 Windows/Android/Linux 的断行点与分页一致。
pub fn layout_fingerprint_sha256(res: &LayoutResult) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for p in &res.pages {
        h.update(
            format!(
                "P{}|{}:{}|{}:{}|L{}\n",
                p.page,
                p.first.block_idx,
                p.first.char_offset,
                p.last.block_idx,
                p.last.char_offset,
                p.line_count
            )
            .as_bytes(),
        );
    }
    for scene in &res.scenes {
        for item in &scene.items {
            if let PageItem::Line(line) = item {
                h.update(
                    format!(
                        "L{}|{}|{}:{}|{}:{}\n",
                        scene.page,
                        line.block_idx,
                        line.start_char,
                        line.end_char,
                        line.line_idx,
                        line.text
                    )
                    .as_bytes(),
                );
            }
        }
    }
    let digest = h.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// 简单工厂：给测试和示例用
pub fn sample_chapter() -> ChapterDoc {
    ChapterDoc {
        blocks: vec![
            Block::Heading { level: 1, text: RichText::plain("第一章 星阅排版验证") },
            Block::Paragraph(RichText::plain(
                "星阅是一款兼容 Legado 生态的跨平台阅读软件。本段用于验证中文断行、首行缩进、标点挤压与两端对齐。\
                 “避头尾”规则要求行首不能出现句号、逗号等停顿标点，行尾不能出现前引号或前括号。",
            )),
            Block::Paragraph(RichText::plain(
                "第二段继续测试：数字 3.14159 与英文 XingYue Reader 不应被拆开；连续标点（如“。”）应当可以压缩。\
                 在较长段落中，排版引擎需要把剩余宽度均匀分配到行内字间，保持左右边缘整齐。",
            )),
            Block::Divider,
            Block::Image { id: "cover-placeholder".into(), width_ratio: 0.8, height_over_width: 0.5 },
            Block::Paragraph(RichText::plain("图片之后应当继续正常排版。")),
        ],
    }
}
