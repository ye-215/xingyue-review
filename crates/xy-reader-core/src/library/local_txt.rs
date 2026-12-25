use serde::{Deserialize, Serialize};

/// 本地 TXT 书的固定来源指纹；阅读正文时据此路由到本地文件适配器。
pub const LOCAL_TXT_SOURCE_KEY: &str = "local-txt";
pub const LOCAL_TXT_SOURCE_NAME: &str = "本地 TXT";
pub const LOCAL_TXT_BOOK_TYPE: &str = "local";

/// TXT 解析出的章节草稿：`start..end` 为解码后 UTF-8 文本的字节区间。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalTxtChapterDraft {
    pub title: String,
    pub is_volume: bool,
    pub start: u64,
    pub end: u64,
}

/// 一次 TXT 解析结果；`title` 取自文件名。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedLocalTxt {
    pub title: String,
    pub encoding: String,
    pub file_len: u64,
    pub chapters: Vec<LocalTxtChapterDraft>,
}

/// 本地文件元数据：记录原始路径、编码与字节长度，正文按章节区间按需读取。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBookFile {
    pub book_id: String,
    pub file_path: String,
    pub encoding: String,
    pub file_len: i64,
}

/// 章节 URL 仅编码解码文本内的字节区间；路径与编码由 `local_book_files` 保存。
pub fn local_txt_chapter_url(start: u64, end: u64) -> String {
    format!("local-txt://chapter/{start}-{end}")
}

pub fn parse_local_txt_chapter_url(url: &str) -> Option<(u64, u64)> {
    let range = url.strip_prefix("local-txt://chapter/")?;
    let (start, end) = range.split_once('-')?;
    let start = start.parse::<u64>().ok()?;
    let end = end.parse::<u64>().ok()?;
    (start < end).then_some((start, end))
}
