use serde::{Deserialize, Serialize};

use crate::settings::{FontScale, ShelfDensity, ThemeMode};
use crate::ReadingError;

pub const APPEARANCE_SETTINGS_VERSION: u32 = 1;

fn default_version() -> u32 {
    APPEARANCE_SETTINGS_VERSION
}

fn default_show_covers() -> bool {
    true
}

/// 应用外观设置（P1 基础子集）：独立持久化于 `app_settings["appearance.settings"]`。
///
/// 与 `ReaderSettings` 互不覆盖：阅读正文主题/字号/行距仍只由 `ReaderSettings` 决定。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub version: u32,
    pub theme_mode: ThemeMode,
    pub font_scale: FontScale,
    pub show_covers: bool,
    pub shelf_density: ShelfDensity,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            version: default_version(),
            theme_mode: ThemeMode::default(),
            font_scale: FontScale::default(),
            show_covers: default_show_covers(),
            shelf_density: ShelfDensity::default(),
        }
    }
}

impl AppearanceSettings {
    /// 校验版本与字段；未知版本/非法档位/类型错误必须返回 `InvalidInput`，不静默回落默认值。
    pub fn validated(self) -> Result<Self, ReadingError> {
        if self.version != APPEARANCE_SETTINGS_VERSION {
            return Err(ReadingError::InvalidInput(format!(
                "不支持的外观设置版本：{}",
                self.version
            )));
        }
        Ok(self)
    }

    /// 从持久化 JSON 解析：缺字段用默认值；版本不符或字段类型/枚举非法返回 `InvalidInput`。
    pub fn from_json(raw: &str) -> Result<Self, ReadingError> {
        let parsed = serde_json::from_str::<Self>(raw)
            .map_err(|error| ReadingError::InvalidInput(format!("外观设置 JSON 无效：{error}")))?;
        parsed.validated()
    }

    /// 序列化持久化 JSON（带 `version: 1`）。
    pub fn to_json(&self) -> Result<String, ReadingError> {
        let validated = self.clone().validated()?;
        serde_json::to_string(&validated)
            .map_err(|error| ReadingError::Storage(format!("序列化外观设置失败：{error}")))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{resolve_dark_mode, SystemTheme};

    #[test]
    fn defaults_match_vs19_baseline() {
        let settings = AppearanceSettings::default();
        assert_eq!(settings.version, 1);
        assert_eq!(settings.theme_mode, ThemeMode::System);
        assert_eq!(settings.font_scale, FontScale::Normal);
        assert!(settings.show_covers);
        assert_eq!(settings.shelf_density, ShelfDensity::Comfortable);
        assert_eq!(FontScale::Small.factor(), 0.9);
        assert_eq!(FontScale::Normal.factor(), 1.0);
        assert_eq!(FontScale::Large.factor(), 1.15);
    }

    #[test]
    fn json_roundtrip_keeps_version_and_values() {
        let settings = AppearanceSettings {
            version: 1,
            theme_mode: ThemeMode::Dark,
            font_scale: FontScale::Large,
            show_covers: false,
            shelf_density: ShelfDensity::Compact,
        };
        let json = settings.to_json().expect("serialize");
        assert!(json.contains("\"version\":1"));
        assert!(json.contains("\"theme_mode\":\"dark\""));
        let parsed = AppearanceSettings::from_json(&json).expect("parse");
        assert_eq!(parsed, settings);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let parsed = AppearanceSettings::from_json(r#"{"theme_mode":"light"}"#).expect("parse");
        assert_eq!(parsed.version, 1);
        assert_eq!(parsed.theme_mode, ThemeMode::Light);
        assert_eq!(parsed.font_scale, FontScale::Normal);
        assert!(parsed.show_covers);
        assert_eq!(parsed.shelf_density, ShelfDensity::Comfortable);
    }

    #[test]
    fn unknown_version_is_rejected() {
        let error = AppearanceSettings::from_json(r#"{"version":2,"theme_mode":"dark"}"#)
            .expect_err("version 2 must fail");
        assert!(matches!(error, ReadingError::InvalidInput(_)));
    }

    #[test]
    fn invalid_enum_and_type_are_rejected() {
        assert!(matches!(
            AppearanceSettings::from_json(r#"{"font_scale":"huge"}"#),
            Err(ReadingError::InvalidInput(_))
        ));
        assert!(matches!(
            AppearanceSettings::from_json(r#"{"show_covers":"yes"}"#),
            Err(ReadingError::InvalidInput(_))
        ));
        assert!(matches!(
            AppearanceSettings::from_json("not json"),
            Err(ReadingError::InvalidInput(_))
        ));
    }

    #[test]
    fn system_mode_mapping_never_guesses_unknown() {
        assert!(resolve_dark_mode(ThemeMode::System, SystemTheme::Dark));
        assert!(!resolve_dark_mode(ThemeMode::System, SystemTheme::Light));
        assert!(!resolve_dark_mode(ThemeMode::System, SystemTheme::Unknown));
        assert!(resolve_dark_mode(ThemeMode::Dark, SystemTheme::Light));
        assert!(!resolve_dark_mode(ThemeMode::Light, SystemTheme::Dark));
    }
}
