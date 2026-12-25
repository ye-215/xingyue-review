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
    pub truncated: bool,
}

impl NetResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}
