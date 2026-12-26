//! Parley 连续布局（XY-PLAN-015 Phase 7 滚动模式）。
//!
//! 与分页共用 `ParleyLayoutEngine::shape_rich`、章首标题块、段距/缩进/对齐与
//! 中文薄规则；唯一差异是不按视口高度切页，而是按正文栏宽输出整章绝对坐标。
//! 视口渲染只从这里切片，不重排整章，也不另写排版引擎。

use crate::fonts::FontFingerprint;
use crate::parley_layout::ParleyLayoutEngine;
use crate::parley_line::{LineRole, ShapedParagraph};
use crate::parley_title::{heading_font_size, plan_chapter_title};
use crate::{
    Block, ChapterDoc, DividerBox, ImageBox, LayoutError, LayoutOptions, PageItem, PageScene,
    RichText, TextLine,
};

/// 整章连续排版结果：坐标原点为正文页顶部（含上边距），`height` 为总高度。
#[derive(Clone, Debug)]
pub struct ContinuousLayout {
    pub width: f32,
    pub height: f32,
    /// 内容区顶边（`margins.top`），用于滚动偏移与原文锚点换算。
    pub content_top: f32,
    /// 内容区底边（最后一个块之后的绝对 y，不含下边距）。
    pub content_bottom: f32,
    pub items: Vec<PageItem>,
    pub resolved_fonts: Vec<FontFingerprint>,
    pub fallback_chain: Vec<FontFingerprint>,
    pub missing_glyphs: usize,
    /// 整章布局指纹（来自最终行盒/字形坐标）；供视口瓦片缓存键使用。
    pub fingerprint: u64,
}

/// 连续布局中的一条正文文本行（跳过合成标题）。
#[derive(Clone, Debug)]
pub struct ContinuousLineRef<'a> {
    pub line: &'a TextLine,
    /// 该行在视口中的可见 y 坐标（已按滚动偏移换算）。
    pub viewport_y: f32,
}

/// 行盒与视口边界比较的容差：对齐到行顶时，上一行底边可能因浮点误差与视口顶
/// 相差 1e-4 级小数；切片与偏移回读统一用该容差，避免把不可见的亚像素边缘算入视口。
const VIEWPORT_EDGE_EPS: f32 = 0.01;

impl ContinuousLayout {
    /// 可滚动上限：总高度减去视口高度，短章为 0。
    pub fn max_scroll(&self, viewport_height: f32) -> f32 {
        (self.height - viewport_height.max(1.0)).max(0.0)
    }

    /// 取 `[scroll_y, scroll_y + viewport_height)` 可见场景，坐标转换为视口内坐标。
    ///
    /// 仅克隆与视口相交的行盒/图片/分隔线；越界行不会进入渲染场景，保证滚动时
    /// 不需要重排整章，也不会把整章都送进光栅器。
    pub fn viewport_scene(&self, scroll_y: f32, viewport_height: f32, page: usize) -> PageScene {
        let top = scroll_y.max(0.0);
        let bottom = top + viewport_height.max(1.0);
        let mut items = Vec::new();
        for item in &self.items {
            match item {
                PageItem::Line(line) => {
                    let y0 = line.y;
                    let y1 = line.y + line.height;
                    if y1 <= top + VIEWPORT_EDGE_EPS || y0 >= bottom - VIEWPORT_EDGE_EPS {
                        continue;
                    }
                    let mut shifted = line.clone();
                    shifted.y = y0 - top;
                    shifted.baseline = line.baseline - top;
                    for glyph in &mut shifted.glyphs {
                        glyph.y = (glyph.y - top).max(-64.0);
                    }
                    items.push(PageItem::Line(shifted));
                }
                PageItem::Image(image) => {
                    let y0 = image.y;
                    let y1 = image.y + image.height;
                    if y1 <= top + VIEWPORT_EDGE_EPS || y0 >= bottom - VIEWPORT_EDGE_EPS {
                        continue;
                    }
                    let mut shifted = image.clone();
                    shifted.y = y0 - top;
                    items.push(PageItem::Image(shifted));
                }
                PageItem::Divider(divider) => {
                    if divider.y < top - 2.0 || divider.y > bottom + 2.0 {
                        continue;
                    }
                    let mut shifted = divider.clone();
                    shifted.y = divider.y - top;
                    items.push(PageItem::Divider(shifted));
                }
            }
        }
        PageScene {
            page,
            width: self.width,
            height: viewport_height.max(1.0),
            items,
        }
    }

