use serde::{Deserialize, Serialize};

use crate::reader::ScriptMode;

fn default_heading_gap_em() -> f32 {
    crate::reader::DEFAULT_HEADING_GAP_EM
}

/// 排版输入规格：来自 `ReaderSettings`，不绑定具体像素视口。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutSpec {
    pub font_size_px: f32,
    pub font_family: String,
    pub line_height: f32,
    pub paragraph_spacing_em: f32,
    pub first_line_indent_em: f32,
    #[serde(default)]
    pub letter_spacing_em: f32,
    #[serde(default = "default_heading_gap_em")]
    pub heading_gap_em: f32,
    /// 显示文字模式（简体/繁体）；仅决定排版前繁简转换目标，不写回原文。
    #[serde(default)]
    pub script_mode: ScriptMode,
    /// 繁简转换开关；默认关闭，关闭时保持原文。
    #[serde(default)]
    pub script_convert: bool,
}

impl Default for LayoutSpec {
    fn default() -> Self {
        Self {
            font_size_px: 17.0,
            font_family: crate::reader::FONT_FAMILY_DEFAULT.to_string(),
            line_height: 1.6,
            paragraph_spacing_em: 0.8,
            first_line_indent_em: 2.0,
            letter_spacing_em: crate::reader::DEFAULT_LETTER_SPACING_EM,
            heading_gap_em: crate::reader::DEFAULT_HEADING_GAP_EM,
            script_mode: ScriptMode::Simplified,
            script_convert: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageSpan {
    pub page_index: usize,
    pub start_offset: i64,
    pub end_offset: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterLayout {
    pub pages: Vec<PageSpan>,
    pub char_count: usize,
}

impl ChapterLayout {
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// 字符偏移命中所在页；等于正文末尾时落到最后一页。
    pub fn page_for_offset(&self, offset: i64) -> usize {
        if self.pages.is_empty() {
            return 0;
        }
        for (index, page) in self.pages.iter().enumerate() {
            if offset >= page.start_offset && offset < page.end_offset {
                return index;
            }
        }
        if offset <= 0 {
            0
        } else {
            self.pages.len() - 1
        }
    }

    pub fn page_span(&self, page_index: usize) -> Option<PageSpan> {
        self.pages.get(page_index).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_layout_spec_json_gets_phase1_defaults() {
        let old = r#"{"font_size_px":18.0,"font_family":"system-default",
            "line_height":1.8,"paragraph_spacing_em":1.0,"first_line_indent_em":1.0}"#;
        let spec: LayoutSpec = serde_json::from_str(old).unwrap();
        assert_eq!(spec.letter_spacing_em, 0.0);
        assert_eq!(spec.heading_gap_em, 1.5);
        assert_eq!(spec.script_mode, ScriptMode::Simplified);
        assert!(!spec.script_convert);
    }
}
