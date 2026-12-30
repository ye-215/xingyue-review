//! CHAIN-01：真实订阅正文抓取与保守抽取（本地回环，无外网）。
mod support;

use std::sync::Arc;
use std::time::Duration;

use support::{response, TestServer};
use xy_reader_model::{
    ArticleContentPort, ReadingError, SubscriptionArticle, SubscriptionKind, SubscriptionSource,
};
use xy_reader_net::feed::{
    extract_article_content, extract_article_text, RealArticleContent,
    ARTICLE_EXTRACT_FAILED_MESSAGE,
};
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig};

fn source() -> SubscriptionSource {
    SubscriptionSource {
        id: "s-1".into(),
        source_url: "http://127.0.0.1/feed.xml".into(),
        name: "本地订阅".into(),
        icon_url: None,
        group_names: vec![],
        kind: SubscriptionKind::Article,
        is_enabled: true,
        last_update_at: 0,
        last_update_status: None,
        last_update_error: None,
        created_at: 0,
        updated_at: 0,
    }
}

fn article(link: &str, content: Option<&str>, kind: SubscriptionKind) -> SubscriptionArticle {
    SubscriptionArticle {
        id: "a-1".into(),
        source_id: "s-1".into(),
        article_key: "k-1".into(),
        link: link.into(),
        sort_key: "0000".into(),
        title: "真实文章".into(),
        summary: "摘要".into(),
        content: content.map(str::to_string),
        content_key: None,
        content_type: kind,
        cover_url: None,
        media_url: None,
        pub_date: None,
        published_at: None,
        fetched_at: 0,
        updated_at: 0,
        group_name: None,
        is_read: false,
        read_progress: 0,
    }
}

fn content_port() -> RealArticleContent {
    let client = NetClient::new(
        NetConfig::source_compat(),
        Arc::new(MemoryCookieStore::new()),
    )
    .expect("client");
    RealArticleContent::from_client(client).expect("article content")
}

#[test]
fn extraction_removes_noise_and_prefers_article_body() {
    let html = r#"<html><body>
        <nav>首页 导航</nav>
        <aside>侧栏广告</aside>
        <article><h1>标题</h1><p>第一段正文。</p><script>var a = "<p>bad</p>";</script>
        <p>第二段正文。</p></article>
        <footer>版权页脚</footer>
    </body></html>"#;
    let text = extract_article_text(html);
    assert!(text.contains("标题"), "{text}");
    assert!(text.contains("第一段正文。"), "{text}");
    assert!(text.contains("第二段正文。"), "{text}");
    assert!(!text.contains("导航"), "{text}");
    assert!(!text.contains("侧栏广告"), "{text}");
    assert!(!text.contains("版权页脚"), "{text}");
    assert!(!text.contains("var a"), "{text}");
}

#[test]
fn extraction_keeps_explicit_image_placeholders_in_order() {
    let html = r#"<html><body><article>
        <p>图片之前。</p>
        <img src="/img/test.png" alt="示意图 &amp; 说明" />
        <p>图片之后。</p>
        <img src="/img/no-alt.png">
    </article></body></html>"#;
    let text = extract_article_text(html);
    let before = text.find("图片之前。").expect("before paragraph");
    let first = text.find("[图片：示意图 & 说明]").expect("alt placeholder");
    let after = text.find("图片之后。").expect("after paragraph");
    let second = text.find("[图片]").expect("plain placeholder");
    assert!(before < first && first < after && after < second, "{text}");
    assert!(!text.contains("/img/test.png"), "{text}");
}

