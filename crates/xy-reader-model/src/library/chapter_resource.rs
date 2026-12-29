use serde::{Deserialize, Serialize};

/// 章节正文内嵌图片引用（CHAIN-05）：`anchor_char` 以章节清理后正文的 Unicode 标量偏移计。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterImageRef {
    pub id: String,
    pub anchor_char: usize,
    pub url: String,
    #[serde(default)]
    pub alt: String,
    #[serde(default = "default_width_ratio")]
    pub width_ratio: f32,
    #[serde(default)]
    pub height_over_width: f32,
    #[serde(default)]
    pub referer: String,
    #[serde(default)]
    pub headers: Vec<(String, String)>,
    /// 显式解码提示：空串或 `base64`（配合 `data:image/...;base64,`）。
    #[serde(default)]
    pub decode_kind: String,
}

fn default_width_ratio() -> f32 {
    1.0
}

/// 源适配器返回的章节内容：正文文本 + 图片引用 + 资源诊断。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FetchedChapterContent {
    pub text: String,
    pub images: Vec<ChapterImageRef>,
    pub diagnostics: Vec<String>,
}
