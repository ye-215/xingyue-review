//! 星阅（XingYue）`xy-text` 最小排版纵向切片（Phase 0 / S3）
//!
//! 管线：Block 模型 → Parley/HarfRust 整形 → 自研断行（UAX #14 基础上补中文避头尾 /
//! 标点挤压 / 两端对齐）→ 分页（标题不孤行、段末行不孤行、图片整块挪页）→
//! `PageIndex` + `PageScene`（绝对坐标字形，交给 `xy-render` 光栅化）。
//!
//! 坐标单位均为逻辑像素（CSS px），基线坐标系 y 向下。

use std::borrow::Cow;
use std::sync::Arc;

use parley::fontique::{Blob, Collection, CollectionOptions, SourceCache};
use parley::style::{FontFamily, FontFamilyName, FontWeight, LineHeight};
use parley::{FontContext, LayoutContext, PositionedLayoutItem, StyleProperty};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const DEFAULT_FONT_FAMILY: &str = "Noto Sans CJK SC";

/// 行首禁则：不能出现在行首的闭合/停顿标点
pub const NO_LINE_START: &str = "，。、；：？！）】》」』〉…—～·,.;:?!)]}%％”’";
/// 行尾禁则：不能出现在行尾的开启标点
pub const NO_LINE_END: &str = "（【《「『〈([{“‘";
const STOP_PUNCT: &str = "。，、；：？！";
const CLOSE_PUNCT: &str = "」』）》】”’";