#[test]
fn extraction_collects_resolved_image_refs_with_char_offsets() {
    let html = r#"<html><body><article>
        <p>前文。</p>
        <img src="/img/a.png" alt="示意图 &amp; 说明">
        <p>中段。</p>
        <img data-src="b.png">
        <img src="/img/a.png" alt="重复图">
        <img src="javascript:alert(1)" alt="坏图">
    </article></body></html>"#;
    let base = "https://example.test/posts/1";
    let content = extract_article_content(html, base);
    assert_eq!(content.images.len(), 3);
    let first = &content.images[0];
    assert_eq!(first.url, "https://example.test/img/a.png");
    let chars: Vec<char> = content.text.chars().collect();
    let snippet: String = chars[first.char_offset..first.char_offset + first.placeholder_chars]
        .iter()
        .collect();
    assert_eq!(snippet, "[图片：示意图 & 说明]");
    let second = &content.images[1];
    assert_eq!(second.url, "https://example.test/posts/b.png");
    let second_snippet: String = chars
        [second.char_offset..second.char_offset + second.placeholder_chars]
        .iter()
        .collect();
    assert_eq!(second_snippet, "[图片]");
    let third = &content.images[2];
    assert_eq!(third.url, "https://example.test/img/a.png");
    assert_eq!(third.id, first.id);
    assert!(content.text.contains("[图片：重复图]"));
    assert!(content.text.contains("[图片：坏图]"));
    assert!(!content.text.to_ascii_lowercase().contains("javascript:"));
}

#[test]
fn fetches_article_page_with_image_metadata() {
    let body = r#"<html><body><main><p>配有插图的正文。</p><img src="/img/x.png" alt="插图"></main></body></html>"#;
    let server = TestServer::spawn(1, move |_i, _req| {
        (
            Duration::ZERO,
            response(
                200,
                &[("Content-Type", "text/html; charset=utf-8")],
                body.as_bytes(),
            ),
        )
    });
    let link = server.url("/post/2");
    let content = content_port()
        .load_article_content_with_images(
            &source(),
            &article(&link, None, SubscriptionKind::Article),
        )
        .expect("article fetch should succeed");
    assert!(content.text.contains("[图片：插图]"), "{}", content.text);
    assert_eq!(content.images.len(), 1);
    assert_eq!(content.images[0].url, server.url("/img/x.png"));
    assert_eq!(content.images[0].alt, "插图");
}

#[test]
fn fetches_article_page_when_feed_has_no_full_content() {
    let body = r#"<html><body><nav>导航</nav><main><p>这是抓取到的真实正文第一段。</p><p>第二段。</p></main></body></html>"#;
    let server = TestServer::spawn(1, move |_i, _req| {
        (
            Duration::ZERO,
            response(
                200,
                &[("Content-Type", "text/html; charset=utf-8")],
                body.as_bytes(),
            ),
        )
    });
    let link = server.url("/post/1");
    let text = content_port()
        .load_article_content(&source(), &article(&link, None, SubscriptionKind::Article))
        .expect("article fetch should succeed");
    assert!(text.contains("这是抓取到的真实正文第一段。"), "{text}");
    assert!(!text.contains("导航"), "{text}");
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn feed_full_content_is_used_without_network() {
    let server = TestServer::spawn(0, |_i, _req| (Duration::ZERO, Vec::new()));
    let text = content_port()
        .load_article_content(
            &source(),
            &article(
                &server.url("/never"),
                Some("feed 自带全文"),
                SubscriptionKind::Article,
            ),
        )
        .expect("feed content");
    assert_eq!(text, "feed 自带全文");
}

#[test]
fn missing_or_failed_extraction_returns_explicit_message_without_fake_paragraphs() {
    let server = TestServer::spawn(2, |index, _req| {
        if index == 0 {
            (Duration::ZERO, response(404, &[], b"not found"))
        } else {
            (
                Duration::ZERO,
                response(
                    200,
                    &[("Content-Type", "text/html; charset=utf-8")],
                    b"<html><body><nav>only nav</nav></body></html>",
                ),
            )
        }
    });
    let port = content_port();
    for path in ["/missing", "/empty"] {
        let err = port
            .load_article_content(
                &source(),
                &article(&server.url(path), None, SubscriptionKind::Article),
            )
            .expect_err("should fail");
        match err {
            ReadingError::ContentUnavailable(message) => {
                assert_eq!(message, ARTICLE_EXTRACT_FAILED_MESSAGE);
                assert_eq!(message, "无法提取正文，请打开原文");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }
}
