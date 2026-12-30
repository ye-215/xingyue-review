//! Parley 段落排版结果提取（XY-PLAN-015 Phase 3/4）。
//!
//! 每个正文段/标题块独立构建一个 `parley::Layout`：整形、断行、首行缩进与对齐交给
//! Parley；中文薄规则只使用其公开能力补齐 Parley 未覆盖部分：
//! - `kinsoku=true`：`LineBreak::Strict` + 断点回调抑制 `——` / `……` 成对内部断行；
//! - `punctuation_compression=true`：按规格对停顿/闭合标点组合的后一个标点施加
//!   `-0.5em` 的 `LetterSpacing`（等价于其 advance 减 `0.5 × font_size`，不小于 0），
//!   由 Parley 在测宽与断行前计入，不恢复自研整行断行；
//! - 两端对齐按规格在 Parley 行结果上按簇分配剩余宽度（Parley `Justify` 仅统计空白词分隔，
//!   纯中文行没有可用机会）；末行/显式换行行不拉伸，行宽修正到内容右缘；
//! - 章首标题先按 `Start` 断行，单行再居中，多行保持整块左对齐；正文内标题始终左对齐。

use std::borrow::Cow;

use parley::style::{FontFamily, FontFamilyName, FontWeight, LineHeight};
use parley::{
    Alignment, AlignmentOptions, BreakReason, FontContext, IndentOptions, Layout, LayoutContext,
    LineBreak, LineBreakContext, LineBreakOverrideFn, OverflowWrap, PositionedLayoutItem,
    StyleProperty,
};

use crate::fonts::{sha256_hex, EngineFontIds, FontFingerprint, FontStack};
use crate::parley_punct::{compresses_punctuation, correct_line_compression};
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
    /// 本章实际解析到的字体（族/face/SHA/字重样式），用于缓存键与诊断。
    pub resolved_fonts: Vec<FontFingerprint>,
    pub missing_glyphs: usize,
}

/// 段落角色：正文 / 正文内标题 / 章首标题（决定缩进与对齐）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineRole {
    Body,
    Heading,
    ChapterTitle,
}

/// 抑制 `——` / `……` 成对内部断点及破折号/省略号前断点（对应 NO_LINE_START）。
fn suppress_punctuation_break(cx: LineBreakContext) -> Option<bool> {
    if matches!(cx.after, '—' | '…') {
        Some(false)
    } else {
        None
    }
}

static PAIR_BREAK_OVERRIDE: &LineBreakOverrideFn =
    &(suppress_punctuation_break as fn(LineBreakContext) -> Option<bool>);

/// 按 `LayoutOptions` 构建并断行一个段落/标题；返回行数据与实际字体列表。
pub(crate) fn shape_paragraph(
    font_cx: &mut FontContext,
    layout_cx: &mut LayoutContext<[u8; 4]>,
    stack: &FontStack,
    families: &[String],
    font_ids: &EngineFontIds,
    text: &str,
    font_size: f32,
    weight: f32,
    role: LineRole,
    opts: &LayoutOptions,
    available_width: f32,
) -> Result<ShapedParagraph, LayoutError> {
    if text.is_empty() {
        return Ok(ShapedParagraph::default());
    }
    // 正文（含两端对齐，薄规则在提取行结果后按簇分配）与标题均先按 Start 断行。
    let justify = role == LineRole::Body && opts.alignment == TextAlign::Justify;
    let shaped = shape_once(
        font_cx,
        layout_cx,
        stack,
        families,
        font_ids,
        text,
        font_size,
        weight,
        role,
        opts,
        available_width,
        Alignment::Start,
        justify,
    )?;
    // 章首标题：先按 Start 断行；只有单行才改为居中，多行保持整块左对齐。
    if role == LineRole::ChapterTitle && shaped.lines.len() == 1 {
        return shape_once(
            font_cx,
            layout_cx,
            stack,
            families,
            font_ids,
            text,
            font_size,
            weight,
            role,
            opts,
            available_width,
            Alignment::Center,
            false,
        );
    }
    Ok(shaped)
}