    /// 取一个连续布局瓦片（`top = tile_index * tile_height`），供分块渲染缓存。
    pub fn tile_scene(&self, tile_index: usize, tile_height: f32) -> PageScene {
        let tile_height = tile_height.max(1.0);
        self.viewport_scene(tile_index as f32 * tile_height, tile_height, tile_index)
    }

    /// 定位到指定章节字符偏移对应的连续布局 y（将该行顶部对齐视口顶边）。
    ///
    /// `line_starts` 由 store 的章节块起点表提供；合成标题不参与定位。找不到行时
    /// 回退到内容区顶边（空章）或文档底部（偏移位于章末之后）。
    pub fn scroll_y_for_char_offset(
        &self,
        char_offset: usize,
        line_starts: &[usize],
        viewport_height: f32,
    ) -> Option<f32> {
        // 章首偏移 0 必须显示顶部（含合成目录标题），不能被第一行正文顶边截掉标题。
        if char_offset == 0 {
            return Some(0.0);
        }
        let mut located = None;
        for item in &self.items {
            let PageItem::Line(line) = item else {
                continue;
            };
            if line.synthetic {
                continue;
            }
            let Some(block_start) = line_starts.get(line.block_idx).copied() else {
                continue;
            };
            let start = block_start + line.start_char;
            let end = block_start + line.end_char;
            if char_offset < end || (char_offset == start && start == end) {
                located = Some(line.y.max(0.0));
                break;
            }
        }
        let raw = located.unwrap_or_else(|| if char_offset == 0 { 0.0 } else { self.height });
        Some(raw.clamp(0.0, self.max_scroll(viewport_height)))
    }

    /// 滚动到 `scroll_y` 时，视口顶部第一条正文行对应的章节字符偏移。
    ///
    /// `line_starts` 为块起点；偏移与 `ChapterDoc::char_len` 同口径（Unicode 标量）。
    pub fn char_offset_for_scroll_y(
        &self,
        scroll_y: f32,
        line_starts: &[usize],
        char_count: usize,
    ) -> usize {
        let anchor_y = scroll_y.max(0.0);
        let mut fallback = 0usize;
        for item in &self.items {
            let PageItem::Line(line) = item else {
                continue;
            };
            if line.synthetic {
                continue;
            }
            let Some(block_start) = line_starts.get(line.block_idx).copied() else {
                continue;
            };
            let start = block_start + line.start_char;
            fallback = start.min(char_count);
            // 与视口顶部相交的第一条正文行作为阅读锚点。
            if line.y + line.height > anchor_y + VIEWPORT_EDGE_EPS {
                return start.min(char_count);
            }
        }
        fallback.min(char_count)
    }

    /// 当前视口可见的正文行及其视口 y 坐标。
    pub fn visible_lines<'a>(
        &'a self,
        scroll_y: f32,
        viewport_height: f32,
    ) -> Vec<ContinuousLineRef<'a>> {
        let top = scroll_y.max(0.0);
        let bottom = top + viewport_height.max(1.0);
        self.items
            .iter()
            .filter_map(|item| match item {
                PageItem::Line(line)
                    if !line.synthetic
                        && line.y + line.height > top + VIEWPORT_EDGE_EPS
                        && line.y < bottom - VIEWPORT_EDGE_EPS =>
                {
                    Some(ContinuousLineRef {
                        line,
                        viewport_y: line.y - top,
                    })
                }
                _ => None,
            })
            .collect()
    }
}

