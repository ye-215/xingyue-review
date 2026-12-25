//! 阅读页正文字符布局：把 Slint 无法直接命中的 `Text` 拆成逐字单元，
//! 供选区高亮、长按命中与拖动扩选使用（XY-DESIGN-006 §4.8）。

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReaderTextCell {
    pub index: usize,
    pub ch: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub line: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ReaderTextLayout {
    pub cells: Vec<ReaderTextCell>,
    pub width: f32,
    pub font_size: f32,
    pub row_height: f32,
    pub total_height: f32,
    pub char_count: usize,
}

impl ReaderTextLayout {
    pub(crate) fn build(text: &str, width: f32, font_size: f32, line_height: f32) -> Self {
        let width = width.max(40.0);
        let font_size = font_size.max(10.0);
        let row_height = font_size * line_height.max(1.0);
        let mut cells = Vec::new();
        let mut x = 0.0f32;
        let mut y = 0.0f32;
        let mut line = 0usize;
        let mut total_height = row_height;
        let mut char_count = 0usize;
        for (index, ch) in text.chars().enumerate() {
            char_count = index + 1;
            if ch == '\n' {
                x = 0.0;
                y += row_height;
                line += 1;
                total_height = total_height.max(y + row_height);
                continue;
            }
            let w = char_width(ch, font_size);
            if x > 0.0 && x + w > width {
                x = 0.0;
                y += row_height;
                line += 1;
            }
            cells.push(ReaderTextCell {
                index,
                ch: ch.to_string(),
                x,
                y,
                w,
                h: row_height,
                line,
            });
            x += w;
            total_height = total_height.max(y + row_height);
        }
        if text.is_empty() {
            total_height = 0.0;
        }
        Self {
            cells,
            width,
            font_size,
            row_height,
            total_height,
            char_count,
        }
    }

    /// 把文本坐标映射到最近字符（含行尾空白）；空正文返回 None。
    pub(crate) fn cell_at(&self, px: f32, py: f32) -> Option<&ReaderTextCell> {
        if self.cells.is_empty() {
            return None;
        }
        if let Some(cell) = self.cells.iter().find(|cell| {
            px >= cell.x - 2.0
                && px <= cell.x + cell.w + 2.0
                && py >= cell.y
                && py <= cell.y + cell.h
        }) {
            return Some(cell);
        }
        self.cells.iter().min_by(|a, b| {
            let da = distance_sq(a, px, py);
            let db = distance_sq(b, px, py);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    pub(crate) fn selection_text(&self, text: &str, start: usize, end: usize) -> String {
        if end <= start {
            return String::new();
        }
        text.chars()
            .enumerate()
            .filter(|(index, _)| *index >= start && *index < end)
            .map(|(_, ch)| ch)
            .collect()
    }

    /// 选区在正文容器内的包围盒：`(x, y, w, h)`。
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
}

fn char_width(ch: char, font_size: f32) -> f32 {
    match ch {
        ' ' => font_size * 0.38,
        c if c.is_ascii() => {
            if c.is_ascii_uppercase() || c.is_ascii_digit() {
                font_size * 0.62
            } else {
                font_size * 0.56
            }
        }
        _ => font_size,
    }
}

fn distance_sq(cell: &ReaderTextCell, px: f32, py: f32) -> f32 {
    let cx = cell.x + cell.w / 2.0;
    let cy = cell.y + cell.h / 2.0;
    (px - cx) * (px - cx) + (py - cy) * (py - cy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_wide_text_and_maps_pointer_to_cell() {
        let text = "星阅阅读切片";
        let layout = ReaderTextLayout::build(text, 50.0, 20.0, 1.5);
        assert_eq!(layout.cells.len(), 6);
        assert_eq!(layout.char_count, 6);
        assert_eq!(layout.cells[1].line, 0);
        assert_eq!(layout.cells[2].line, 1);
        let hit = layout.cell_at(5.0, 5.0).unwrap();
        assert_eq!(hit.index, 0);
        let hit = layout.cell_at(60.0, 40.0).unwrap();
        assert!(hit.index >= 2);
    }

    #[test]
    fn selection_rect_and_text_cover_multiline_range() {
        let text = "星阅\n阅读";
        let layout = ReaderTextLayout::build(text, 200.0, 20.0, 1.5);
        assert_eq!(layout.cells.len(), 4);
        let (_, y, _, h) = layout.selection_rect(0, 5).unwrap();
        assert!(h > layout.row_height);
        assert!(y.abs() < 0.01);
        assert_eq!(layout.selection_text(text, 0, 2), "星阅");
        assert_eq!(layout.selection_text(text, 0, 4), "星阅\n阅");
        assert_eq!(layout.selection_text(text, 0, 5), "星阅\n阅读");
        assert_eq!(layout.selection_text(text, 2, 2), "");
    }

    #[test]
    fn empty_text_has_no_cells() {
        let layout = ReaderTextLayout::build("", 200.0, 17.0, 1.6);
        assert!(layout.cells.is_empty());
        assert!(layout.cell_at(0.0, 0.0).is_none());
        assert_eq!(layout.total_height, 0.0);
    }
}
