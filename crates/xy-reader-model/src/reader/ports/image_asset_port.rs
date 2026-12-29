use serde::{Deserialize, Serialize};

use crate::SourceCancel;

/// 图片获取请求：URL/显式 base64、防盗链与额外请求头。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageAssetRequest {
    pub url: String,
    #[serde(default)]
    pub referer: String,
    #[serde(default)]
    pub headers: Vec<(String, String)>,
    #[serde(default)]
    pub decode_kind: String,
}

/// 已解码的 RGBA8 图片资源；`content_hash` 用于页图缓存隔离。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageAssetError {
    InvalidUrl,
    TooLarge,
    UnsupportedFormat(String),
    Http(String),
    Decode(String),
    Cancelled,
    Storage(String),
}

impl ImageAssetError {
    /// 面向阅读页/日志的稳定中文提示（不泄漏图片 URL 或 Cookie）。
    pub fn user_message(&self) -> String {
        match self {
            Self::InvalidUrl => "图片地址无效".into(),
            Self::TooLarge => "图片超过大小限制".into(),
            Self::UnsupportedFormat(detail) => {
                if detail.is_empty() {
                    "图片格式不受支持（当前仅支持 PNG）".into()
                } else {
                    format!("图片格式不受支持：{detail}")
                }
            }
            Self::Http(detail) => format!("图片下载失败：{detail}"),
            Self::Decode(detail) => format!("图片解码失败：{detail}"),
            Self::Cancelled => "图片加载已取消".into(),
            Self::Storage(detail) => format!("图片缓存失败：{detail}"),
        }
    }
}

/// 正文图片资源获取/解码端口（CHAIN-05）。
pub trait ImageAssetPort: Send + Sync {
    fn load_image(
        &self,
        request: &ImageAssetRequest,
        cancel: &SourceCancel,
    ) -> Result<DecodedImage, ImageAssetError>;
}