#[allow(clippy::too_many_arguments)]
fn shape_once(
    font_cx: &mut FontContext,
    layout_cx: &mut LayoutContext<[u8; 4]>,
    stack: &FontStack,
    families: &[String],
    font_ids: &EngineFontIds,
    text: &str,
    font_size: f32,
    weight: f32,
    role: LineRole,
    opts: &LayoutOptions,
    available_width: f32,
    alignment: Alignment,
    justify: bool,
) -> Result<ShapedParagraph, LayoutError> {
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
    builder.push_default(StyleProperty::LineBreak(if opts.kinsoku {
        LineBreak::Strict
    } else {
        LineBreak::Normal
    }));
    builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
    if opts.kinsoku {
        builder.set_line_break_override(Some(PAIR_BREAK_OVERRIDE));
    }
    if opts.letter_spacing_em != 0.0 {
        builder.push_default(StyleProperty::LetterSpacing(
            opts.letter_spacing_em * font_size,
        ));
    }
    // 成对标点挤压：只对后一个标点所在字符范围施加 -0.5em 调整（在字距基础上叠加）。
    if opts.punctuation_compression {
        let mut prev = None;
        for (byte_idx, ch) in text.char_indices() {
            if prev.is_some_and(|p| compresses_punctuation(p, ch)) {
                let range = byte_idx..byte_idx + ch.len_utf8();
                builder.push(
                    StyleProperty::LetterSpacing((opts.letter_spacing_em - 0.5) * font_size),
                    range,
                );
            }
            prev = Some(ch);
        }
    }
    let mut layout = builder.build(text);
    if role == LineRole::Body && opts.first_line_indent_em > 0.0 {
        layout.set_text_indent(
            opts.first_line_indent_em * font_size,
            IndentOptions {
                each_line: false,
                hanging: false,
            },
        );
    }
    layout.set_alignment(
        alignment,
        AlignmentOptions {
            align_when_overflowing: true,
            last_line_alignment: None,
        },
    );
    layout.break_all_lines(Some(available_width.max(1.0)));
    let mut unexpected_cache = std::collections::HashMap::new();
    extract_layout(
        layout,
        text,
        stack,
        font_ids,
        &mut unexpected_cache,
        justify,
        available_width,
        font_size,
        opts.punctuation_compression,
    )
}

