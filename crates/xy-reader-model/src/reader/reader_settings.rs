use serde::{Deserialize, Deserializer, Serialize};

use crate::reader::layout::LayoutSpec;

pub const MIN_FONT_SIZE_PX: f32 = 13.0;
pub const MAX_FONT_SIZE_PX: f32 = 28.0;
pub const DEFAULT_FONT_SIZE_PX: f32 = 17.0;
pub const MIN_LINE_HEIGHT: f32 = 1.0;
pub const MAX_LINE_HEIGHT: f32 = 3.0;
pub const DEFAULT_LINE_HEIGHT: f32 = 1.6;
pub const MIN_PARAGRAPH_SPACING_EM: f32 = 0.0;
pub const MAX_PARAGRAPH_SPACING_EM: f32 = 3.0;
/// 与整合原型 `XY-DESIGN-006` 阅读排版默认值一致（0.50em）；旧数据仍按 sanitized 保留合法值。
pub const DEFAULT_PARAGRAPH_SPACING_EM: f32 = 0.5;
pub const MIN_FIRST_LINE_INDENT_EM: f32 = 0.0;
pub const MAX_FIRST_LINE_INDENT_EM: f32 = 2.0;
pub const DEFAULT_FIRST_LINE_INDENT_EM: f32 = 2.0;
pub const MIN_LETTER_SPACING_EM: f32 = 0.0;
pub const MAX_LETTER_SPACING_EM: f32 = 0.5;
pub const DEFAULT_LETTER_SPACING_EM: f32 = 0.0;
pub const MIN_HEADING_GAP_EM: f32 = 1.0;
pub const MAX_HEADING_GAP_EM: f32 = 2.0;
pub const DEFAULT_HEADING_GAP_EM: f32 = 1.5;

/// 字体逻辑 ID：默认系统字体（离线可用，也是唯一缺字回退字体）。
pub const FONT_FAMILY_SYSTEM_DEFAULT: &str = "system-default";
/// 字体逻辑 ID：思源宋体 SC 地区子集（按需下载）。
pub const FONT_FAMILY_SOURCE_HAN_SERIF_CN: &str = "builtin:source-han-serif-cn";
/// 字体逻辑 ID：霞鹜文楷 GB（按需下载）。
pub const FONT_FAMILY_LXGW_WENKAI_GB: &str = "builtin:lxgw-wenkai-gb";
/// 字体逻辑 ID：霞鹜文楷屏幕版 GB（按需下载）。
pub const FONT_FAMILY_LXGW_WENKAI_GB_SCREEN: &str = "builtin:lxgw-wenkai-gb-screen";
pub const FONT_FAMILY_DEFAULT: &str = FONT_FAMILY_SYSTEM_DEFAULT;
pub const FONT_FAMILY_SERIF: &str = FONT_FAMILY_SOURCE_HAN_SERIF_CN;
pub const LEGACY_FONT_FAMILY_DEFAULT: &str = "default";
pub const LEGACY_FONT_FAMILY_SERIF: &str = "serif";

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
fn default_letter_spacing_em() -> f32 {
    DEFAULT_LETTER_SPACING_EM
}
fn default_script_mode() -> ScriptMode {
    ScriptMode::Simplified
}
fn default_page_turn_mode() -> PageTurnMode {
    PageTurnMode::Cover
}
fn default_view_mode() -> ReaderViewMode {
    ReaderViewMode::Single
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

/// 阅读页视图模式：单页 / 双页并排（XY-PLAN-026）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReaderViewMode {
    #[default]
    Single,
    Double,
}

impl<'de> Deserialize<'de> for ReaderViewMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.trim().to_ascii_lowercase().as_str() {
            "double" => ReaderViewMode::Double,
            "single" => ReaderViewMode::Single,
            // 旧配置/未来值不拖垮整份 ReaderSettings；未知视图模式按默认单页处理。
            _ => ReaderViewMode::Single,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadingTheme {
    Paper,
    EyeCare,
    Dark,
    /// 豆沙：低饱和暖粉纸面（XY-PLAN-016 Phase 6A 阅读主题之一）。
    Bean,
}

/// 繁简显示模式；转换开关关闭时不影响原文。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptMode {
    #[default]
    Simplified,
    Traditional,
}

impl<'de> Deserialize<'de> for ScriptMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.trim().to_ascii_lowercase().as_str() {
            "traditional" => ScriptMode::Traditional,
            "simplified" => ScriptMode::Simplified,
            // 旧配置/未来值不拖垮整份 ReaderSettings；未知模式按默认简体处理。
            _ => ScriptMode::Simplified,
        })
    }
}

