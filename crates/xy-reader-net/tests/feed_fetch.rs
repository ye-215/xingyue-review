//! M5-3：`xy-reader-net::feed::RealFeedFetch` 真实 HTTP 抓取行为（本地回环，无外网）。
mod support;

use std::sync::Arc;
use std::time::Duration;

use support::{header_value, response, TestServer};
use xy_reader_model::{
    FeedFetchPort, ReadingError, SourceErrorKind, SubscriptionKind, SubscriptionSource,
};
use xy_reader_net::feed::RealFeedFetch;
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig};

const RSS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel><title>本地订阅</title><link>https://example.com</link>
<item><title>文章一</title><link>/post/1</link><guid>g-1</guid>
<pubDate>Tue, 22 Dec 2026 08:00:00 +0800</pubDate><description>摘要一</description></item>
<item><title></title><link>/post/2</link><description>摘要二</description></item>
</channel></rss>"#;

fn source(url: &str, kind: SubscriptionKind) -> SubscriptionSource {
    SubscriptionSource {
        id: "s-1".to_string(),
        source_url: url.to_string(),
        name: "本地测试订阅".to_string(),
        icon_url: None,
        group_names: vec![],
        kind,
        is_enabled: true,
        last_update_at: 0,
        last_update_status: None,
        last_update_error: None,
        created_at: 0,
        updated_at: 0,
    }
}

fn fetch_for() -> RealFeedFetch {
    let client =
        NetClient::new(NetConfig::default(), Arc::new(MemoryCookieStore::new())).expect("client");
    RealFeedFetch::from_client(client).expect("feed fetch")
}

#[test]
fn fetches_parses_and_resolves_relative_links() {
    let server = TestServer::spawn(1, move |_i, _req| {
        (
            Duration::ZERO,
            response(
                200,
                &[("Content-Type", "application/rss+xml; charset=utf-8")],
                RSS.as_bytes(),
            ),
        )
    });
    let url = server.url("/feed.xml?token=secret#frag");
    let result = fetch_for()
        .fetch_articles(&source(&url, SubscriptionKind::Image))
        .expect("feed fetch should succeed");
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with("GET /feed.xml?token=secret HTTP/1.1"));
    let accept = header_value(&requests[0], "Accept").unwrap_or_default();
    assert!(accept.contains("application/rss+xml"));

    assert_eq!(result.len(), 2);
    assert_eq!(result[0].article_key, "g-1");
    assert_eq!(result[0].title, "文章一");
    assert_eq!(
        result[0].link,
        "http://127.0.0.1:".to_string() + &server.port.to_string() + "/post/1"
    );
    assert_eq!(result[0].sort_key, "0000");
    assert_eq!(result[0].pub_date.as_deref(), Some("2026-12-22"));
    // CHAIN-01：summary 不再回退写入 content，避免把摘要当全文。
    assert_eq!(result[0].content, None);
    // Image 源按旧行为映射为 Article 内容类型。
    assert_eq!(result[0].content_type, SubscriptionKind::Article);
    assert_eq!(result[1].title, "无标题文章 2");
    assert_eq!(
        result[1].article_key, "/post/2",
        "无 guid 时保留原始 link 作为 article_key"
    );
}

#[test]
fn fetch_feed_returns_channel_title_for_source_name_backfill() {
    let server = TestServer::spawn(1, move |_i, _req| {
        (
            Duration::ZERO,
            response(
                200,
                &[("Content-Type", "application/rss+xml; charset=utf-8")],
                RSS.as_bytes(),
            ),
        )
    });
    let url = server.url("/feed.xml");
    let feed = fetch_for()
        .fetch_feed(&source(&url, SubscriptionKind::Article))
        .expect("feed fetch should succeed");
    assert_eq!(feed.title, "本地订阅");
    assert_eq!(feed.articles.len(), 2);
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn http_failure_is_safe_and_4xx_not_retried() {
    let server = TestServer::spawn(1, |_i, _req| {
        (Duration::ZERO, response(404, &[], b"not found"))
    });
    let http_url = server.url("/missing?key=topsecret");
    let http_err = fetch_for()
        .fetch_articles(&source(&http_url, SubscriptionKind::Article))
        .expect_err("404 should fail");
    match http_err {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Network);
            assert_eq!(failure.message, "网络连接失败");
            let request = failure.request.as_deref().unwrap_or_default();
            assert!(
                request.starts_with("http://127.0.0.1:"),
                "request={request}"
            );
            assert!(request.ends_with("/missing"), "query stripped");
            assert!(!request.contains("topsecret"));
            assert!(!failure.message.contains("topsecret"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert_eq!(server.requests().len(), 1, "4xx is not retried");
}

#[test]
fn parse_failure_is_safe_and_not_retried() {
    let server = TestServer::spawn(1, |_i, _req| {
        (
            Duration::ZERO,
            response(200, &[("Content-Type", "application/xml")], b"<rss><broken"),
        )
    });
    let xml_url = server.url("/bad.xml");
    let parse_err = fetch_for()
        .fetch_articles(&source(&xml_url, SubscriptionKind::Article))
        .expect_err("bad xml should fail");
    match parse_err {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Parse);
            assert!(failure.message.contains("订阅 XML 解析失败"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert_eq!(server.requests().len(), 1, "parse failure is not retried");
}

#[test]
fn rejects_non_http_scheme_without_network() {
    let err = fetch_for()
        .fetch_articles(&source("file:///etc/passwd", SubscriptionKind::Article))
        .expect_err("file scheme must be rejected");
    match err {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Unsupported);
            assert!(failure.message.contains("http(s)"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}
