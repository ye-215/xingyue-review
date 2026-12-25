use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 书源阶段（与 COMPAT v0.4 §10.7 对齐）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourcePhase {
    Search,
    Explore,
    Detail,
    Toc,
    Content,
}

/// Legado 书源的星阅内部表示（存储层同时在 `raw_json` 保留原文，用于无损往返）。
/// 字段命名与 XY-COMPAT-001 / Legado 导出保持可映射。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookSource {
    pub url: String,
    pub name: String,
    #[serde(default)]
    pub group_name: Option<String>,
    #[serde(default)]
    pub source_type: i32,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub enabled_explore: bool,
    #[serde(default)]
    pub enabled_cookie_jar: bool,
    #[serde(default)]
    pub sort_order: i64,
    #[serde(default)]
    pub header_json: String,
    #[serde(default)]
    pub login_url: Option<String>,
    #[serde(default)]
    pub login_ui: Option<String>,
    #[serde(default)]
    pub login_check_js: Option<String>,
    #[serde(default)]
    pub cover_decode_js: Option<String>,
    #[serde(default)]
    pub book_url_pattern: Option<String>,
    #[serde(default)]
    pub search_url: Option<String>,
    #[serde(default)]
    pub explore_url: Option<String>,
    #[serde(default)]
    pub rule_search_json: String,
    #[serde(default)]
    pub rule_explore_json: String,
    #[serde(default)]
    pub rule_book_info_json: String,
    #[serde(default)]
    pub rule_toc_json: String,
    #[serde(default)]
    pub rule_content_json: String,
    #[serde(default)]
    pub js_lib: String,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub respond_time: Option<i64>,
    #[serde(default)]
    pub weight: f64,
    #[serde(default)]
    pub last_update_time: i64,
    /// 原始 JSON（含未知字段），导入/导出以它为准。
    #[serde(default)]
    pub raw_json: String,
}

fn default_true() -> bool {
    true
}

impl Default for BookSource {
    fn default() -> Self {
        Self {
            url: String::new(),
            name: String::new(),
            group_name: None,
            source_type: 0,
            enabled: true,
            enabled_explore: false,
            enabled_cookie_jar: false,
            sort_order: 0,
            header_json: String::new(),
            login_url: None,
            login_ui: None,
            login_check_js: None,
            cover_decode_js: None,
            book_url_pattern: None,
            search_url: None,
            explore_url: None,
            rule_search_json: String::new(),
            rule_explore_json: String::new(),
            rule_book_info_json: String::new(),
            rule_toc_json: String::new(),
            rule_content_json: String::new(),
            js_lib: String::new(),
            comment: None,
            respond_time: None,
            weight: 0.0,
            last_update_time: 0,
            raw_json: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookOrigin {
    Online,
    Local,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub id: Option<i64>,
    pub source_url: String,
    pub book_url: String,
    pub name: String,
    pub author: String,
    pub kind: Option<String>,
    pub intro: Option<String>,
    pub cover_path: Option<String>,
    pub toc_url: Option<String>,
    pub latest_chapter_title: Option<String>,
    pub word_count: Option<i64>,
    pub origin: BookOrigin,
    pub local_path: Option<String>,
    pub local_format: Option<String>,
    pub group_id: Option<i64>,
    pub total_chapters: i64,
    pub last_refresh: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chapter {
    pub book_id: i64,
    pub idx: usize,
    pub title: String,
    pub url: String,
    pub base_url: Option<String>,
    pub is_volume: bool,
    pub is_vip: bool,
    pub cached: bool,
}

/// 阅读锚点（XY-SPEC-001 §3）：章节内 0-based Unicode 标量偏移（规范化正文）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub chapter_idx: usize,
    pub char_offset: usize,
}

impl Anchor {
    pub fn new(chapter_idx: usize, char_offset: usize) -> Self {
        Self {
            chapter_idx,
            char_offset,
        }
    }

    /// 将偏移夹到 `[0, chapter_chars]`。
    pub fn clamp(&self, chapter_chars: usize) -> Self {
        Self {
            chapter_idx: self.chapter_idx,
            char_offset: self.char_offset.min(chapter_chars),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub book_id: i64,
    pub anchor: Anchor,
    pub chapter_title: Option<String>,
    pub percent: f64,
    pub updated_at: i64,
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub book_id: i64,
    pub chapter_idx: usize,
    pub char_offset: usize,
    pub excerpt: String,
    pub note: Option<String>,
    pub color: Option<i32>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Bookmark {
    pub fn new(book_id: i64, anchor: &Anchor, excerpt: impl Into<String>, created_at: i64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            book_id,
            chapter_idx: anchor.chapter_idx,
            char_offset: anchor.char_offset,
            excerpt: excerpt.into(),
            note: None,
            color: None,
            created_at,
            updated_at: created_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Highlight {
    pub id: String,
    pub book_id: i64,
    pub chapter_idx: usize,
    pub start_offset: usize,
    pub end_offset: usize,
    pub color: Option<i32>,
    pub note: Option<String>,
    pub excerpt: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplaceScope {
    Title,
    Content,
    All,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplaceRule {
    pub id: Option<i64>,
    pub name: String,
    pub group_name: Option<String>,
    pub pattern: String,
    pub replacement: String,
    pub is_regex: bool,
    pub scope: ReplaceScope,
    pub enabled: bool,
    pub sort_order: i64,
    pub raw_json: String,
}

/// 文本字符长度（Unicode 标量个数），锚点偏移的计量单位。
pub fn char_len(text: &str) -> usize {
    text.chars().count()
}

/// 摘录恢复：在提示偏移 ±window 字符内查找 excerpt；找不到返回 None。
pub fn recover_offset(text: &str, excerpt: &str, hint: usize, window: usize) -> Option<usize> {
    if excerpt.is_empty() {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = excerpt.chars().collect();
    if needle.len() > chars.len() {
        return None;
    }
    let lo = hint
        .saturating_sub(window)
        .min(chars.len().saturating_sub(needle.len()));
    let hi = hint
        .saturating_add(window)
        .min(chars.len().saturating_sub(needle.len()));
    for start in lo..=hi {
        if chars[start..start + needle.len()] == needle[..] {
            return Some(start);
        }
    }
    None
}

/// 模糊匹配窗口（字符）。
pub const EXCERPT_RECOVERY_WINDOW: usize = 200;
