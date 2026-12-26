//! 成功响应（非挑战/非重试耗尽）的纯类型；不泄漏 reqwest 类型。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetResponse {
    pub status: u16,
    pub final_url: String,
    pub text: String,
    pub headers: Vec<(String, String)>,
    pub content_type: String,
    pub charset: String,
    pub bytes: usize,
    /// 原始响应体字节；二进制下载（如字体文件）使用，文本字段仍按原逻辑解码。
    pub raw_bytes: Vec<u8>,
    pub truncated: bool,
}

impl NetResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}
