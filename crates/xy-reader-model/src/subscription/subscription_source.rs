use serde::{Deserialize, Serialize};

/// 订阅内容形态：源 kind 支持 article/audio/video/comic；
/// 条目 content_type 额外可能出现 image，统一用同一枚举表达。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubscriptionKind {
    Article,
    Image,
    Audio,
    Video,
    Comic,
}

impl SubscriptionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Article => "article",
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Comic => "comic",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "image" => Self::Image,
            "audio" => Self::Audio,
            "video" => Self::Video,
            "comic" => Self::Comic,
            _ => Self::Article,
        }
    }

    pub fn source_db_value(self) -> &'static str {
        match self {
            Self::Image => "article",
            other => other.as_str(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Article => "文章",
            Self::Image => "图片",
            Self::Audio => "音频",
            Self::Video => "视频",
            Self::Comic => "漫画",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionSource {
    pub id: String,
    pub source_url: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub group_names: Vec<String>,
    pub kind: SubscriptionKind,
    pub is_enabled: bool,
    pub last_update_at: i64,
    pub last_update_status: Option<String>,
    pub last_update_error: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscriptionSourceDraft {
    pub source_url: String,
    pub name: String,
    pub kind: SubscriptionKind,
    pub group_names: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubscriptionSourceWriteOutcome {
    Created,
    Updated,
}
