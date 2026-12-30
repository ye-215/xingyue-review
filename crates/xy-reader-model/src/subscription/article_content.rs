//! 订阅正文提取结果：保留可读文本与按字符锚定的内嵌图片引用（LINUX-005d Phase 2）。

/// 正文内嵌图片引用；`char_offset`/`placeholder_chars` 均为最终文本的 Unicode 标量偏移。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleImageRef {
    /// 会话内稳定标识，不包含图片 URL。
    pub id: String,
    pub url: String,
    pub alt: String,
    pub char_offset: usize,
    pub placeholder_chars: usize,
    /// 与 `ImageAssetRequest.decode_kind` 对齐；data URL 为 `base64`，其余为空。
    pub decode_kind: String,
}

/// 订阅正文内容：纯文本 + 图片引用列表（媒体类/无图文章列表为空）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleContent {
    pub text: String,
    pub images: Vec<ArticleImageRef>,
}

impl ArticleContent {
    pub fn text_only(text: String) -> Self {
        Self {
            text,
            images: Vec::new(),
        }
    }
}