#[derive(Debug, Error)]
pub enum LayoutError {
    #[error("font data is empty")]
    EmptyFont,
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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChapterDoc {
    pub blocks: Vec<Block>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Anchor {
    pub block_idx: usize,
    /// 块内 Unicode 标量字符偏移（非字节）
    pub char_offset: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PositionedGlyph {
    pub glyph_id: u32,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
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
}

impl LayoutResult {
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// 找到包含锚点的页；超出末尾时返回最后一页。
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

    /// 页内所有文本行的字符范围（供选区/命中测试扩展）
    pub fn page_text(&self, page: usize) -> Option<String> {
        let scene = self.scenes.iter().find(|s| s.page == page)?;
        let mut out = String::new();
        for item in &scene.items {
            if let PageItem::Line(l) = item {
                out.push_str(&l.text);
            }
        }
        Some(out)
    }

    pub fn page_index_json(&self) -> String {
        serde_json::to_string_pretty(&self.pages).unwrap_or_default()
    }
}

/// 排版引擎：持有一个不可变的 FontContext（单字体）和可复用的 LayoutContext。
pub struct LayoutEngine {
    font_cx: FontContext,
    layout_cx: LayoutContext,
}

impl LayoutEngine {
    pub fn new(font_data: &[u8]) -> Result<Self, LayoutError> {
        Self::with_family(font_data, DEFAULT_FONT_FAMILY)
    }

    pub fn with_family(font_data: &[u8], family: impl Into<String>) -> Result<Self, LayoutError> {
        if font_data.is_empty() {
            return Err(LayoutError::EmptyFont);
        }
        let mut collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: false,
        });
        collection.register_fonts(Blob::new(Arc::new(font_data.to_vec())), None);
        let _ = family.into();
        Ok(Self {
            font_cx: FontContext {
                collection,
                source_cache: SourceCache::default(),
            },
            layout_cx: LayoutContext::new(),
        })
    }

    pub fn layout(&mut self, doc: &ChapterDoc, opts: &LayoutOptions) -> LayoutResult {
        self.layout_inner(doc, opts)
            .unwrap_or_else(|e| panic!("layout failed: {e}"))
    }

    fn layout_inner(
        &mut self,
        doc: &ChapterDoc,
        opts: &LayoutOptions,
    ) -> Result<LayoutResult, LayoutError> {
        let (content_x, content_y, content_w, content_h) = opts.content_rect();
        let content_bottom = content_y + content_h;
        let mut pages: Vec<Page> = Vec::new();
        let mut cur = Page::new(0, content_y);
        let mut y = content_y;
        let mut has_content = false;

        for (block_idx, block) in doc.blocks.iter().enumerate() {
            match block {
                Block::Paragraph(rich) => {
                    let size = opts.font_size_px;
                    let shaped = self.shape(rich, size, false, opts);
                    let lines = break_paragraph(&shaped, content_w, opts, size);
                    y = place_paragraph(
                        &mut pages,
                        &mut cur,
                        &mut y,
                        &mut has_content,
                        content_y,
                        content_bottom,
                        content_x,
                        block_idx,
                        &shaped,
                        &lines,
                        opts,
                        false,
                        None,
                    );
                }
                Block::Heading { level, text } => {
                    let scale = opts.heading_scale
                        * (1.5 - 0.12 * (level.saturating_sub(1) as f32)).max(1.0);
                    let size = opts.font_size_px * scale;
                    let shaped = self.shape(text, size, true, opts);
                    let lines = break_paragraph(&shaped, content_w, opts, size);
                    // 标题不落页尾：标题总高 + 段后距 + 下一块首行高度必须能放下
                    let heading_h = lines.len() as f32 * shaped.line_height;
                    let next_h = next_block_min_height(doc, block_idx + 1, opts);
                    let spacing = if has_content {
                        opts.paragraph_spacing_em * opts.font_size_px
                    } else {
                        0.0
                    };
                    if opts.keep_heading_with_next
                        && has_content
                        && y + spacing + heading_h + next_h > content_bottom + 0.01
                    {
                        finish_page(&mut pages, &mut cur, &mut y, content_y, &mut has_content);
                    }
                    y = place_paragraph(
                        &mut pages,
                        &mut cur,
                        &mut y,
                        &mut has_content,
                        content_y,
                        content_bottom,
                        content_x,
                        block_idx,
                        &shaped,
                        &lines,
                        opts,
                        true,
                        None,
                    );
                }
                Block::Image {
                    id,
                    width_ratio,
                    height_over_width,
                } => {
                    let w = (content_w * width_ratio.clamp(0.05, 1.0)).min(content_w);
                    let h = w * height_over_width.max(0.05);
                    let spacing = if has_content {
                        opts.paragraph_spacing_em * opts.font_size_px
                    } else {
                        0.0
                    };
                    if has_content && y + spacing + h > content_bottom + 0.01 {
                        finish_page(&mut pages, &mut cur, &mut y, content_y, &mut has_content);
                    }
                    if has_content {
                        y += spacing;
                    }
                    if h > content_h {
                        // 单图高于页面：按内容区高度截断（MVP：不缩放图片内容，只保证块可放置）
                    }
                    let (x, place_y) = (content_x + (content_w - w) / 2.0, y);
                    cur.items.push(PageItem::Image(ImageBox {
                        block_idx,
                        id: id.clone(),
                        x,
                        y: place_y,
                        width: w,
                        height: h,
                    }));
                    y += h;
                    has_content = true;
                }
                Block::Divider => {
                    let spacing = if has_content {
                        opts.paragraph_spacing_em * opts.font_size_px
                    } else {
                        0.0
                    };
                    let h = 24.0;
                    if has_content && y + spacing + h > content_bottom + 0.01 {
                        finish_page(&mut pages, &mut cur, &mut y, content_y, &mut has_content);
                    }
                    if has_content {
                        y += spacing;
                    }
                    cur.items.push(PageItem::Divider(DividerBox {
                        block_idx,
                        x: content_x,
                        y: y + h / 2.0,
                        width: content_w,
                        thickness: 1.0,
                    }));
                    y += h;
                    has_content = true;
                }
            }
            let _ = block_idx;
        }
        if has_content || pages.is_empty() {
            finish_page(&mut pages, &mut cur, &mut y, content_y, &mut has_content);
        }

        // 收尾：Page 转 PageIndex + PageScene
        let mut page_indices = Vec::with_capacity(pages.len());
        let mut scenes = Vec::with_capacity(pages.len());
        for (i, p) in pages.iter_mut().enumerate() {
            p.index.page = i;
            page_indices.push(p.index.clone());
            scenes.push(PageScene {
                page: i,
                width: opts.viewport.0,
                height: opts.viewport.1,
                items: p.items.clone(),
            });
        }
        Ok(LayoutResult {
            pages: page_indices,
            scenes,
        })
    }

    fn shape(
        &mut self,
        rich: &RichText,
        font_size: f32,
        heading: bool,
        opts: &LayoutOptions,
    ) -> ShapedParagraph {
        let text = rich.text();
        let families = vec![FontFamilyName::Named(Cow::Borrowed(
            opts.font_family.as_str(),
        ))];
        let mut builder = self
            .layout_cx
            .ranged_builder(&mut self.font_cx, &text, 1.0, true);
        builder.push_default(StyleProperty::FontFamily(FontFamily::from(
            families.as_slice(),
        )));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
            opts.line_height,
        )));
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(if heading {
            700.0
        } else {
            400.0
        })));
        if opts.letter_spacing_em != 0.0 {
            builder.push_default(StyleProperty::LetterSpacing(
                opts.letter_spacing_em * font_size,
            ));
        }
        // 富文本 span 加粗
        let mut byte_off = 0usize;
        for span in &rich.spans {
            let end = byte_off + span.text.len();
            if span.style.bold {
                builder.push(
                    StyleProperty::FontWeight(FontWeight::new(700.0)),
                    byte_off..end,
                );
            }
            byte_off = end;
        }
        let mut layout = builder.build(&text);
        layout.break_all_lines(None);

        let mut clusters = Vec::new();
        let mut ascent = 0.0f32;
        let mut descent = 0.0f32;
        let mut char_cursor = 0usize;
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(run) = item {
                    let fm = run.run().font_metrics();
                    ascent = ascent.max(fm.ascent);
                    descent = descent.max(fm.descent);
                    for cluster in run.run().clusters() {
                        let range = cluster.text_range();
                        let slice = text.get(range.clone()).unwrap_or("");
                        let char_len = slice.chars().count();
                        let glyphs = cluster
                            .glyphs()
                            .map(|g| RawGlyph {
                                id: g.id,
                                x: g.x,
                                y: g.y,
                                advance: g.advance,
                            })
                            .collect::<Vec<_>>();
                        let first_char = slice.chars().next().unwrap_or('\0');
                        let last_char = slice.chars().next_back().unwrap_or('\0');
                        clusters.push(ShapedCluster {
                            text: slice.to_string(),
                            char_start: char_cursor,
                            char_end: char_cursor + char_len,
                            advance: cluster.advance(),
                            glyphs,
                            is_space: cluster.is_space_or_nbsp() || first_char.is_whitespace(),
                            first_char,
                            last_char,
                        });
                        char_cursor += char_len;
                    }
                }
            }
        }
        if ascent == 0.0 && descent == 0.0 {
            ascent = font_size * 0.88;
            descent = font_size * 0.12;
        }
        ShapedParagraph {
            clusters,
            font_size,
            ascent,
            descent,
            line_height: font_size * opts.line_height,
        }
    }
}