/// 连续布局入口：与分页共用整形与标题规则，不做分页。
pub(crate) fn layout_continuous(
    engine: &mut ParleyLayoutEngine,
    doc: &ChapterDoc,
    opts: &LayoutOptions,
    chapter_title: Option<&str>,
) -> Result<ContinuousLayout, LayoutError> {
    let (content_x, content_y, content_w, _content_h) = opts.content_rect();
    let fallback_chain = engine.font_stack().fallback_chain();
    let mut builder = ContinuousBuilder::new(content_x, content_y, content_w);
    let mut resolved_fonts: Vec<FontFingerprint> = Vec::new();
    let mut missing_glyphs = 0usize;

    let title_plan = plan_chapter_title(doc, chapter_title);
    let first_block_is_title = title_plan.first_block_is_title;
    if let Some(title) = title_plan.synthetic {
        let size = heading_font_size(1, opts);
        let rich = RichText::plain(&title);
        let shaped =
            engine.shape_rich(&rich, size, 700.0, LineRole::ChapterTitle, opts, content_w)?;
        collect_diagnostics(&shaped, &mut resolved_fonts, &mut missing_glyphs);
        builder.place_heading(&shaped, 0, size, opts, true);
    }

    for (block_idx, block) in doc.blocks.iter().enumerate() {
        match block {
            Block::Paragraph(rich) if first_block_is_title && block_idx == 0 => {
                let size = heading_font_size(1, opts);
                let shaped = engine.shape_rich(
                    rich,
                    size,
                    700.0,
                    LineRole::ChapterTitle,
                    opts,
                    content_w,
                )?;
                collect_diagnostics(&shaped, &mut resolved_fonts, &mut missing_glyphs);
                builder.place_heading(&shaped, block_idx, size, opts, false);
            }
            Block::Paragraph(rich) => {
                let shaped = engine.shape_rich(
                    rich,
                    opts.font_size_px,
                    400.0,
                    LineRole::Body,
                    opts,
                    content_w,
                )?;
                collect_diagnostics(&shaped, &mut resolved_fonts, &mut missing_glyphs);
                builder.place_body(&shaped, block_idx, opts.font_size_px, opts);
            }
            Block::Heading { level, text } => {
                let size = heading_font_size(*level, opts);
                let role = if first_block_is_title && block_idx == 0 {
                    LineRole::ChapterTitle
                } else {
                    LineRole::Heading
                };
                let shaped = engine.shape_rich(text, size, 700.0, role, opts, content_w)?;
                collect_diagnostics(&shaped, &mut resolved_fonts, &mut missing_glyphs);
                builder.place_heading(&shaped, block_idx, size, opts, false);
            }
            Block::Image {
                id,
                width_ratio,
                height_over_width,
            } => {
                let w = (content_w * width_ratio.clamp(0.05, 1.0)).min(content_w);
                let h = w * height_over_width.max(0.05);
                builder.place_image(block_idx, id, w, h, opts);
            }
            Block::Divider => builder.place_divider(block_idx, opts),
        }
    }

    let content_bottom = builder.y;
    let height = (content_bottom + opts.margins.bottom).max(opts.viewport.1);
    let fingerprint = layout_fingerprint(opts.viewport.0, height, &builder.items);
    Ok(ContinuousLayout {
        width: opts.viewport.0,
        height,
        content_top: content_y,
        content_bottom,
        items: builder.items,
        resolved_fonts,
        fallback_chain,
        missing_glyphs,
        fingerprint,
    })
}

fn collect_diagnostics(
    shaped: &ShapedParagraph,
    resolved: &mut Vec<FontFingerprint>,
    missing: &mut usize,
) {
    for fp in &shaped.resolved_fonts {
        if !resolved.contains(fp) {
            resolved.push(fp.clone());
        }
    }
    *missing += shaped.missing_glyphs;
}

struct ContinuousBuilder {
    items: Vec<PageItem>,
    y: f32,
    content_x: f32,
    content_w: f32,
    has_content: bool,
    pending_gap: Option<f32>,
}

impl ContinuousBuilder {
    fn new(content_x: f32, content_y: f32, content_w: f32) -> Self {
        Self {
            items: Vec::new(),
            y: content_y,
            content_x,
            content_w,
            has_content: false,
            pending_gap: None,
        }
    }

    fn take_pre_spacing(&mut self, opts: &LayoutOptions) -> f32 {
        if !self.has_content {
            self.pending_gap = None;
            return 0.0;
        }
        self.pending_gap
            .take()
            .unwrap_or(opts.paragraph_spacing_em * opts.font_size_px)
    }

    fn place_heading(
        &mut self,
        shaped: &ShapedParagraph,
        block_idx: usize,
        font_size: f32,
        opts: &LayoutOptions,
        synthetic: bool,
    ) {
        if shaped.lines.is_empty() {
            return;
        }
        let spacing = self.take_pre_spacing(opts);
        if self.has_content && spacing > 0.0 {
            self.y += spacing;
        }
        for (line_idx, line) in shaped.lines.iter().enumerate() {
            self.push_line(line, line_idx, block_idx, font_size, synthetic);
            self.y += line.height;
        }
        self.has_content = true;
        self.pending_gap = Some(opts.heading_gap_em * opts.font_size_px);
    }

