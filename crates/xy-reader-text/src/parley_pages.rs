//! Parley 新主链路的块叠放、章首标题与 P1–P8 分页（XY-PLAN-015 Phase 4）。
//!
//! 负责：
//! - 章首标题来源选择（目录标题优先；首块同文去重；空标题兜底“未命名章节”）；
//! - 合成标题块不占正文锚点编号（`TextLine::synthetic`，页锚点/定位跳过）；
//! - 标题块 `1.5×/700`、不缩进、不跨页拆、单行居中/多行左对齐、`heading_gap_em` 下边距；
//! - 正文段距页首抑制、P1–P8 分页与页场景输出。

use crate::fonts::FontFingerprint;
use crate::parley_layout::ParleyLayoutEngine;
use crate::parley_line::{LineRole, ShapedParagraph};
use crate::parley_scene::{finish_into_layout_result, Page};
use crate::parley_title::{heading_font_size, next_block_min_height, plan_chapter_title};
use crate::{
    Anchor, Block, ChapterDoc, DividerBox, ImageBox, LayoutError, LayoutOptions, LayoutResult,
    PageItem, RichText, TextLine,
};

pub(crate) fn layout_document(
    engine: &mut ParleyLayoutEngine,
    doc: &ChapterDoc,
    opts: &LayoutOptions,
    chapter_title: Option<&str>,
) -> Result<LayoutResult, LayoutError> {
    let (content_x, content_y, content_w, content_h) = opts.content_rect();
    let fallback_chain = engine.font_stack().fallback_chain();
    let mut pages = PageBuilder::new(content_x, content_y, content_w, content_h);
    let mut resolved_fonts: Vec<FontFingerprint> = Vec::new();
    let mut missing_glyphs = 0usize;

    let title_plan = plan_chapter_title(doc, chapter_title);
    let first_block_is_title = title_plan.first_block_is_title;
    let synthetic_title = title_plan.synthetic;

    if let Some(title) = synthetic_title {
        let size = heading_font_size(1, opts);
        let rich = RichText::plain(&title);
        let shaped =
            engine.shape_rich(&rich, size, 700.0, LineRole::ChapterTitle, opts, content_w)?;
        collect_diagnostics(&shaped, &mut resolved_fonts, &mut missing_glyphs);
        let next_h = next_block_min_height(doc, 0, opts);
        pages.place_heading(&shaped, 0, size, opts, next_h, true);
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
                let next_h = next_block_min_height(doc, block_idx + 1, opts);
                pages.place_heading(&shaped, block_idx, size, opts, next_h, false);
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
                pages.place_body(&shaped, block_idx, opts.font_size_px, opts);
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
                let next_h = next_block_min_height(doc, block_idx + 1, opts);
                pages.place_heading(&shaped, block_idx, size, opts, next_h, false);
            }
            Block::Image {
                id,
                width_ratio,
                height_over_width,
            } => {
                let (w, h) = fit_image_size(content_w, content_h, *width_ratio, *height_over_width);
                pages.place_image(block_idx, id, w, h, opts);
            }
            Block::Divider => pages.place_divider(block_idx, opts),
        }
    }

    if pages.has_content || pages.pages.is_empty() {
        pages.finish_page();
    }
    Ok(finish_into_layout_result(
        pages.pages,
        opts,
        resolved_fonts,
        fallback_chain,
        missing_glyphs,
    ))
}

