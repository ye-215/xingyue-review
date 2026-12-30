//! 真实 RSS/Atom 订阅抓取（M5-3）：在 `xy-reader-net` 内复用 `NetHttpFetcher` 与新订阅解析。
//! 仅处理 `http(s)://` 地址；失败映射为结构化 `SourceFailure`，不携带响应摘要或敏感 URL 查询串。

use std::sync::Arc;

use chrono::{DateTime, Utc};

use xy_reader_model::{
    FeedArticleDraft, FeedFetchPort, FetchedFeed, ReadingError, SourceErrorKind, SourceFailure,
    SourceRequestContext, SubscriptionKind, SubscriptionSource,
};

use super::parse_feed;
use crate::{
    MemoryCookieStore, NetClient, NetConfig, NetError, NetErrorKind, NetHttpFetcher, NetRequest,
    RetryPolicy,
};

const STAGE: &str = "subscription";
const TIMEOUT_MS: u64 = 20_000;
const MAX_ATTEMPTS: u8 = 2;
const MAX_BYTES: usize = 8 * 1024 * 1024;
const ACCEPT: &str = "application/rss+xml, application/atom+xml, application/xml, text/xml, */*";

/// 真实订阅抓取：请求 RSS 2.0 / Atom 1.0 / RDF，解析为条目草稿，交由订阅仓储 Upsert。
pub struct RealFeedFetch {
    http: NetHttpFetcher,
}

impl RealFeedFetch {
    pub fn with_default_http() -> Result<Self, ReadingError> {
        let client = NetClient::new(
            NetConfig::source_compat(),
            Arc::new(MemoryCookieStore::new()),
        )
        .map_err(|error| platform_error(format!("初始化 HTTP 客户端失败：{error}")))?;
        Self::from_client(client)
    }

    pub fn from_client(client: NetClient) -> Result<Self, ReadingError> {
        let http = NetHttpFetcher::new(client)
            .map_err(|error| platform_error(format!("初始化网络适配器失败：{error}")))?;
        Ok(Self { http })
    }
}

impl FeedFetchPort for RealFeedFetch {
    fn fetch_articles(
        &self,
        source: &SubscriptionSource,
    ) -> Result<Vec<FeedArticleDraft>, ReadingError> {
        self.fetch_feed(source).map(|feed| feed.articles)
    }

    fn fetch_feed(&self, source: &SubscriptionSource) -> Result<FetchedFeed, ReadingError> {
        let url = source.source_url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(source_error(
                SourceErrorKind::Unsupported,
                url,
                &source.name,
                "仅支持 http(s) 订阅地址",
                false,
                false,
            ));
        }
        let mut request = NetRequest::get(url.to_string()).with_header("Accept", ACCEPT);
        request.timeout_ms = TIMEOUT_MS;
        request.max_bytes = MAX_BYTES;
        request.enabled_cookie_jar = false;
        request.options.retry = Some(RetryPolicy {
            max_attempts: MAX_ATTEMPTS,
            base_delay_ms: 350,
            max_delay_ms: 5_000,
        });
        let response = self
            .http
            .fetch_net(&request, &SourceRequestContext::default().cancel)
            .map_err(|error| net_failure(&error, url, &source.name))?;
        if !(200..300).contains(&response.status) {
            return Err(http_failure(url, &source.name, response.status));
        }
        let parsed = parse_feed(&response.text).map_err(|error| {
            source_error(
                SourceErrorKind::Parse,
                url,
                &source.name,
                error.to_string(),
                false,
                false,
            )
        })?;
        let title = parsed.title.trim().to_string();
        let articles = map_articles(source, &response.final_url, parsed.articles);
        Ok(FetchedFeed { title, articles })
    }
}

fn map_articles(
    source: &SubscriptionSource,
    base_url: &str,
    articles: Vec<super::ParsedArticle>,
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
            // CHAIN-01：只有 feed 自带全文才写入 content；摘要只留在 summary，打开时再抓文章页。
            let content = if article.has_full_content && !article.content_text.trim().is_empty() {
                Some(article.content_text.trim().to_string())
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

fn resolve_url(base: &str, href: &str) -> String {
    let h = href.trim();
    if h.starts_with("http://") || h.starts_with("https://") {
        return h.to_string();
    }
    if let Ok(b) = url::Url::parse(base) {
        if let Ok(j) = b.join(h) {
            return j.to_string();
        }
    }
    h.to_string()
}

fn platform_error(message: String) -> ReadingError {
    ReadingError::SourceFailed {
        failure: SourceFailure::new(
            SourceErrorKind::Platform,
            STAGE,
            "subscription",
            "订阅",
            message,
        ),
    }
}

fn source_error(
    kind: SourceErrorKind,
    url: &str,
    name: &str,
    message: impl Into<String>,
    retryable: bool,
    timed_out: bool,
) -> ReadingError {
    ReadingError::SourceFailed {
        failure: SourceFailure::new(kind, STAGE, url, name, message)
            .with_request(sanitize_request_url(url))
            .with_retryable(retryable)
            .with_timed_out(timed_out),
    }
}

fn net_failure(error: &NetError, url: &str, name: &str) -> ReadingError {
    let (kind, message, retryable, timed_out) = match &error.kind {
        NetErrorKind::Network => (SourceErrorKind::Network, "网络连接失败", true, false),
        NetErrorKind::Timeout => (SourceErrorKind::Timeout, "请求超时", true, true),
        NetErrorKind::ConnectTimeout => (SourceErrorKind::Timeout, "连接超时", true, true),
        NetErrorKind::Dns => (SourceErrorKind::Network, "域名解析失败", true, false),
        NetErrorKind::Tls => (SourceErrorKind::Network, "TLS 握手失败", false, false),
        NetErrorKind::Proxy => (SourceErrorKind::Network, "代理连接失败", true, false),
        NetErrorKind::Cancelled => (SourceErrorKind::Cancelled, "请求已取消", false, false),
        NetErrorKind::Challenge(_) => (
            SourceErrorKind::Challenge,
            "订阅请求需要站点验证",
            false,
            false,
        ),
        NetErrorKind::RateLimited { .. } => (
            SourceErrorKind::RateLimited,
            "订阅请求过于频繁，请稍后再试",
            true,
            false,
        ),
        NetErrorKind::Unsupported(_) => (
            SourceErrorKind::Unsupported,
            "订阅请求暂不支持该能力",
            false,
            false,
        ),
    };
    source_error(kind, url, name, message, retryable, timed_out)
}

fn http_failure(url: &str, name: &str, status: u16) -> ReadingError {
    let timeout = matches!(status, 408 | 504);
    let kind = if timeout {
        SourceErrorKind::Timeout
    } else {
        SourceErrorKind::Network
    };
    let message = if timeout {
        "请求超时"
    } else {
        "网络连接失败"
    };
    source_error(
        kind,
        url,
        name,
        message,
        timeout || status >= 500 || status == 429,
        timeout,
    )
}

fn sanitize_request_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_fragment = trimmed.split('#').next().unwrap_or("");
    let without_query = without_fragment.split('?').next().unwrap_or("");
    Some(without_query.chars().take(512).collect())
}