fn deserialize_script_mode<'de, D>(deserializer: D) -> Result<ScriptMode, D::Error>
where
    D: Deserializer<'de>,
{
    ScriptMode::deserialize(deserializer)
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
    pub letter_spacing_em: f32,
    #[serde(deserialize_with = "deserialize_script_mode")]
    pub script_mode: ScriptMode,
    pub script_convert: bool,
    pub page_turn_mode: PageTurnMode,
    pub reading_theme: ReadingTheme,
    /// 视图模式（单页/双页）；上下滚动模式始终单页显示，但保存值保持。
    #[serde(default = "default_view_mode")]
    pub view_mode: ReaderViewMode,
    /// 仅双页视图生效：隐藏页缝（装饰层，不改分页）。
    #[serde(default)]
    pub hide_page_seam: bool,
    /// 仅双页视图生效：隐藏纸张边界（装饰层，不改分页）。
    #[serde(default)]
    pub hide_page_border: bool,
}

impl Default for ReaderSettings {
    fn default() -> Self {
        Self {
            font_size_px: default_font_size_px(),
            font_family: default_font_family(),
            line_height: default_line_height(),
            paragraph_spacing_em: default_paragraph_spacing_em(),
            first_line_indent_em: default_first_line_indent_em(),
            letter_spacing_em: default_letter_spacing_em(),
            script_mode: default_script_mode(),
            script_convert: false,
            page_turn_mode: default_page_turn_mode(),
            reading_theme: default_reading_theme(),
            view_mode: default_view_mode(),
            hide_page_seam: false,
            hide_page_border: false,
        }
    }
}

