//! 真实 RSS/Atom 订阅抓取适配器（P4）：复用旧 `xy-net` HTTP 与 `parse_feed`，映射为 `FeedFetchPort`。
//!
//! 只处理 `http(s)://` 订阅地址；`fixture://*` 由 Host 路由器交给 `FixtureFeedFetch`。
//! 失败返回 `ReadingError::SourceFailed`（带可读原因），`RefreshSubscription` 会保留旧条目与已读/进度。

use chrono::{DateTime, Utc};
use xy_net::{parse_feed, resolve_url, HttpClient, HttpRequest};
use xy_reader_model::{
    FeedArticleDraft, FeedFetchPort, ReadingError, SourceErrorKind, SourceFailure,
    SubscriptionKind, SubscriptionSource,
};

use super::errors::{map_xy_error, sanitize_request_url};

const STAGE: &str = "subscription";
const DEFAULT_TIMEOUT_SECS: u64 = 20;
const MAX_ATTEMPTS: u8 = 2;
const MAX_BYTES: usize = 8 * 1024 * 1024;

/// 真实订阅抓取：请求 RSS 2.0 / Atom 1.0 / RDF，解析为条目草稿，交由订阅仓储 Upsert。
pub struct RealFeedFetch {
    http: HttpClient,
}

impl RealFeedFetch {
    pub fn with_default_http() -> Result<Self, ReadingError> {
        let http = HttpClient::new().map_err(|error| ReadingError::SourceFailed {
            failure: SourceFailure::new(
                SourceErrorKind::Platform,
                STAGE,
                "subscription",
                "订阅",
                format!("初始化 HTTP 客户端失败：{error}"),
            ),
        })?;
        Ok(Self::with_http(http))
    }

    pub(crate) fn with_http(http: HttpClient) -> Self {
        Self { http }
    }
}

impl FeedFetchPort for RealFeedFetch {
    fn fetch_articles(
        &self,
        source: &SubscriptionSource,
    ) -> Result<Vec<FeedArticleDraft>, ReadingError> {
        let url = source.source_url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(ReadingError::SourceFailed {
                failure: SourceFailure::new(
                    SourceErrorKind::Unsupported,
                    STAGE,
                    url,
                    &source.name,
                    "仅支持 http(s) 订阅地址",
                ),
            });
        }
        let mut request = HttpRequest::get(url.to_string())
            .header(
                "Accept",
                "application/rss+xml, application/atom+xml, application/xml, text/xml, */*",
            )
            .timeout_secs(DEFAULT_TIMEOUT_SECS)
            .max_attempts(MAX_ATTEMPTS);
        request.max_bytes = MAX_BYTES;
        let response = self
            .http
            .fetch(&request)
            .map_err(|error| ReadingError::SourceFailed {
                failure: map_xy_error(&error, url, &source.name, STAGE, false),
            })?;
        if !response.is_success() {
            let failure = http_failure(url, &source.name, response.status);
            return Err(ReadingError::SourceFailed { failure });
        }
        let parsed = parse_feed(&response.text).map_err(|error| ReadingError::SourceFailed {
            failure: map_xy_error(&error, url, &source.name, STAGE, false),
        })?;
        Ok(map_articles(source, &response.final_url, parsed.articles))
    }
}

fn map_articles(
    source: &SubscriptionSource,
    base_url: &str,
    articles: Vec<xy_net::ParsedArticle>,
) -> Vec<FeedArticleDraft> {
    let content_type = match source.kind {
        SubscriptionKind::Image => SubscriptionKind::Article,
        other => other,
    };
    articles
        .into_iter()
        .enumerate()
        .map(|(index, article)| {
            let link = if article.url.trim().is_empty() {
                base_url.to_string()
            } else {
                resolve_url(base_url, article.url.trim())
            };
            let published_at = (article.published_at > 0).then_some(article.published_at);
            let pub_date = published_at.and_then(|millis| {
                DateTime::<Utc>::from_timestamp_millis(millis)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
            });
            let content = if !article.content_text.trim().is_empty() {
                Some(article.content_text.trim().to_string())
            } else if !article.summary.trim().is_empty() {
                Some(article.summary.trim().to_string())
            } else {
                None
            };
            FeedArticleDraft {
                article_key: article.guid,
                link,
                sort_key: format!("{:04}", index),
                title: if article.title.trim().is_empty() {
                    format!("无标题文章 {}", index + 1)
                } else {
                    article.title.trim().to_string()
                },
                summary: article.summary.trim().to_string(),
                content,
                content_key: None,
                content_type,
                cover_url: None,
                media_url: None,
                pub_date,
                published_at,
                group_name: None,
            }
        })
        .collect()
}

fn http_failure(url: &str, source_name: &str, status: u16) -> SourceFailure {
    let timeout = matches!(status, 408 | 504);
    let kind = if timeout {
        SourceErrorKind::Timeout
    } else {
        SourceErrorKind::Network
    };
    SourceFailure::new(kind, STAGE, url, source_name, format!("HTTP {status}"))
        .with_request(sanitize_request_url(url))
        .with_retryable(timeout || status >= 500 || status == 429)
        .with_timed_out(timeout)
}
