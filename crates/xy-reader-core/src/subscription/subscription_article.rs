use serde::{Deserialize, Serialize};

use crate::subscription::SubscriptionKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionArticle {
    pub id: String,
    pub source_id: String,
    pub article_key: String,
    pub link: String,
    pub sort_key: String,
    pub title: String,
    pub summary: String,
    pub content: Option<String>,
    pub content_key: Option<String>,
    pub content_type: SubscriptionKind,
    pub cover_url: Option<String>,
    pub media_url: Option<String>,
    pub pub_date: Option<String>,
    pub published_at: Option<i64>,
    pub fetched_at: i64,
    pub updated_at: i64,
    pub group_name: Option<String>,
    pub is_read: bool,
    pub read_progress: i64,
}

/// 抓取端口输出的条目草稿；是否已读/进度由仓库按 article_key 保留。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedArticleDraft {
    pub article_key: String,
    pub link: String,
    pub sort_key: String,
    pub title: String,
    pub summary: String,
    pub content: Option<String>,
    pub content_key: Option<String>,
    pub content_type: SubscriptionKind,
    pub cover_url: Option<String>,
    pub media_url: Option<String>,
    pub pub_date: Option<String>,
    pub published_at: Option<i64>,
    pub group_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionRefreshOutcome {
    pub source_id: String,
    pub fetched_count: usize,
    pub inserted_count: usize,
    pub updated_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveArticleProgressCommand {
    pub article_id: String,
    pub progress: i64,
    pub is_read: bool,
    pub now_ms: i64,
}