/// P6 图片尺寸：常规按宽高比计算；若高于内容区，则等比缩放至 `content_h`，避免溢出。
pub(crate) fn fit_image_size(
    content_w: f32,
    content_h: f32,
    width_ratio: f32,
    height_over_width: f32,
) -> (f32, f32) {
    let w = (content_w * width_ratio.clamp(0.05, 1.0)).min(content_w);
    let h = w * height_over_width.max(0.05);
    if h > content_h && h > 0.0 {
        (w * content_h / h, content_h)
    } else {
        (w, h)
    }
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

struct PageBuilder {
    pages: Vec<Page>,
    cur: Page,
    y: f32,
    content_x: f32,
    content_y: f32,
    content_w: f32,
    content_h: f32,
    content_bottom: f32,
    has_content: bool,
    /// 标题块下边距：紧邻其后的块使用该间距替代普通段距；跨页则清零。
    pending_gap: Option<f32>,
}

impl PageBuilder {
    fn new(content_x: f32, content_y: f32, content_w: f32, content_h: f32) -> Self {
        Self {
            pages: Vec::new(),
            cur: Page::new(content_y),
            y: content_y,
            content_x,
            content_y,
            content_w,
            content_h,
            content_bottom: content_y + content_h,
            has_content: false,
            pending_gap: None,
        }
    }

    /// 取出当前块前距：页首第一块不加上边距；标题后首块用 `heading_gap_em`，不叠段距。
    fn take_pre_spacing(&mut self, opts: &LayoutOptions) -> f32 {
        if !self.has_content {
            self.pending_gap = None;
            return 0.0;
        }
        self.pending_gap
            .take()
            .unwrap_or(opts.paragraph_spacing_em * opts.font_size_px)
    }

    fn finish_page(&mut self) {
        self.cur.index.y_end = self.y;
        let mut first = None;
        let mut last = None;
        for item in &self.cur.items {
            let (b, s, e) = match item {
                PageItem::Line(l) if !l.synthetic => (
                    l.block_idx,
                    l.start_char,
                    l.end_char.saturating_sub(1).max(l.start_char),
                ),
                PageItem::Line(_) => continue,
                PageItem::Image(im) => (im.block_idx, 0, 0),
                PageItem::Divider(d) => (d.block_idx, 0, 0),
            };
            if first.is_none() {
                first = Some(Anchor::new(b, s));
            }
            last = Some(Anchor::new(b, e));
        }
        if let (Some(f), Some(l)) = (first, last) {
            self.cur.index.first = f;
            self.cur.index.last = l;
        }
        let next = Page::new(self.content_y);
        self.pages.push(std::mem::replace(&mut self.cur, next));
        self.y = self.content_y;
        self.has_content = false;
        self.pending_gap = None;
    }

    #[allow(clippy::too_many_arguments)]
    fn place_heading(
        &mut self,
        shaped: &ShapedParagraph,
        block_idx: usize,
        font_size: f32,
        opts: &LayoutOptions,
        next_min_h: f32,
        synthetic: bool,
    ) {
        if shaped.lines.is_empty() {
            return;
        }
        let heading_h: f32 = shaped.lines.iter().map(|line| line.height).sum();
        let gap = opts.heading_gap_em * opts.font_size_px;
        let keep = opts.keep_heading_with_next;
        let tail = if keep { gap + next_min_h } else { 0.0 };
        let mut spacing = self.take_pre_spacing(opts);

        if self.has_content {
            let fits_heading = self.y + spacing + heading_h <= self.content_bottom + 0.01;
            let fits_with_next =
                !keep || self.y + spacing + heading_h + tail <= self.content_bottom + 0.01;
            if !fits_heading || !fits_with_next {
                self.finish_page();
                spacing = 0.0;
            }
        }
        // 页首仍放不下“标题+间距+下一块最小高度”时，兜底为标题独占一页，正文从下一页开始。
        let alone_page = !self.has_content && heading_h + tail > self.content_h + 0.01;
        if self.has_content && spacing > 0.0 {
            self.y += spacing;
        }
        for (line_idx, line) in shaped.lines.iter().enumerate() {
            self.push_line(line, line_idx, block_idx, font_size, synthetic);
            self.y += line.height;
        }
        self.has_content = true;
        if alone_page {
            self.finish_page();
        } else {
            self.pending_gap = Some(gap);
        }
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
        let total_h: f32 = shaped.lines.iter().map(|line| line.height).sum();
        let last_h = shaped.lines.last().map(|line| line.height).unwrap_or(0.0);
        let mut spacing = self.take_pre_spacing(opts);
        if opts.widow_control && shaped.lines.len() >= 2 && self.has_content {
            let avail_h = self.content_bottom - (self.y + spacing);
            if total_h > avail_h + 0.01 && total_h - last_h <= avail_h + 0.01 {
                self.finish_page();
                spacing = 0.0;
            }
        }
        let mut spacing_applied = false;
        if self.has_content && spacing > 0.0 {
            self.y += spacing;
            spacing_applied = true;
        }
        for (line_idx, line) in shaped.lines.iter().enumerate() {
            if self.has_content && self.y + line.height > self.content_bottom + 0.01 {
                // 页尾不额外留段后距：首行就被挤到下一页时，回退本页尾部刚加的块前距。
                if line_idx == 0 && spacing_applied {
                    self.y -= spacing;
                    spacing_applied = false;
                }
                self.finish_page();
                spacing = 0.0;
            }
            self.push_line(line, line_idx, block_idx, font_size, false);
            self.y += line.height;
            self.has_content = true;
        }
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
        if self.has_content && self.y + spacing + height > self.content_bottom + 0.01 {
            self.finish_page();
        } else if self.has_content {
            self.y += spacing;
        }
        let x = self.content_x + (self.content_w - width) / 2.0;
        let y = self.y;
        self.cur.items.push(PageItem::Image(ImageBox {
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
        let h = 24.0;
        if self.has_content && self.y + spacing + h > self.content_bottom + 0.01 {
            self.finish_page();
        } else if self.has_content {
            self.y += spacing;
        }
        self.cur.items.push(PageItem::Divider(DividerBox {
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
        self.cur.index.line_count += 1;
        self.cur.items.push(PageItem::Line(TextLine {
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
