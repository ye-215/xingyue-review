use serde::{Deserialize, Serialize};

use crate::reader::layout::LayoutSpec;

pub const MIN_FONT_SIZE_PX: f32 = 13.0;
pub const MAX_FONT_SIZE_PX: f32 = 28.0;
pub const DEFAULT_FONT_SIZE_PX: f32 = 17.0;
pub const MIN_LINE_HEIGHT: f32 = 1.2;
pub const MAX_LINE_HEIGHT: f32 = 2.2;
pub const DEFAULT_LINE_HEIGHT: f32 = 1.6;
pub const MIN_PARAGRAPH_SPACING_EM: f32 = 0.0;
pub const MAX_PARAGRAPH_SPACING_EM: f32 = 1.5;
pub const DEFAULT_PARAGRAPH_SPACING_EM: f32 = 0.8;
pub const MIN_FIRST_LINE_INDENT_EM: f32 = 0.0;
pub const MAX_FIRST_LINE_INDENT_EM: f32 = 2.0;
pub const DEFAULT_FIRST_LINE_INDENT_EM: f32 = 2.0;
pub const FONT_FAMILY_DEFAULT: &str = "default";
pub const FONT_FAMILY_SERIF: &str = "serif";

fn default_font_size_px() -> f32 {
    DEFAULT_FONT_SIZE_PX
}
fn default_font_family() -> String {
    FONT_FAMILY_DEFAULT.to_string()
}
fn default_line_height() -> f32 {
    DEFAULT_LINE_HEIGHT
}
fn default_paragraph_spacing_em() -> f32 {
    DEFAULT_PARAGRAPH_SPACING_EM
}
fn default_first_line_indent_em() -> f32 {
    DEFAULT_FIRST_LINE_INDENT_EM
}
fn default_page_turn_mode() -> PageTurnMode {
    PageTurnMode::Cover
}
fn default_reading_theme() -> ReadingTheme {
    ReadingTheme::Paper
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageTurnMode {
    Cover,
    Slide,
    Scroll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadingTheme {
    Paper,
    EyeCare,
    Dark,
}

/// E1 阅读设置：持久化模型；范围规整由 `sanitized` 统一完成。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReaderSettings {
    pub font_size_px: f32,
    pub font_family: String,
    pub line_height: f32,
    pub paragraph_spacing_em: f32,
    pub first_line_indent_em: f32,
    pub page_turn_mode: PageTurnMode,
    pub reading_theme: ReadingTheme,
}

impl Default for ReaderSettings {
    fn default() -> Self {
        Self {
            font_size_px: default_font_size_px(),
            font_family: default_font_family(),
            line_height: default_line_height(),
            paragraph_spacing_em: default_paragraph_spacing_em(),
            first_line_indent_em: default_first_line_indent_em(),
            page_turn_mode: default_page_turn_mode(),
            reading_theme: default_reading_theme(),
        }
    }
}

impl ReaderSettings {
    pub fn sanitized(mut self) -> Self {
        self.font_size_px = clamp_or_default(
            self.font_size_px,
            MIN_FONT_SIZE_PX,
            MAX_FONT_SIZE_PX,
            DEFAULT_FONT_SIZE_PX,
        );
        self.line_height = clamp_or_default(
            self.line_height,
            MIN_LINE_HEIGHT,
            MAX_LINE_HEIGHT,
            DEFAULT_LINE_HEIGHT,
        );
        self.paragraph_spacing_em = clamp_or_default(
            self.paragraph_spacing_em,
            MIN_PARAGRAPH_SPACING_EM,
            MAX_PARAGRAPH_SPACING_EM,
            DEFAULT_PARAGRAPH_SPACING_EM,
        );
        self.first_line_indent_em = clamp_or_default(
            self.first_line_indent_em,
            MIN_FIRST_LINE_INDENT_EM,
            MAX_FIRST_LINE_INDENT_EM,
            DEFAULT_FIRST_LINE_INDENT_EM,
        );
        let family = self.font_family.trim().to_ascii_lowercase();
        self.font_family = match family.as_str() {
            FONT_FAMILY_SERIF => FONT_FAMILY_SERIF.to_string(),
            _ => FONT_FAMILY_DEFAULT.to_string(),
        };
        self
    }

    pub fn layout_spec(&self) -> LayoutSpec {
        LayoutSpec {
            font_size_px: self.font_size_px,
            font_family: self.font_family.clone(),
            line_height: self.line_height,
            paragraph_spacing_em: self.paragraph_spacing_em,
            first_line_indent_em: self.first_line_indent_em,
        }
    }

    pub fn font_family_label(&self) -> &'static str {
        match self.font_family.as_str() {
            FONT_FAMILY_SERIF => "宋体",
            _ => "默认",
        }
    }
}

fn clamp_or_default(value: f32, min: f32, max: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_e1_baseline() {
        let settings = ReaderSettings::default();
        assert_eq!(settings.font_size_px, 17.0);
        assert_eq!(settings.font_family, FONT_FAMILY_DEFAULT);
        assert_eq!(settings.line_height, 1.6);
        assert_eq!(settings.paragraph_spacing_em, 0.8);
        assert_eq!(settings.first_line_indent_em, 2.0);
        assert_eq!(settings.page_turn_mode, PageTurnMode::Cover);
        assert_eq!(settings.reading_theme, ReadingTheme::Paper);
    }

    #[test]
    fn sanitize_clamps_out_of_range_values() {
        let settings = ReaderSettings {
            font_size_px: 99.0,
            font_family: "comic".to_string(),
            line_height: 0.1,
            paragraph_spacing_em: 9.0,
            first_line_indent_em: -2.0,
            page_turn_mode: PageTurnMode::Cover,
            reading_theme: ReadingTheme::Dark,
        }
        .sanitized();
        assert_eq!(settings.font_size_px, MAX_FONT_SIZE_PX);
        assert_eq!(settings.font_family, FONT_FAMILY_DEFAULT);
        assert_eq!(settings.line_height, MIN_LINE_HEIGHT);
        assert_eq!(settings.paragraph_spacing_em, MAX_PARAGRAPH_SPACING_EM);
        assert_eq!(settings.first_line_indent_em, MIN_FIRST_LINE_INDENT_EM);
    }
}
