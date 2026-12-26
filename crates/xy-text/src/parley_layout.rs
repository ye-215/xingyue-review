//! 基于 Parley 断行的新排版主链路（XY-PLAN-015 Phase 3，可选并行模式）。
//!
//! 输出仍为 `PageIndex + PageScene` 兼容结构，但正文改为每段独立 Parley `Layout`：
//! - `break_all_lines(Some(width))` 由 Parley 负责断行/英文单词不拆；
//! - `LineBreak::Strict` + `OverflowWrap::BreakWord`；
//! - `set_text_indent` 负责首行缩进；对齐由 Parley 完成；
//! - 中文薄规则、章首标题块与标题/段距整合留 Phase 4。
//!
//! Phase 3 保持旧引擎为默认；本引擎通过 [`ParleyLayoutEngine`] 显式启用并与旧实现对比。
use crate::fonts::{build_engine_fonts, FontFingerprint, FontStack};
use crate::parley_contract::{ScriptIdentity, PARLEY_PIPELINE_VERSION};
use crate::parley_line::{shape_paragraph, ShapedParagraph};
use crate::{
    Anchor, Block, ChapterDoc, DividerBox, ImageBox, LayoutError, LayoutOptions, LayoutResult,
    PageIndex, PageItem, PageScene, RichText, TextLine,
};
use parley::{FontContext, LayoutContext};

/// 基于 Parley 的排版引擎：一次构造绑定不可变字体栈（选中字体 + 系统默认）。
pub struct ParleyLayoutEngine {
    stack: FontStack,
    font_cx: FontContext,
    layout_cx: LayoutContext<[u8; 4]>,
    families: Vec<String>,
}

impl ParleyLayoutEngine {
    pub fn new(stack: FontStack) -> Result<Self, LayoutError> {
        if stack.primary().bytes.is_empty() {
            return Err(LayoutError::EmptyFont);
        }
        let (font_cx, families) = build_engine_fonts(&stack);
        Ok(Self {
            stack,
            font_cx,
            layout_cx: LayoutContext::new(),
            families,
        })
    }

    pub fn font_stack(&self) -> &FontStack {
        &self.stack
    }

    /// 校验选项并排版。失败时返回 [`LayoutError`]，不 panic。
    pub fn try_layout(
        &mut self,
        doc: &ChapterDoc,
        opts: &LayoutOptions,
    ) -> Result<LayoutResult, LayoutError> {
        opts.validate()?;
        self.layout_inner(doc, opts)
    }