fn next_block_min_height(doc: &ChapterDoc, idx: usize, opts: &LayoutOptions) -> f32 {
    match doc.blocks.get(idx) {
        Some(Block::Paragraph(_)) => opts.font_size_px * opts.line_height,
        Some(Block::Heading { .. }) => opts.font_size_px * 1.4 * opts.line_height,
        Some(Block::Image {
            width_ratio,
            height_over_width,
            ..
        }) => {
            let (_, _, w, _) = opts.content_rect();
            (w * width_ratio.clamp(0.05, 1.0)) * height_over_width.max(0.05)
        }
        Some(Block::Divider) => 24.0,
        None => 0.0,
    }
}

struct Page {
    index: PageIndex,
    items: Vec<PageItem>,
}

impl Page {
    fn new(page: usize, y: f32) -> Self {
        Self {
            index: PageIndex {
                page,
                first: Anchor {
                    block_idx: 0,
                    char_offset: 0,
                },
                last: Anchor {
                    block_idx: 0,
                    char_offset: 0,
                },
                line_count: 0,
                y_start: y,
                y_end: y,
            },
            items: Vec::new(),
        }
    }
}

fn finish_page(
    pages: &mut Vec<Page>,
    cur: &mut Page,
    y: &mut f32,
    content_y: f32,
    has_content: &mut bool,
) {
    cur.index.y_end = *y;
    if cur.items.is_empty() {
        cur.index.first = Anchor {
            block_idx: 0,
            char_offset: 0,
        };
        cur.index.last = Anchor {
            block_idx: 0,
            char_offset: 0,
        };
    } else {
        // first：最早出现的文本行/图片/分隔线
        let mut first = None;
        let mut last = None;
        for item in &cur.items {
            let (b, s, e) = match item {
                // last 取“最后一个字符”的偏移（闭区间），这样下一页首字符的偏移
                // 一定大于上一页的 last，锚点查页不会在页边界产生歧义。
                PageItem::Line(l) => (
                    l.block_idx,
                    l.start_char,
                    l.end_char.saturating_sub(1).max(l.start_char),
                ),
                PageItem::Image(im) => (im.block_idx, 0, 0),
                PageItem::Divider(d) => (d.block_idx, 0, 0),
            };
            if first.is_none() {
                first = Some(Anchor {
                    block_idx: b,
                    char_offset: s,
                });
            }
            last = Some(Anchor {
                block_idx: b,
                char_offset: e,
            });
        }
        if let Some(f) = first {
            cur.index.first = f;
        }
        if let Some(l) = last {
            cur.index.last = l;
        }
    }
    pages.push(std::mem::replace(cur, Page::new(pages.len(), content_y)));
    *y = content_y;
    *has_content = false;
}

