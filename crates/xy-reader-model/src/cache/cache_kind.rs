/// 内容缓存分类；仅有 5 类可持久化，`Other` 是未知 kind 的只读聚合兜底。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CacheKind {
    Chapter,
    Image,
    Audio,
    Video,
    Article,
    Other,
}

impl CacheKind {
    /// 概览固定展示顺序：Chapter / Image / Audio / Video / Article / Other。
    pub const ALL: [Self; 6] = [
        Self::Chapter,
        Self::Image,
        Self::Audio,
        Self::Video,
        Self::Article,
        Self::Other,
    ];

    /// 可持久化的 5 类（`Other` 不支持写入或单类清理）。
    pub const PERSISTED: [Self; 5] = [
        Self::Chapter,
        Self::Image,
        Self::Audio,
        Self::Video,
        Self::Article,
    ];

    /// 持久化字符串；`Other` 仅作只读兜底，不支持持久化。
    pub fn as_str(self) -> Option<&'static str> {
        match self {
            Self::Chapter => Some("chapter"),
            Self::Image => Some("image"),
            Self::Audio => Some("audio"),
            Self::Video => Some("video"),
            Self::Article => Some("article"),
            Self::Other => None,
        }
    }

    /// 将数据库中的 kind 映射为领域枚举；未知值统一归 `Other`。
    pub fn from_stored(raw: &str) -> Self {
        match raw {
            "chapter" => Self::Chapter,
            "image" => Self::Image,
            "audio" => Self::Audio,
            "video" => Self::Video,
            "article" => Self::Article,
            _ => Self::Other,
        }
    }

    /// 将 UI/外部字符串代码解析为分类；仅接受规范 6 个代码。
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "chapter" => Some(Self::Chapter),
            "image" => Some(Self::Image),
            "audio" => Some(Self::Audio),
            "video" => Some(Self::Video),
            "article" => Some(Self::Article),
            "other" => Some(Self::Other),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Chapter => "章节",
            Self::Image => "图片",
            Self::Audio => "音频",
            Self::Video => "视频",
            Self::Article => "文章",
            Self::Other => "其他",
        }
    }

    pub fn is_clearable(self) -> bool {
        self.as_str().is_some()
    }
}