/// 将持久化字体值规整为逻辑 ID：兼容旧 `default`/`serif`，保留 `imported:*`，
/// 未知裸字体名回退系统默认；字体是否可用由注册表/平台解析负责。
pub fn normalize_font_family_id(raw: &str) -> String {
    let value = raw.trim().to_ascii_lowercase();
    match value.as_str() {
        "" | LEGACY_FONT_FAMILY_DEFAULT | FONT_FAMILY_SYSTEM_DEFAULT => {
            FONT_FAMILY_SYSTEM_DEFAULT.to_string()
        }
        LEGACY_FONT_FAMILY_SERIF | FONT_FAMILY_SOURCE_HAN_SERIF_CN => {
            FONT_FAMILY_SOURCE_HAN_SERIF_CN.to_string()
        }
        FONT_FAMILY_LXGW_WENKAI_GB => FONT_FAMILY_LXGW_WENKAI_GB.to_string(),
        FONT_FAMILY_LXGW_WENKAI_GB_SCREEN => FONT_FAMILY_LXGW_WENKAI_GB_SCREEN.to_string(),
        _ if value.starts_with("imported:") && value.len() > "imported:".len() => value,
        _ => FONT_FAMILY_SYSTEM_DEFAULT.to_string(),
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
        self.letter_spacing_em = clamp_or_default(
            self.letter_spacing_em,
            MIN_LETTER_SPACING_EM,
            MAX_LETTER_SPACING_EM,
            DEFAULT_LETTER_SPACING_EM,
        );
        self.font_family = normalize_font_family_id(&self.font_family);
        self
    }

    pub fn layout_spec(&self) -> LayoutSpec {
        LayoutSpec {
            font_size_px: self.font_size_px,
            font_family: self.font_family.clone(),
            line_height: self.line_height,
            paragraph_spacing_em: self.paragraph_spacing_em,
            first_line_indent_em: self.first_line_indent_em,
            letter_spacing_em: self.letter_spacing_em,
            heading_gap_em: DEFAULT_HEADING_GAP_EM,
            script_mode: self.script_mode,
            script_convert: self.script_convert,
        }
    }

    pub fn font_family_label(&self) -> &'static str {
        match self.font_family.as_str() {
            FONT_FAMILY_SOURCE_HAN_SERIF_CN => "思源宋体",
            FONT_FAMILY_LXGW_WENKAI_GB => "霞鹜文楷",
            FONT_FAMILY_LXGW_WENKAI_GB_SCREEN => "霞鹜文楷屏幕版",
            _ if self.font_family.starts_with("imported:") => "导入字体",
            _ => "系统默认",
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
    fn defaults_match_phase1_contract() {
        let settings = ReaderSettings::default();
        assert_eq!(settings.font_size_px, 17.0);
        assert_eq!(settings.font_family, FONT_FAMILY_SYSTEM_DEFAULT);
        assert_eq!(settings.line_height, 1.6);
        assert_eq!(settings.paragraph_spacing_em, 0.5);
        assert_eq!(settings.first_line_indent_em, 2.0);
        assert_eq!(settings.letter_spacing_em, 0.0);
        assert_eq!(settings.script_mode, ScriptMode::Simplified);
        assert!(!settings.script_convert);
        assert_eq!(settings.view_mode, ReaderViewMode::Single);
        assert!(!settings.hide_page_seam);
        assert!(!settings.hide_page_border);
        assert_eq!(settings.page_turn_mode, PageTurnMode::Cover);
        assert_eq!(settings.reading_theme, ReadingTheme::Paper);
        assert_eq!(settings.view_mode, ReaderViewMode::Single);
        assert!(!settings.hide_page_seam);
        assert!(!settings.hide_page_border);
    }

    #[test]
    fn sanitize_clamps_new_and_existing_ranges() {
        let settings = ReaderSettings {
            font_size_px: 99.0,
            font_family: "comic".to_string(),
            line_height: 0.1,
            paragraph_spacing_em: 9.0,
            first_line_indent_em: -2.0,
            letter_spacing_em: 9.0,
            script_mode: ScriptMode::Traditional,
            script_convert: true,
            page_turn_mode: PageTurnMode::Cover,
            reading_theme: ReadingTheme::Dark,
            view_mode: ReaderViewMode::Double,
            hide_page_seam: true,
            hide_page_border: true,
        }
        .sanitized();
        assert_eq!(settings.font_size_px, MAX_FONT_SIZE_PX);
        assert_eq!(settings.font_family, FONT_FAMILY_SYSTEM_DEFAULT);
        assert_eq!(settings.line_height, MIN_LINE_HEIGHT);
        assert_eq!(settings.paragraph_spacing_em, MAX_PARAGRAPH_SPACING_EM);
        assert_eq!(settings.first_line_indent_em, MIN_FIRST_LINE_INDENT_EM);
        assert_eq!(settings.letter_spacing_em, MAX_LETTER_SPACING_EM);
        assert_eq!(settings.script_mode, ScriptMode::Traditional);
        assert!(settings.script_convert);
        assert_eq!(settings.view_mode, ReaderViewMode::Double);
        assert!(settings.hide_page_seam);
        assert!(settings.hide_page_border);
    }

    #[test]
    fn legacy_and_imported_font_ids_are_normalized_without_clobbering() {
        for (raw, expected) in [
            (LEGACY_FONT_FAMILY_DEFAULT, FONT_FAMILY_SYSTEM_DEFAULT),
            (LEGACY_FONT_FAMILY_SERIF, FONT_FAMILY_SOURCE_HAN_SERIF_CN),
            ("serif", FONT_FAMILY_SOURCE_HAN_SERIF_CN),
            ("builtin:lxgw-wenkai-gb", FONT_FAMILY_LXGW_WENKAI_GB),
            (
                "builtin:lxgw-wenkai-gb-screen",
                FONT_FAMILY_LXGW_WENKAI_GB_SCREEN,
            ),
            ("imported:abc123", "imported:abc123"),
            (" IMPORTED:ABC123 ", "imported:abc123"),
            ("unknown-family", FONT_FAMILY_SYSTEM_DEFAULT),
        ] {
            let settings = ReaderSettings {
                font_family: raw.to_string(),
                ..ReaderSettings::default()
            }
            .sanitized();
            assert_eq!(settings.font_family, expected, "raw={raw}");
        }
    }

    #[test]
    fn old_json_missing_fields_and_unknown_values_remain_loadable() {
        let old = r#"{"font_size_px":18.0,"font_family":"default","line_height":1.8,
            "paragraph_spacing_em":1.0,"first_line_indent_em":1.0,
            "page_turn_mode":"slide","reading_theme":"dark"}"#;
        let settings: ReaderSettings = serde_json::from_str(old).unwrap();
        let settings = settings.sanitized();
        assert_eq!(settings.font_size_px, 18.0);
        assert_eq!(settings.font_family, FONT_FAMILY_SYSTEM_DEFAULT);
        assert_eq!(settings.letter_spacing_em, 0.0);
        assert_eq!(settings.script_mode, ScriptMode::Simplified);
        assert!(!settings.script_convert);
        assert_eq!(settings.view_mode, ReaderViewMode::Single);
        assert!(!settings.hide_page_seam);
        assert!(!settings.hide_page_border);

        let legacy_serif =
            r#"{"font_family":"serif","script_mode":"future_mode","script_convert":true}"#;
        let settings: ReaderSettings = serde_json::from_str(legacy_serif).unwrap();
        let settings = settings.sanitized();
        assert_eq!(settings.font_family, FONT_FAMILY_SOURCE_HAN_SERIF_CN);
        assert_eq!(settings.script_mode, ScriptMode::Simplified);
        assert!(settings.script_convert);
        let future_view = r#"{"view_mode":"triple","hide_page_seam":true,"hide_page_border":true}"#;
        let settings: ReaderSettings = serde_json::from_str(future_view).unwrap();
        assert_eq!(settings.view_mode, ReaderViewMode::Single);
        assert!(settings.hide_page_seam);
        assert!(settings.hide_page_border);
    }

    #[test]
    fn layout_spec_carries_letter_spacing_and_heading_gap() {
        let settings = ReaderSettings {
            letter_spacing_em: 0.25,
            font_family: FONT_FAMILY_SOURCE_HAN_SERIF_CN.to_string(),
            ..ReaderSettings::default()
        }
        .sanitized();
        let spec = settings.layout_spec();
        assert_eq!(spec.letter_spacing_em, 0.25);
        assert_eq!(spec.heading_gap_em, DEFAULT_HEADING_GAP_EM);
        assert_eq!(spec.font_family, FONT_FAMILY_SOURCE_HAN_SERIF_CN);
        assert_eq!(settings.font_family_label(), "思源宋体");
    }
}
