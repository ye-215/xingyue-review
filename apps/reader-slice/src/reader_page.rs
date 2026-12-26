//! 当前页场景的选区几何（XY-PLAN-015 Phase 5）。
//!
//! 前端不再估算字宽或重排正文：页内每个字符的命中矩形直接取自 `xy-reader-text` 产出的
//! `PageScene` 行/字形坐标（合成标题不参与选区与复制）。

use crate::ReaderCharCell;
use xy_reader_render::{PageItem, PageScene};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PageCell {
    pub index: usize,
    pub ch: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub line: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ReaderPageGeometry {
    pub cells: Vec<PageCell>,
    pub page_text: String,
    pub width: f32,
    pub height: f32,
}

impl ReaderPageGeometry {
    /// 从排版引擎的 `PageScene` 生成逐字命中矩形；`synthetic` 行不进入几何与文本。
    pub(crate) fn from_scene(scene: &PageScene) -> Self {
        let mut cells = Vec::new();
        let mut page_text = String::new();
        let mut line_no = 0usize;
        for item in &scene.items {
            let PageItem::Line(line) = item else {
                continue;
            };
            if line.synthetic || line.text.is_empty() {
                continue;
            }
            let chars: Vec<char> = line.text.chars().collect();
            let char_count = chars.len();
            let line_width = line.width.max(1.0);
            let glyph_count = line.glyphs.len();
            let base_index = page_text.chars().count();
            for (ci, ch) in chars.iter().enumerate() {
                let (x, w) = if glyph_count == char_count && char_count > 0 {
                    let glyph = &line.glyphs[ci];
                    (glyph.x, glyph.advance.max(0.01))
                } else {
                    // 连字/组合字形等数量不一致场景按行宽均分回退（仍来自真实行盒宽度）。
                    let cw = line_width / char_count.max(1) as f32;
                    (line.x + cw * ci as f32, cw)
                };
                cells.push(PageCell {
                    index: base_index + ci,
                    ch: ch.to_string(),
                    x,
                    y: line.y,
                    w,
                    h: line.height.max(1.0),
                    line: line_no,
                });
            }
            page_text.extend(chars);
            line_no += 1;
        }
        Self {
            cells,
            page_text,
            width: scene.width,
            height: scene.height,
        }
    }

    /// 滚动视口几何：`index` 使用章节级字符偏移（`block_bases[block_idx] + line.start_char + ci`），
    /// 这样选区在视口滚动、跨出屏幕后仍按同一原文偏移记录/复制/查词。
    pub(crate) fn from_scene_with_block_bases(scene: &PageScene, block_bases: &[usize]) -> Self {
        let mut cells = Vec::new();
        let mut page_text = String::new();
        let mut line_no = 0usize;
        for item in &scene.items {
            let PageItem::Line(line) = item else {
                continue;
            };
            if line.synthetic || line.text.is_empty() {
                continue;
            }
            let chars: Vec<char> = line.text.chars().collect();
            let char_count = chars.len();
            let line_width = line.width.max(1.0);
            let glyph_count = line.glyphs.len();
            let base_index = block_bases
                .get(line.block_idx)
                .copied()
                .unwrap_or(0)
                .saturating_add(line.start_char);
            for (ci, ch) in chars.iter().enumerate() {
                let (x, w) = if glyph_count == char_count && char_count > 0 {
                    let glyph = &line.glyphs[ci];
                    (glyph.x, glyph.advance.max(0.01))
                } else {
                    let cw = line_width / char_count.max(1) as f32;
                    (line.x + cw * ci as f32, cw)
                };
                cells.push(PageCell {
                    index: base_index + ci,
                    ch: ch.to_string(),
                    x,
                    y: line.y,
                    w,
                    h: line.height.max(1.0),
                    line: line_no,
                });
            }
            page_text.extend(chars);
            line_no += 1;
        }
        Self {
            cells,
            page_text,
            width: scene.width,
            height: scene.height,
        }
    }

    /// 把正文容器内坐标映射到最近字符；空页返回 None。
    pub(crate) fn cell_at(&self, px: f32, py: f32) -> Option<&PageCell> {
        if self.cells.is_empty() {
            return None;
        }
        if let Some(cell) = self.cells.iter().find(|cell| {
            px >= cell.x - 2.0
                && px <= cell.x + cell.w + 2.0
                && py >= cell.y - 1.0
                && py <= cell.y + cell.h + 1.0
        }) {
            return Some(cell);
        }
        self.cells.iter().min_by(|a, b| {
            let da = distance_sq(a, px, py);
            let db = distance_sq(b, px, py);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    pub(crate) fn selection_text(&self, start: usize, end: usize) -> String {
        if end <= start {
            return String::new();
        }
        self.page_text
            .chars()
            .enumerate()
            .filter(|(index, _)| *index >= start && *index < end)
            .map(|(_, ch)| ch)
            .collect()
    }

    /// 选区在当前页场景坐标系内的包围盒：`(x, y, w, h)`。
    pub(crate) fn selection_rect(&self, start: usize, end: usize) -> Option<(f32, f32, f32, f32)> {
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for cell in &self.cells {
            if cell.index >= start && cell.index < end {
                min_x = min_x.min(cell.x);
                max_x = max_x.max(cell.x + cell.w);
                min_y = min_y.min(cell.y);
                max_y = max_y.max(cell.y + cell.h);
            }
        }
        if min_x > max_x {
            None
        } else {
            Some((min_x, min_y, max_x - min_x, max_y - min_y))
        }
    }

    pub(crate) fn to_slint_cells(&self) -> Vec<ReaderCharCell> {
        self.cells
            .iter()
            .map(|cell| ReaderCharCell {
                index: cell.index as i32,
                ch: cell.ch.clone().into(),
                x: cell.x,
                y: cell.y,
                w: cell.w,
                h: cell.h,
                line: cell.line as i32,
            })
            .collect()
    }
}

fn distance_sq(cell: &PageCell, px: f32, py: f32) -> f32 {
    let cx = cell.x + cell.w / 2.0;
    let cy = cell.y + cell.h / 2.0;
    (px - cx) * (px - cx) + (py - cy) * (py - cy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_render::{PositionedGlyph, TextLine};

    fn glyph(id: u32, x: f32, advance: f32) -> PositionedGlyph {
        PositionedGlyph {
            glyph_id: id,
            x,
            y: 20.0,
            advance,
            font_slot: 0,
        }
    }

    fn line(text: &str, x: f32, y: f32, start_char: usize) -> TextLine {
        let mut glyphs = Vec::new();
        let mut pen = x;
        for (i, _) in text.chars().enumerate() {
            glyphs.push(glyph(i as u32 + 1, pen, 12.0));
            pen += 12.0;
        }
        TextLine {
            block_idx: 0,
            line_idx: 0,
            x,
            y,
            width: (pen - x).max(0.0),
            height: 20.0,
            baseline: y + 16.0,
            start_char,
            end_char: start_char + text.chars().count(),
            text: text.to_string(),
            font_size: 17.0,
            glyphs,
            synthetic: false,
        }
    }

    fn scene_with_lines() -> PageScene {
        let mut synthetic = line("合成标题", 24.0, 16.0, 0);
        synthetic.synthetic = true;
        PageScene {
            page: 0,
            width: 400.0,
            height: 700.0,
            items: vec![
                PageItem::Line(synthetic),
                PageItem::Line(line("星阅", 24.0, 60.0, 0)),
                PageItem::Line(line("阅读", 24.0, 84.0, 2)),
            ],
        }
    }

    #[test]
    fn geometry_uses_real_scene_coordinates_and_skips_synthetic_title() {
        let geometry = ReaderPageGeometry::from_scene(&scene_with_lines());
        assert_eq!(geometry.page_text, "星阅阅读");
        assert_eq!(geometry.cells.len(), 4);
        assert_eq!(geometry.cells[0].index, 0);
        assert_eq!((geometry.cells[0].x, geometry.cells[0].y), (24.0, 60.0));
        let hit = geometry.cell_at(28.0, 65.0).unwrap();
        assert_eq!(hit.index, 0);
        assert_eq!(hit.ch, "星");
        let second_line = geometry.cell_at(28.0, 90.0).unwrap();
        assert_eq!(second_line.index, 2);
        assert_eq!(second_line.ch, "阅");
    }

    #[test]
    fn selection_text_and_rect_cover_range_across_lines() {
        let geometry = ReaderPageGeometry::from_scene(&scene_with_lines());
        assert_eq!(geometry.selection_text(1, 3), "阅阅");
        let (x, y, w, h) = geometry.selection_rect(0, 4).unwrap();
        assert_eq!((x, y, w, h), (24.0, 60.0, 24.0, 44.0));
        assert!(ReaderPageGeometry::default().cell_at(1.0, 1.0).is_none());
        assert_eq!(geometry.to_slint_cells().len(), 4);
    }
}
