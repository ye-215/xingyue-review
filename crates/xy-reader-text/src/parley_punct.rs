//! Parley 主链路标点挤压的行内纠偏与钳制。
//!
//! 预排版阶段用 `LetterSpacing` 让 Parley 在测宽/断行前计入 `-0.5em`；由于该样式按全局
//! 字符对施加，若软/强制断行把成对标点分到两行，行首标点会被误挤压。本模块在行提取时
//! 按真实行范围重算：跨行对恢复 `+0.5em`，行内对保证簇 advance ≥ 0。

use crate::PositionedGlyph;

/// 停顿/闭合标点成对挤压规则（XY-SPEC-002 §5.1）。
pub(crate) fn compresses_punctuation(prev: char, cur: char) -> bool {
    let stop = |c: char| crate::STOP_PUNCT.contains(c);
    let close = |c: char| crate::CLOSE_PUNCT.contains(c);
    (stop(prev) && (stop(cur) || close(cur))) || (close(prev) && stop(cur))
}

/// 返回全段中作为“挤压对后一个字符”的字节起点（升序）。
pub(crate) fn compressed_starts(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut prev = None;
    for (byte_idx, ch) in text.char_indices() {
        if prev.is_some_and(|p| compresses_punctuation(p, ch)) {
            out.push(byte_idx);
        }
        prev = Some(ch);
    }
    out
}

fn compressed_in_line(text: &str, line_range: &std::ops::Range<usize>) -> Vec<usize> {
    let Some(line) = text.get(line_range.clone()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut prev = None;
    for (rel_idx, ch) in line.char_indices() {
        if prev.is_some_and(|p| compresses_punctuation(p, ch)) {
            out.push(line_range.start + rel_idx);
        }
        prev = Some(ch);
    }
    out
}

/// 按行纠偏 Parley 预排版结果；`clusters` 为 `(首字形, 尾字形, 字符起始字节)`。
/// 返回本行总宽度变化量（供两端对齐的自然宽度修正）。
pub(crate) fn correct_line_compression(
    text: &str,
    line_range: std::ops::Range<usize>,
    clusters: &[(usize, usize, usize)],
    glyphs: &mut [PositionedGlyph],
    font_size: f32,
    enabled: bool,
) -> f32 {
    if !enabled {
        return 0.0;
    }
    let global = compressed_starts(text);
    let local = compressed_in_line(text, &line_range);
    let half_em = 0.5 * font_size;
    let mut shift = 0.0f32;
    let mut width_delta = 0.0f32;
    let mut covered = 0usize;
    for &(start, end, byte_start) in clusters {
        if start >= end || end > glyphs.len() {
            continue;
        }
        for glyph in &mut glyphs[start..end] {
            glyph.x += shift;
        }
        covered = end;
        let is_global = global.binary_search(&byte_start).is_ok();
        let is_local = local.binary_search(&byte_start).is_ok();
        let natural: f32 = glyphs[start..end].iter().map(|g| g.advance).sum();
        let delta = match (is_global, is_local) {
            (true, false) => half_em,
            (true, true) if natural < 0.0 => -natural,
            _ => 0.0,
        };
        if delta != 0.0 {
            glyphs[end - 1].advance += delta;
            shift += delta;
            width_delta += delta;
        }
    }
    for glyph in &mut glyphs[covered..] {
        glyph.x += shift;
    }
    width_delta
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PositionedGlyph;

    fn glyph(x: f32, advance: f32) -> PositionedGlyph {
        PositionedGlyph {
            glyph_id: 1,
            x,
            y: 0.0,
            advance,
            font_slot: 0,
        }
    }

    #[test]
    fn cross_line_pair_restores_leading_punctuation() {
        let text = "甲。。乙";
        // 行 2 只有行首 “。” + “乙”；预排版给行首 “。” 多减了 0.5em。
        let mut glyphs = vec![glyph(0.0, 12.0), glyph(12.0, 24.0)];
        let clusters = vec![(0, 1, 6), (1, 2, 9)];
        let delta = correct_line_compression(text, 6..12, &clusters, &mut glyphs, 24.0, true);
        assert!((delta - 12.0).abs() < 0.01);
        assert!((glyphs[0].advance - 24.0).abs() < 0.01);
        assert!((glyphs[1].x - 24.0).abs() < 0.01);
    }

    #[test]
    fn inline_pair_clamps_negative_advance_to_zero() {
        let text = "甲。。";
        let mut glyphs = vec![glyph(0.0, 24.0), glyph(24.0, 24.0), glyph(48.0, -3.0)];
        let clusters = vec![(0, 1, 0), (1, 2, 3), (2, 3, 6)];
        let delta = correct_line_compression(text, 0..9, &clusters, &mut glyphs, 24.0, true);
        assert!((delta - 3.0).abs() < 0.01);
        assert!(glyphs[2].advance.abs() < 0.01);
    }
}