    fn place_body(
        &mut self,
        shaped: &ShapedParagraph,
        block_idx: usize,
        font_size: f32,
        opts: &LayoutOptions,
    ) {
        if shaped.lines.is_empty() {
            return;
        }
        let spacing = self.take_pre_spacing(opts);
        if self.has_content && spacing > 0.0 {
            self.y += spacing;
        }
        for (line_idx, line) in shaped.lines.iter().enumerate() {
            self.push_line(line, line_idx, block_idx, font_size, false);
            self.y += line.height;
        }
        self.has_content = true;
    }

    fn place_image(
        &mut self,
        block_idx: usize,
        id: &str,
        width: f32,
        height: f32,
        opts: &LayoutOptions,
    ) {
        let spacing = self.take_pre_spacing(opts);
        if self.has_content && spacing > 0.0 {
            self.y += spacing;
        }
        let x = self.content_x + (self.content_w - width) / 2.0;
        let y = self.y;
        self.items.push(PageItem::Image(ImageBox {
            block_idx,
            id: id.to_string(),
            x,
            y,
            width,
            height,
        }));
        self.y += height;
        self.has_content = true;
    }

    fn place_divider(&mut self, block_idx: usize, opts: &LayoutOptions) {
        let spacing = self.take_pre_spacing(opts);
        if self.has_content && spacing > 0.0 {
            self.y += spacing;
        }
        let h = 24.0;
        self.items.push(PageItem::Divider(DividerBox {
            block_idx,
            x: self.content_x,
            y: self.y + h / 2.0,
            width: self.content_w,
            thickness: 1.0,
        }));
        self.y += h;
        self.has_content = true;
    }

    fn push_line(
        &mut self,
        line: &crate::parley_line::ShapedLine,
        line_idx: usize,
        block_idx: usize,
        font_size: f32,
        synthetic: bool,
    ) {
        let line_top = self.y;
        let baseline = line_top + (line.baseline - line.y_top);
        let glyphs = line
            .glyphs
            .iter()
            .map(|g| crate::PositionedGlyph {
                glyph_id: g.glyph_id,
                x: self.content_x + g.x,
                y: line_top + (g.y - line.y_top),
                advance: g.advance,
                font_slot: g.font_slot,
            })
            .collect();
        self.items.push(PageItem::Line(TextLine {
            block_idx,
            line_idx,
            x: self.content_x + line.x_offset,
            y: line_top,
            width: line.width,
            height: line.height,
            baseline,
            start_char: line.start_char,
            end_char: line.end_char,
            text: line.text.clone(),
            font_size,
            glyphs,
            synthetic,
        }));
    }
}

fn layout_fingerprint(width: f32, height: f32, items: &[PageItem]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut mix = |value: u64| {
        hash ^= value;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    };
    mix(width.to_bits() as u64);
    mix(height.to_bits() as u64);
    for item in items {
        match item {
            PageItem::Line(line) => {
                mix(1);
                mix(line.block_idx as u64);
                mix(line.line_idx as u64);
                for value in [
                    line.x.to_bits(),
                    line.y.to_bits(),
                    line.width.to_bits(),
                    line.height.to_bits(),
                    line.baseline.to_bits(),
                    line.font_size.to_bits(),
                ] {
                    mix(value as u64);
                }
                mix(line.start_char as u64);
                mix(line.end_char as u64);
                mix(u64::from(line.synthetic));
                for glyph in &line.glyphs {
                    mix(glyph.glyph_id as u64);
                    mix(glyph.x.to_bits() as u64);
                    mix(glyph.y.to_bits() as u64);
                    mix(glyph.advance.to_bits() as u64);
                    mix(glyph.font_slot as u64);
                }
            }
            PageItem::Image(image) => {
                mix(2);
                mix(image.block_idx as u64);
                for value in [
                    image.x.to_bits(),
                    image.y.to_bits(),
                    image.width.to_bits(),
                    image.height.to_bits(),
                ] {
                    mix(value as u64);
                }
            }
            PageItem::Divider(divider) => {
                mix(3);
                mix(divider.block_idx as u64);
                for value in [
                    divider.x.to_bits(),
                    divider.y.to_bits(),
                    divider.width.to_bits(),
                    divider.thickness.to_bits(),
                ] {
                    mix(value as u64);
                }
            }
        }
    }
    hash
}
