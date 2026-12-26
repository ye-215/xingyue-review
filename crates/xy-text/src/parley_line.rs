//! Parley 段落排版结果提取（XY-PLAN-015 Phase 3）。
//!
//! 每个正文段/标题块独立构建一个 `parley::Layout`：传入完整样式、首行缩进、
//! `LineBreak::Strict` 与 `OverflowWrap::BreakWord`，调用 `break_all_lines(Some(width))`
//! 后把行盒、字符区间、绝对坐标字形与逐 run 实际字体提取为自有数据。

use std::borrow::Cow;

use parley::fontique::{FontStyle as FiqueStyle, FontWeight as FiqueWeight};
use parley::style::{FontFamily, FontFamilyName, FontWeight, LineHeight};
use parley::{
    Alignment, AlignmentOptions, FontContext, IndentOptions, LayoutContext, LineBreak,
    OverflowWrap, PositionedLayoutItem, StyleProperty,
};

use crate::fonts::{sha256_hex, FontFingerprint, FontStack};
use crate::{LayoutError, LayoutOptions, PositionedGlyph, TextAlign};

#[derive(Debug, Clone)]
pub(crate) struct ShapedLine {
    /// 相对内容区左边界的行偏移（已含首行缩进与对齐偏移）。
    pub x_offset: f32,
    /// 相对段落顶部的行盒顶边。
    pub y_top: f32,
    pub height: f32,
    pub width: f32,
    /// 相对段落顶部的基线位置。
    pub baseline: f32,
    pub start_char: usize,
    pub end_char: usize,
    pub text: String,
    pub glyphs: Vec<PositionedGlyph>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ShapedParagraph {
    pub lines: Vec<ShapedLine>,
    pub height: f32,
    /// 本章实际解析到的字体（族/face/SHA/字重样式），用于缓存键与诊断。
    pub resolved_fonts: Vec<FontFingerprint>,
    pub missing_glyphs: usize,
}

/// 按 `LayoutOptions` 构建并断行一个段落/标题；返回行数据与实际字体列表。
#[allow(clippy::too_many_arguments)]
pub(crate) fn shape_paragraph(
    font_cx: &mut FontContext,
    layout_cx: &mut LayoutContext<[u8; 4]>,
    stack: &FontStack,
    families: &[String],
    text: &str,
    font_size: f32,
    weight: f32,
    heading: bool,
    opts: &LayoutOptions,
    available_width: f32,
) -> Result<ShapedParagraph, LayoutError> {
    if text.is_empty() {
        return Ok(ShapedParagraph::default());
    }
    let family_names: Vec<FontFamilyName<'_>> = families
        .iter()
        .map(|name| FontFamilyName::Named(Cow::Borrowed(name.as_str())))
        .collect();
    let mut builder = layout_cx.ranged_builder(font_cx, text, 1.0, true);
    builder.push_default(StyleProperty::FontFamily(FontFamily::from(
        family_names.as_slice(),
    )));
    builder.push_default(StyleProperty::FontSize(font_size));
    builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
        opts.line_height,
    )));
    builder.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
    builder.push_default(StyleProperty::LineBreak(LineBreak::Strict));
    builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
    if opts.letter_spacing_em != 0.0 {
        builder.push_default(StyleProperty::LetterSpacing(
            opts.letter_spacing_em * font_size,
        ));
    }
    let mut layout = builder.build(text);
    if !heading && opts.first_line_indent_em > 0.0 {
        layout.set_text_indent(
            opts.first_line_indent_em * font_size,
            IndentOptions {
                each_line: false,
                hanging: false,
            },
        );
    }
    let alignment = match opts.alignment {
        TextAlign::Left => Alignment::Start,
        TextAlign::Justify => Alignment::Justify,
    };
    layout.set_alignment(
        alignment,
        AlignmentOptions {
            align_when_overflowing: true,
            last_line_alignment: None,
        },
    );
    layout.break_all_lines(Some(available_width.max(1.0)));

    let mut lines = Vec::new();
    let mut resolved: Vec<FontFingerprint> = Vec::new();
    let mut missing_glyphs = 0usize;
    let layout_top = layout
        .lines()
        .next()
        .map(|line| line.metrics().block_min_coord)
        .unwrap_or(0.0);
    let mut block_bottom = layout_top;

    for line in layout.lines() {
        let m = line.metrics();
        let byte_range = line.text_range();
        let line_text = text.get(byte_range.clone()).unwrap_or("").to_string();
        let start_char = text
            .get(..byte_range.start)
            .map(|s| s.chars().count())
            .unwrap_or(0);
        let end_char = text
            .get(..byte_range.end)
            .map(|s| s.chars().count())
            .unwrap_or(start_char);
        let mut glyphs = Vec::new();
        let mut line_x_min = m.offset;
        let mut line_x_max = m.offset;
        let mut saw_glyph = false;
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(run) = item {
                identify_run_font(run.run().font(), stack, &mut resolved);
                for g in run.positioned_glyphs() {
                    if g.id == 0 {
                        missing_glyphs += 1;
                    }
                    line_x_min = line_x_min.min(g.x);
                    line_x_max = line_x_max.max(g.x + g.advance);
                    saw_glyph = true;
                    glyphs.push(PositionedGlyph {
                        glyph_id: g.id,
                        x: g.x,
                        y: g.y,
                        advance: g.advance,
                    });
                }
            }
        }
        let height = if m.block_max_coord > m.block_min_coord {
            m.block_max_coord - m.block_min_coord
        } else {
            m.line_height
        };
        let width = if saw_glyph {
            (line_x_max - line_x_min).max(0.0)
        } else {
            m.advance.max(0.0)
        };
        block_bottom = block_bottom.max(m.block_max_coord);
        lines.push(ShapedLine {
            x_offset: m.offset,
            y_top: m.block_min_coord - layout_top,
            height,
            width,
            baseline: m.baseline - layout_top,
            start_char,
            end_char,
            text: line_text,
            glyphs,
        });
    }

    Ok(ShapedParagraph {
        lines,
        height: (block_bottom - layout_top).max(0.0),
        resolved_fonts: resolved,
        missing_glyphs,
    })
}

fn identify_run_font(
    font: &parley::FontData,
    stack: &FontStack,
    resolved: &mut Vec<FontFingerprint>,
) {
    let data = font.data.as_ref();
    let mut push = |face: &crate::fonts::FontFace| {
        let mut fp = face.fingerprint();
        fp.face_index = font.index;
        if !resolved.contains(&fp) {
            resolved.push(fp);
        }
    };
    if data == stack.primary().bytes.as_ref() {
        push(stack.primary());
    } else if let Some(system) = stack.system_default() {
        if data == system.bytes.as_ref() {
            push(system);
        }
    } else {
        // 理论上受限集合不会出现第三种字体；保留诊断痕迹而不是静默吞掉。
        let fp = FontFingerprint {
            logical_id: format!("unexpected:{}", font.index),
            family_name: "unknown".to_string(),
            face_index: font.index,
            sha256: sha256_hex(data),
            weight: 400,
            style: "normal".to_string(),
        };
        if !resolved.contains(&fp) {
            resolved.push(fp);
        }
    }
}

#[allow(dead_code)]
fn _unused(style: FiqueStyle, weight: FiqueWeight) -> f32 {
    let _ = style;
    weight.value()
}