fn extract_layout(
    layout: Layout<[u8; 4]>,
    text: &str,
    stack: &FontStack,
    font_ids: &EngineFontIds,
    unexpected_cache: &mut std::collections::HashMap<u64, FontFingerprint>,
    justify: bool,
    available_width: f32,
    font_size: f32,
    punctuation_compression: bool,
) -> Result<ShapedParagraph, LayoutError> {
    let mut lines = Vec::new();
    let mut resolved: Vec<FontFingerprint> = Vec::new();
    let mut missing_glyphs = 0usize;
    let layout_top = layout
        .lines()
        .next()
        .map(|line| line.metrics().block_min_coord)
        .unwrap_or(0.0);
    for line in layout.lines() {
        let m = line.metrics();
        let byte_range = line.text_range();
        let line_text = text
            .get(byte_range.clone())
            .ok_or_else(|| {
                LayoutError::Internal(format!("行字节范围 {:?} 非 UTF-8 边界", byte_range))
            })?
            .to_string();
        let start_char = text[..byte_range.start].chars().count();
        let end_char = text[..byte_range.end].chars().count();
        let mut glyphs = Vec::new();
        let mut clusters: Vec<(usize, usize, usize)> = Vec::new();
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(run) = item {
                let font_slot = identify_run_font(
                    run.run().font(),
                    stack,
                    font_ids,
                    unexpected_cache,
                    &mut resolved,
                );
                let mut positioned = run.positioned_glyphs().peekable();
                for cluster in run.run().visual_clusters() {
                    let want = cluster.glyphs().count();
                    let start = glyphs.len();
                    for _ in 0..want {
                        if let Some(g) = positioned.next() {
                            if g.id == 0 {
                                missing_glyphs += 1;
                            }
                            glyphs.push(PositionedGlyph {
                                glyph_id: g.id,
                                x: g.x,
                                y: g.y,
                                advance: g.advance,
                                font_slot,
                            });
                        }
                    }
                    if glyphs.len() > start {
                        clusters.push((start, glyphs.len(), cluster.text_range().start));
                    }
                }
                for g in positioned {
                    if g.id == 0 {
                        missing_glyphs += 1;
                    }
                    let start = glyphs.len();
                    glyphs.push(PositionedGlyph {
                        glyph_id: g.id,
                        x: g.x,
                        y: g.y,
                        advance: g.advance,
                        font_slot,
                    });
                    clusters.push((start, glyphs.len(), usize::MAX));
                }
            }
        }
        let width_delta = correct_line_compression(
            text,
            byte_range.clone(),
            &clusters,
            &mut glyphs,
            font_size,
            punctuation_compression,
        );
        let can_justify = justify
            && matches!(
                line.break_reason(),
                BreakReason::Regular | BreakReason::Emergency
            );
        if can_justify && clusters.len() >= 2 {
            let natural = (m.advance - m.hanging_advance).max(0.0) + width_delta;
            let free = available_width - m.offset - natural;
            if free > 0.01 {
                let extra = free / (clusters.len() - 1) as f32;
                for (ci, (start, end, _)) in clusters.iter().enumerate() {
                    let shift = extra * ci as f32;
                    for glyph in &mut glyphs[*start..*end] {
                        glyph.x += shift;
                    }
                    if ci + 1 < clusters.len() {
                        glyphs[end - 1].advance += extra;
                    }
                }
            }
        }
        let mut line_x_min = m.offset;
        let mut line_x_max = m.offset;
        for g in &glyphs {
            line_x_min = line_x_min.min(g.x);
            line_x_max = line_x_max.max(g.x + g.advance);
        }
        let height = if m.block_max_coord > m.block_min_coord {
            m.block_max_coord - m.block_min_coord
        } else {
            m.line_height
        };
        let width = if glyphs.is_empty() {
            m.advance.max(0.0)
        } else {
            (line_x_max - line_x_min).max(0.0)
        };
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
        resolved_fonts: resolved,
        missing_glyphs,
    })
}

fn identify_run_font(
    font: &parley::FontData,
    stack: &FontStack,
    font_ids: &EngineFontIds,
    unexpected_cache: &mut std::collections::HashMap<u64, FontFingerprint>,
    resolved: &mut Vec<FontFingerprint>,
) -> u16 {
    // 优先用 Blob 唯一 ID 做 O(1) 身份判定；旧实现逐 run 比较整份字体字节，
    // 在 10MB+ 字体上会被放大成每次排版数百毫秒的热点。
    let blob_id = font.data.id();
    if blob_id == font_ids.primary_blob_id {
        push_face_fingerprint(stack.primary(), font.index, resolved);
        0
    } else if font_ids.system_blob_id == Some(blob_id) {
        if let Some(system) = stack.system_default() {
            push_face_fingerprint(system, font.index, resolved);
            1
        } else {
            push_unexpected_font(font, unexpected_cache, resolved);
            2
        }
    } else {
        // 理论上受限集合不会出现第三种字体；保留诊断痕迹而不是静默吞掉。
        push_unexpected_font(font, unexpected_cache, resolved);
        2
    }
}

fn push_face_fingerprint(
    face: &crate::fonts::FontFace,
    face_index: u32,
    resolved: &mut Vec<FontFingerprint>,
) {
    let mut fp = face.fingerprint();
    fp.face_index = face_index;
    if !resolved.contains(&fp) {
        resolved.push(fp);
    }
}

fn push_unexpected_font(
    font: &parley::FontData,
    unexpected_cache: &mut std::collections::HashMap<u64, FontFingerprint>,
    resolved: &mut Vec<FontFingerprint>,
) {
    let blob_id = font.data.id();
    let fp = unexpected_cache
        .entry(blob_id)
        .or_insert_with(|| FontFingerprint {
            logical_id: format!("unexpected:{}", font.index),
            family_name: "unknown".to_string(),
            face_index: font.index,
            sha256: sha256_hex(font.data.as_ref()),
            weight: 400,
            style: "normal".to_string(),
        });
    if !resolved.contains(fp) {
        resolved.push(fp.clone());
    }
}