struct ShapedCluster {
    text: String,
    char_start: usize,
    char_end: usize,
    advance: f32,
    glyphs: Vec<RawGlyph>,
    is_space: bool,
    first_char: char,
    last_char: char,
}

struct RawGlyph {
    id: u32,
    x: f32,
    y: f32,
    advance: f32,
}

struct ShapedParagraph {
    clusters: Vec<ShapedCluster>,
    font_size: f32,
    ascent: f32,
    descent: f32,
    line_height: f32,
}

#[derive(Clone, Copy)]
struct LineRange {
    start: usize,
    end: usize,
}

fn can_break_between(prev: &ShapedCluster, next: &ShapedCluster, kinsoku: bool) -> bool {
    if prev.is_space || next.is_space {
        return true;
    }
    let p = prev.last_char;
    let n = next.first_char;
    // 不拆英文单词 / 数字
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '\'';
    if word(p) && word(n) {
        return false;
    }
    if word(p) && matches!(n, '.' | ',' | ':' | ';' | '!' | '?' | '%' | ')' | ']' | '}') {
        return false;
    }
    if word(n) && matches!(p, '(' | '[' | '{' | '$') {
        return false;
    }
    if kinsoku && (NO_LINE_START.contains(n) || NO_LINE_END.contains(p)) {
        return false;
    }
    true
}

fn break_paragraph(
    shaped: &ShapedParagraph,
    content_w: f32,
    opts: &LayoutOptions,
    _size: f32,
) -> Vec<LineRange> {
    let mut advances: Vec<f32> = shaped.clusters.iter().map(|c| c.advance).collect();
    if opts.punctuation_compression {
        for i in 1..shaped.clusters.len() {
            let p = shaped.clusters[i - 1].last_char;
            let c = shaped.clusters[i].first_char;
            let pair = (STOP_PUNCT.contains(p)
                && (CLOSE_PUNCT.contains(c) || STOP_PUNCT.contains(c)))
                || (CLOSE_PUNCT.contains(p) && STOP_PUNCT.contains(c));
            if pair {
                advances[i] = (advances[i] - 0.5 * shaped.font_size).max(0.0);
            }
        }
    }
    let n = shaped.clusters.len();
    let indent = opts.first_line_indent_em * shaped.font_size;
    let mut lines = Vec::new();
    let mut i = 0usize;
    let mut first_line = true;
    while i < n {
        let avail = (content_w - if first_line { indent } else { 0.0 }).max(1.0);
        let mut width = 0.0f32;
        let mut j = i;
        while j < n {
            let a = advances[j];
            if width + a > avail + 0.01 && j > i {
                break;
            }
            width += a;
            j += 1;
        }
        let mut end = j;
        if end < n {
            // 向前找合法断点
            let mut k = end;
            while k > i
                && !can_break_between(&shaped.clusters[k - 1], &shaped.clusters[k], opts.kinsoku)
            {
                k -= 1;
            }
            if k == i {
                // 强制断行：至少保留一个字符，尽量不把标点甩到行首
                k = if end > i + 1 { end - 1 } else { end };
            }
            end = k;
        }
        // 行尾空白不计入行宽（但保留在上一行末尾，避免字符锚点空心化）
        let mut line_end = end;
        while line_end > i && shaped.clusters[line_end - 1].is_space {
            line_end -= 1;
        }
        if line_end == i && end > i {
            line_end = end;
        }
        lines.push(LineRange {
            start: i,
            end: line_end,
        });
        i = end;
        while i < n && shaped.clusters[i].is_space {
            i += 1;
        }
        first_line = false;
    }
    lines
}

