use super::*;

const RSS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:dc="http://purl.org/dc/elements/1.1/">
<channel><title>示例 RSS</title><link>https://rss.example.com</link><description>一个测试订阅</description>
<item><title>第一篇文章</title><link>https://rss.example.com/a1</link><guid>a1</guid><dc:creator>作者甲</dc:creator>
<pubDate>Tue, 22 Dec 2026 08:00:00 +0800</pubDate><description>摘要 &amp; 第一段</description>
<content:encoded>&lt;p&gt;正文&lt;b&gt;内容&lt;/b&gt;&lt;/p&gt;&lt;script&gt;alert(1)&lt;/script&gt;</content:encoded></item>
<item><title>无 GUID 文章</title><link>https://rss.example.com/a2</link><pubDate>2026-12-21 09:30:00</pubDate><description>第二篇</description></item>
</channel></rss>"#;

const ATOM: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom"><title>Atom 示例</title><link rel="alternate" href="https://atom.example.com"/><subtitle>Atom 描述</subtitle>
<entry><title>Atom 文章一</title><id>urn:atom:1</id><link rel="alternate" href="https://atom.example.com/1"/><updated>2026-12-22T10:00:00Z</updated>
<author><name>Atom 作者</name></author><summary>Atom 摘要</summary><content type="html">&lt;p&gt;Atom 正文&lt;/p&gt;</content></entry>
<entry><title>Atom 文章二</title><id>urn:atom:2</id><link href="https://atom.example.com/2"/><published>2026-12-20T10:00:00Z</published><summary>第二篇</summary></entry>
</feed>"#;

const OPML: &str = r#"<?xml version="1.0"?><opml version="2.0"><head><title>x</title></head><body>
<outline text="技术"><outline type="rss" text="博客甲" xmlUrl="https://a.example/feed"/><outline text="博客乙" xmlUrl="https://b.example/atom"/></outline>
<outline text="单源" xmlUrl="https://c.example/rss"/></body></opml>"#;

#[test]
fn parses_rss_and_atom_fixtures() {
    let rss = parse_feed(RSS).unwrap();
    assert_eq!(rss.title, "示例 RSS");
    assert_eq!(rss.articles.len(), 2);
    assert_eq!(rss.articles[0].guid, "a1");
    assert_eq!(rss.articles[0].author, "作者甲");
    assert!(rss.articles[0].published_at > 0);
    assert!(rss.articles[0].content_text.contains("正文内容"));
    assert!(!rss.articles[0].content_text.contains("alert"));
    assert_eq!(rss.articles[1].guid, "https://rss.example.com/a2");
    assert!(rss.articles[1].published_at > 0);
    let atom = parse_feed(ATOM).unwrap();
    assert_eq!(atom.title, "Atom 示例");
    assert_eq!(atom.site_url, "https://atom.example.com");
    assert_eq!(atom.articles.len(), 2);
    assert_eq!(atom.articles[0].guid, "urn:atom:1");
    assert_eq!(atom.articles[0].author, "Atom 作者");
    assert_eq!(atom.articles[0].content_text, "Atom 正文");
    assert!(parse_feed("<html><body>no</body></html>").is_err());
    assert!(parse_feed("<rss><channel><item><title>broken").is_err());
}

#[test]
fn opml_roundtrip_preserves_groups() {
    let outlines = parse_opml(OPML).unwrap();
    assert_eq!(outlines.len(), 3);
    assert_eq!(outlines[0].group, "技术");
    assert_eq!(outlines[2].group, "");
    let xml = build_opml(
        &outlines
            .iter()
            .map(|o| (o.title.clone(), o.url.clone(), o.group.clone()))
            .collect::<Vec<_>>(),
    );
    let again = parse_opml(&xml).unwrap();
    assert_eq!(again.len(), 3);
    assert!(again
        .iter()
        .any(|o| o.url == "https://a.example/feed" && o.group == "技术"));
    assert!(parse_opml("<opml><body></body></opml>").is_err());
}
