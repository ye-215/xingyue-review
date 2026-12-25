use serde::{Deserialize, Serialize};

/// 书架展示密度；只影响卡片尺寸与间距，不改变书籍数据。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShelfDensity {
    #[default]
    Comfortable,
    Compact,
}

impl ShelfDensity {
    pub fn code(self) -> &'static str {
        match self {
            Self::Comfortable => "comfortable",
            Self::Compact => "compact",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "comfortable" => Some(Self::Comfortable),
            "compact" => Some(Self::Compact),
            _ => None,
        }
    }
}