    /// 计算布局缓存键：文本摘要 + 全部排版参数 + 实际字体/回退链指纹 + 繁简/OCC 版本。
    pub fn cache_key_sha256(
        &self,
        text: &str,
        opts: &LayoutOptions,
        script: &ScriptIdentity,
    ) -> Result<String, LayoutError> {
        crate::layout_cache::layout_cache_key_sha256(
            text,
            opts,
            &self.stack.fingerprint_sha256(),
            script,
            PARLEY_PIPELINE_VERSION,
        )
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
        let mut resolved_fonts: Vec<FontFingerprint> = Vec::new();
        let mut missing_glyphs = 0usize;

        for (block_idx, block) in doc.blocks.iter().enumerate() {
            match block {
                Block::Paragraph(rich) => {
                    let shaped =
                        self.shape(rich, opts.font_size_px, 400.0, false, opts, content_w)?;
                    merge_fonts(&mut resolved_fonts, &shaped.resolved_fonts);
                    missing_glyphs += shaped.missing_glyphs;
                    place_shaped(
                        &mut pages,
                        &mut cur,
                        &mut y,
                        &mut has_content,
                        content_y,
                        content_bottom,
                        content_x,
                        block_idx,
                        &shaped,
                        opts,
                        0.0,
                    );
                }
                Block::Heading { level, text } => {
                    let scale = opts.heading_scale
                        * (1.5 - 0.12 * (level.saturating_sub(1) as f32)).max(1.0);
                    let size = opts.font_size_px * scale;
                    let shaped = self.shape(text, size, 700.0, true, opts, content_w)?;
                    merge_fonts(&mut resolved_fonts, &shaped.resolved_fonts);
                    missing_glyphs += shaped.missing_glyphs;
                    let heading_h = shaped.height;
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
                    let gap = opts.heading_gap_em * opts.font_size_px;
                    // Phase 3 尚未接入标题块间距整合：仍按旧引擎段后距叠放，Phase 4 统一。
                    let _ = gap;
                    place_shaped(
                        &mut pages,
                        &mut cur,
                        &mut y,
                        &mut has_content,
                        content_y,
                        content_bottom,
                        content_x,
                        block_idx,
                        &shaped,
                        opts,
                        0.0,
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
        }
        if has_content || pages.is_empty() {
            finish_page(&mut pages, &mut cur, &mut y, content_y, &mut has_content);
        }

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
            resolved_fonts,
            fallback_chain: self.stack.fallback_chain(),
            missing_glyphs,
        })
    }

    fn shape(
        &mut self,
        rich: &RichText,
        font_size: f32,
        weight: f32,
        heading: bool,
        opts: &LayoutOptions,
        width: f32,
    ) -> Result<ShapedParagraph, LayoutError> {
        let text = rich.text();
        shape_paragraph(
            &mut self.font_cx,
            &mut self.layout_cx,
            &self.stack,
            &self.families,
            &text,
            font_size,
            weight,
            heading,
            opts,
            width,
        )
    }
}

fn merge_fonts(target: &mut Vec<FontFingerprint>, source: &[FontFingerprint]) {
    for fp in source {
        if !target.contains(fp) {
            target.push(fp.clone());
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
                first: Anchor::new(0, 0),
                last: Anchor::new(0, 0),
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
    let mut first = None;
    let mut last = None;
    for item in &cur.items {
        let (b, s, e) = match item {
            PageItem::Line(l) => (
                l.block_idx,
                l.start_char,
                l.end_char.saturating_sub(1).max(l.start_char),
            ),
            PageItem::Image(im) => (im.block_idx, 0, 0),
            PageItem::Divider(d) => (d.block_idx, 0, 0),
        };
        if first.is_none() {
            first = Some(Anchor::new(b, s));
        }
        last = Some(Anchor::new(b, e));
    }
    if let (Some(f), Some(l)) = (first, last) {
        cur.index.first = f;
        cur.index.last = l;
    }
    pages.push(std::mem::replace(cur, Page::new(pages.len(), content_y)));
    *y = content_y;
    *has_content = false;
}

#[allow(clippy::too_many_arguments)]
fn place_shaped(
    pages: &mut Vec<Page>,
    cur: &mut Page,
    y: &mut f32,
    has_content: &mut bool,
    content_y: f32,
    content_bottom: f32,
    content_x: f32,
    block_idx: usize,
    shaped: &ShapedParagraph,
    opts: &LayoutOptions,
    trailing_gap: f32,
) {
    if shaped.lines.is_empty() {
        *y += trailing_gap;
        return;
    }
    let mut spacing = if *has_content {
        opts.paragraph_spacing_em * opts.font_size_px
    } else {
        0.0
    };
    // 段末孤行：除最后一行外都能放下而最后一行要落下一页时，整段挪页。
    if opts.widow_control && shaped.lines.len() >= 2 && *has_content {
        let avail_h = content_bottom - (*y + spacing);
        let without_last = shaped.height - shaped.lines.last().map(|l| l.height).unwrap_or(0.0);
        if shaped.height > avail_h + 0.01 && without_last <= avail_h + 0.01 {
            finish_page(pages, cur, y, content_y, has_content);
            spacing = 0.0;
        }
    }
    if *has_content || spacing > 0.0 {
        *y += spacing;
    }
    for (line_idx, line) in shaped.lines.iter().enumerate() {
        if *y + line.height > content_bottom + 0.01 {
            finish_page(pages, cur, y, content_y, has_content);
        }
        let line_top = *y;
        let baseline = line_top + (line.baseline - line.y_top);
        let glyphs = line
            .glyphs
            .iter()
            .map(|g| crate::PositionedGlyph {
                glyph_id: g.glyph_id,
                x: content_x + g.x,
                y: line_top + (g.y - line.y_top),
                advance: g.advance,
            })
            .collect();
        cur.index.line_count += 1;
        cur.items.push(PageItem::Line(TextLine {
            block_idx,
            line_idx,
            x: content_x + line.x_offset,
            y: line_top,
            width: line.width,
            height: line.height,
            baseline,
            start_char: line.start_char,
            end_char: line.end_char,
            text: line.text.clone(),
            font_size: opts.font_size_px,
            glyphs,
        }));
        *y += line.height;
        *has_content = true;
    }
    if trailing_gap > 0.0 {
        *y += trailing_gap;
    }
}
