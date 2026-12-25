use serde::{Deserialize, Serialize};

use crate::shared::new_entity_id;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookSourceType {
    #[default]
    Text,
    Audio,
    Video,
    Image,
    Rss,
    Other,
}

impl BookSourceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Image => "image",
            Self::Rss => "rss",
            Self::Other => "other",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "text" => Self::Text,
            "audio" => Self::Audio,
            "video" => Self::Video,
            "image" => Self::Image,
            "rss" => Self::Rss,
            _ => Self::Other,
        }
    }

    /// Legado 书源 `bookSourceType`：0 文本，1 音频，2 图片，3 视频，4 文件/其他。
    pub fn from_legado_code(code: i64) -> Self {
        match code {
            0 => Self::Text,
            1 => Self::Audio,
            2 => Self::Image,
            3 => Self::Video,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "文本",
            Self::Audio => "音频",
            Self::Video => "视频",
            Self::Image => "图片",
            Self::Rss => "RSS",
            Self::Other => "其他",
        }
    }
}

/// 书源领域模型：不包含任何 Legado 原始字段名，兼容映射留在 Data/Adapter。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSource {
    pub id: String,
    pub source_url: String,
    pub name: String,
    pub source_type: BookSourceType,
    pub is_enabled: bool,
    pub is_explore_enabled: bool,
    pub manual_order: i64,
    pub weight: i64,
    pub respond_time_ms: i64,
    pub last_update_at: i64,
    pub book_url_pattern: String,
    pub explore_url: String,
    pub search_url: String,
    pub rule_search_json: Option<String>,
    pub rule_explore_json: Option<String>,
    pub rule_book_info_json: Option<String>,
    pub rule_toc_json: Option<String>,
    pub rule_content_json: Option<String>,
    pub rule_review_json: Option<String>,
    pub header_json: Option<String>,
    pub extra_json: Option<String>,
    pub js_lib: String,
    pub js_lib_enabled: bool,
    pub is_cookie_jar_enabled: bool,
    pub concurrent_rate: Option<i64>,
    pub comment: String,
    pub variable_comment: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl BookSource {
    pub fn is_usable(&self) -> bool {
        self.is_enabled && !self.source_url.trim().is_empty() && !self.name.trim().is_empty()
    }
}

/// 导入草稿：只包含可迁移的源配置，不携带本地用户状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSourceDraft {
    pub source_url: String,
    pub name: String,
    pub source_type: BookSourceType,
    pub is_enabled: bool,
    pub is_explore_enabled: bool,
    pub manual_order: i64,
    pub weight: i64,
    pub respond_time_ms: i64,
    pub last_update_at: i64,
    pub book_url_pattern: String,
    pub explore_url: String,
    pub search_url: String,
    pub rule_search_json: Option<String>,
    pub rule_explore_json: Option<String>,
    pub rule_book_info_json: Option<String>,
    pub rule_toc_json: Option<String>,
    pub rule_content_json: Option<String>,
    pub rule_review_json: Option<String>,
    pub header_json: Option<String>,
    pub extra_json: Option<String>,
    pub js_lib: String,
    pub js_lib_enabled: bool,
    pub is_cookie_jar_enabled: bool,
    pub concurrent_rate: Option<i64>,
    pub comment: String,
    pub variable_comment: String,
    pub group_names: Vec<String>,
}

impl BookSourceDraft {
    pub fn into_source(self, now_ms: i64) -> BookSource {
        BookSource {
            id: new_entity_id(),
            source_url: self.source_url,
            name: self.name,
            source_type: self.source_type,
            is_enabled: self.is_enabled,
            is_explore_enabled: self.is_explore_enabled,
            manual_order: self.manual_order,
            weight: self.weight,
            respond_time_ms: self.respond_time_ms,
            last_update_at: self.last_update_at,
            book_url_pattern: self.book_url_pattern,
            explore_url: self.explore_url,
            search_url: self.search_url,
            rule_search_json: self.rule_search_json,
            rule_explore_json: self.rule_explore_json,
            rule_book_info_json: self.rule_book_info_json,
            rule_toc_json: self.rule_toc_json,
            rule_content_json: self.rule_content_json,
            rule_review_json: self.rule_review_json,
            header_json: self.header_json,
            extra_json: self.extra_json,
            js_lib: self.js_lib,
            js_lib_enabled: self.js_lib_enabled,
            is_cookie_jar_enabled: self.is_cookie_jar_enabled,
            concurrent_rate: self.concurrent_rate,
            comment: self.comment,
            variable_comment: self.variable_comment,
            created_at: now_ms,
            updated_at: now_ms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceListItem {
    pub source: BookSource,
    pub group_names: Vec<String>,
}

/// 书源基础编辑：只允许修改用户可编辑字段；规则主体保持当前值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceEdit {
    pub source_id: String,
    pub name: String,
    pub source_url: String,
    pub comment: String,
    pub is_enabled: bool,
    pub is_explore_enabled: bool,
    pub group_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceImportIssue {
    pub index: usize,
    pub source_url: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceImportBatch {
    pub drafts: Vec<BookSourceDraft>,
    pub issues: Vec<BookSourceImportIssue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookSourceWriteOutcome {
    Imported,
    Updated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceImportSummary {
    pub imported_count: usize,
    pub updated_count: usize,
    pub failed_count: usize,
    pub issues: Vec<BookSourceImportIssue>,
}

impl BookSourceImportSummary {
    pub fn success_count(&self) -> usize {
        self.imported_count + self.updated_count
    }

    pub fn message(&self) -> String {
        let mut text = format!(
            "导入完成：新增 {}，更新 {}，失败 {}",
            self.imported_count, self.updated_count, self.failed_count
        );
        if let Some(issue) = self.issues.first() {
            let suffix = if self.issues.len() > 1 {
                format!("；另有 {} 条问题", self.issues.len() - 1)
            } else {
                String::new()
            };
            text.push_str(&format!(
                "（{}：{}{}）",
                issue.index + 1,
                issue.message,
                suffix
            ));
        }
        text
    }
}