#[allow(clippy::too_many_arguments)]
fn place_paragraph(
    pages: &mut Vec<Page>,
    cur: &mut Page,
    y: &mut f32,
    has_content: &mut bool,
    content_y: f32,
    content_bottom: f32,
    content_x: f32,
    block_idx: usize,
    shaped: &ShapedParagraph,
    lines: &[LineRange],
    opts: &LayoutOptions,
    heading: bool,
    _unused: Option<()>,
) -> f32 {
    let (_, _, content_w, _) = opts.content_rect();
    let indent = if heading {
        0.0
    } else {
        opts.first_line_indent_em * shaped.font_size
    };
    let mut spacing = if *has_content {
        opts.paragraph_spacing_em * opts.font_size_px
    } else {
        0.0
    };
    let line_h = shaped.line_height;
    // 段末孤行：若“除了最后一行之外都能放下，唯独最后一行要落到下一页”，则整段挪到下一页
    if opts.widow_control && lines.len() >= 2 && *has_content {
        let avail_h = content_bottom - (*y + spacing);
        let total_h = lines.len() as f32 * line_h;
        let without_last = (lines.len() - 1) as f32 * line_h;
        if total_h > avail_h + 0.01 && without_last <= avail_h + 0.01 {
            finish_page(pages, cur, y, content_y, has_content);
            spacing = 0.0;
        }
    }
    if *has_content || spacing > 0.0 {
        *y += spacing;
    }
    let last_line_idx = lines.len().saturating_sub(1);
    for (line_idx, lr) in lines.iter().enumerate() {
        if *y + line_h > content_bottom + 0.01 {
            finish_page(pages, cur, y, content_y, has_content);
        }
        let is_first_line = line_idx == 0;
        let x_off = content_x + if is_first_line { indent } else { 0.0 };
        // 计算自然行宽
        let mut natural = 0.0f32;
        for ci in lr.start..lr.end {
            let mut adv = shaped.clusters[ci].advance;
            if opts.punctuation_compression && ci > 0 {
                let p = shaped.clusters[ci - 1].last_char;
                let c = shaped.clusters[ci].first_char;
                let pair = (STOP_PUNCT.contains(p)
                    && (CLOSE_PUNCT.contains(c) || STOP_PUNCT.contains(c)))
                    || (CLOSE_PUNCT.contains(p) && STOP_PUNCT.contains(c));
                if pair {
                    adv = (adv - 0.5 * shaped.font_size).max(0.0);
                }
            }
            natural += adv;
        }
        let is_last_line = line_idx == last_line_idx;
        let avail = content_w - if is_first_line { indent } else { 0.0 };
        let (mut extra, mut justify) = (0.0f32, false);
        if opts.alignment == TextAlign::Justify && !is_last_line && lr.end > lr.start + 1 {
            let gaps = (lr.end - lr.start - 1) as f32;
            if gaps > 0.0 && natural < avail {
                extra = (avail - natural) / gaps;
                justify = true;
            }
        }
        let baseline =
            *y + (line_h - (shaped.ascent + shaped.descent)).max(0.0) / 2.0 + shaped.ascent;
        let mut glyphs = Vec::new();
        let mut pen_x = x_off;
        let mut text = String::new();
        for ci in lr.start..lr.end {
            let c = &shaped.clusters[ci];
            text.push_str(&c.text);
            let mut adv = c.advance;
            if opts.punctuation_compression && ci > 0 {
                let p = shaped.clusters[ci - 1].last_char;
                let ch = c.first_char;
                let pair = (STOP_PUNCT.contains(p)
                    && (CLOSE_PUNCT.contains(ch) || STOP_PUNCT.contains(ch)))
                    || (CLOSE_PUNCT.contains(p) && STOP_PUNCT.contains(ch));
                if pair {
                    adv = (adv - 0.5 * shaped.font_size).max(0.0);
                }
            }
            // 集群内字形：Parley 的 cluster.glyphs() 的 x 为相对集群起点（首个字形为 0）
            let mut gx = pen_x;
            for g in &c.glyphs {
                glyphs.push(PositionedGlyph {
                    glyph_id: g.id,
                    x: gx + g.x,
                    y: baseline + g.y,
                    advance: g.advance,
                });
                gx += g.advance;
            }
            pen_x += adv + if justify { extra } else { 0.0 };
        }
        let line_width = (pen_x - x_off) - if justify { extra } else { 0.0 };
        let start_char = shaped
            .clusters
            .get(lr.start)
            .map(|c| c.char_start)
            .unwrap_or(0);
        let end_char = shaped
            .clusters
            .get(lr.end.saturating_sub(1))
            .map(|c| c.char_end)
            .unwrap_or(start_char);
        cur.index.line_count += 1;
        cur.items.push(PageItem::Line(TextLine {
            block_idx,
            line_idx,
            x: x_off,
            y: *y,
            width: line_width,
            height: line_h,
            baseline,
            start_char,
            end_char,
            text,
            font_size: shaped.font_size,
            glyphs,
        }));
        *y += line_h;
        *has_content = true;
    }
    *y
}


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
        h.update(format!(
            "P{}|{}:{}|{}:{}|L{}\n",
            p.page, p.first.block_idx, p.first.char_offset, p.last.block_idx, p.last.char_offset, p.line_count
        ).as_bytes());
    }
    for scene in &res.scenes {
        for item in &scene.items {
            if let PageItem::Line(line) = item {
                h.update(format!(
                    "L{}|{}|{}:{}|{}:{}\n",
                    scene.page, line.block_idx, line.start_char, line.end_char, line.line_idx, line.text
                ).as_bytes());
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
