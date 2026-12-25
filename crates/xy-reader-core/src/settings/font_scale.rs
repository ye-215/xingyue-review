use serde::{Deserialize, Serialize};

pub const FONT_SCALE_SMALL: f32 = 0.9;
pub const FONT_SCALE_NORMAL: f32 = 1.0;
pub const FONT_SCALE_LARGE: f32 = 1.15;

/// 应用全局字体缩放三档；数值固定，不开放任意浮点值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontScale {
    Small,
    #[default]
    Normal,
    Large,
}

impl FontScale {
    pub fn factor(self) -> f32 {
        match self {
            Self::Small => FONT_SCALE_SMALL,
            Self::Normal => FONT_SCALE_NORMAL,
            Self::Large => FONT_SCALE_LARGE,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Normal => "normal",
            Self::Large => "large",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "small" => Some(Self::Small),
            "normal" => Some(Self::Normal),
            "large" => Some(Self::Large),
            _ => None,
        }
    }
}
