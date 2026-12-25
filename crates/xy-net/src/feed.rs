//! RSS 2.0 / Atom 订阅解析与 OPML 导入导出（T32）。
//! 只依赖 roxmltree 与 chrono，不引入重量级解析器，便于 Android 交叉编译。

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use roxmltree::{Document, Node};
use xy_domain::XyError;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedArticle {
    pub guid: String,
    pub url: String,
    pub title: String,
    pub author: String,
    pub published_at: i64,
    pub summary: String,
    pub content_html: String,
    pub content_text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedFeed {
    pub title: String,
    pub site_url: String,
    pub description: String,
    pub articles: Vec<ParsedArticle>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpmlOutline {
    pub title: String,
    pub url: String,
    pub group: String,
}

fn child<'a, 'i>(node: Node<'a, 'i>, names: &[&str]) -> Option<Node<'a, 'i>> {
    node.children().find(|c| {
        c.is_element()
            && names
                .iter()
                .any(|n| c.tag_name().name().eq_ignore_ascii_case(n))
    })
}

fn child_text(node: Node, names: &[&str]) -> Option<String> {
    child(node, names).and_then(|c| {
        let t = c.text().unwrap_or("").trim().to_string();
        if t.is_empty() {
            None
        } else {
            Some(t)
        }
    })
}

fn atom_link(node: Node) -> Option<String> {
    let mut fallback = None;
    for c in node
        .children()
        .filter(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case("link"))
    {
        let href = c.attribute("href").map(str::trim).filter(|s| !s.is_empty());
        let Some(href) = href else { continue };
        let rel = c.attribute("rel").unwrap_or("alternate");
        if rel.eq_ignore_ascii_case("alternate") || rel.is_empty() {
            return Some(href.to_string());
        }
        if fallback.is_none() {
            fallback = Some(href.to_string());
        }
    }
    fallback
}

fn parse_date(raw: &str) -> i64 {
    let s = raw.trim();
    if s.is_empty() {
        return 0;
    }
    if let Ok(dt) = DateTime::parse_from_rfc2822(s) {
        return dt.with_timezone(&Utc).timestamp_millis();
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return dt.with_timezone(&Utc).timestamp_millis();
    }
    for fmt in [
        "%Y-%m-%d %H:%M:%S",
        "%Y/%m/%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, fmt) {
            return dt.and_utc().timestamp_millis();
        }
        if let Ok(d) = NaiveDate::parse_from_str(s, fmt) {
            return d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis();
        }
    }
    0
}

fn fnv1a(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn truncate_chars(s: &str, max: usize) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i >= max {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

/// 把 HTML 片段转为可读纯文本：去脚本/样式、保留段落换行、解码常见实体。
pub fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut chars = html.chars().peekable();
    let mut in_tag = false;
    let mut skip_tag: Option<String> = None;
    let mut tag = String::new();
    while let Some(ch) = chars.next() {
        if let Some(skip) = skip_tag.clone() {
            if ch == '<' {
                let mut name = String::new();
                for c in chars.by_ref() {
                    if c == '>' || c == ' ' || c == '\t' || c == '\n' {
                        break;
                    }
                    name.push(c);
                }
                let closing = name.starts_with('/');
                let clean = name.trim_start_matches('/').to_ascii_lowercase();
                if closing && clean == skip {
                    skip_tag = None;
                }
            }
            continue;
        }
        if ch == '<' {
            in_tag = true;
            tag.clear();
            continue;
        }
        if in_tag {
            if ch == '>' {
                in_tag = false;
                let clean = tag
                    .trim_start_matches('/')
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if clean == "script" || clean == "style" {
                    skip_tag = Some(clean);
                } else if [
                    "br",
                    "p",
                    "div",
                    "li",
                    "h1",
                    "h2",
                    "h3",
                    "h4",
                    "blockquote",
                    "tr",
                ]
                .contains(&clean.as_str())
                {
                    out.push('\n');
                }
            } else {
                tag.push(ch);
            }
            continue;
        }
        if ch == '&' {
            let mut ent = String::new();
            for c in chars.by_ref() {
                if c == ';' || ent.len() > 10 {
                    break;
                }
                ent.push(c);
            }
            let decoded = match ent.as_str() {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                s if s.starts_with("#x") || s.starts_with("#X") => u32::from_str_radix(&s[2..], 16)
                    .ok()
                    .and_then(char::from_u32),
                s if s.starts_with('#') => s[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(c) = decoded {
                out.push(c);
            } else {
                out.push('&');
                out.push_str(&ent);
                out.push(';');
            }
            continue;
        }
        out.push(ch);
    }
    let mut lines: Vec<String> = Vec::new();
    for line in out.lines() {
        let compact: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !compact.is_empty() {
            lines.push(compact);
        }
    }
    lines.join("\n")
}

/// 解析 RSS 2.0 或 Atom 1.0；不是订阅文档时返回 Parse 错误。
pub fn parse_feed(xml: &str) -> Result<ParsedFeed, XyError> {
    let xml = xml.trim_start_matches('\u{feff}');
    let doc =
        Document::parse(xml).map_err(|e| XyError::parse(format!("订阅 XML 解析失败：{e}")))?;
    let root = doc.root_element();
    let root_name = root.tag_name().name().to_ascii_lowercase();
    let (channel, entries, atom) = if root_name == "rss" {
        let ch = child(root, &["channel"]).ok_or_else(|| XyError::parse("RSS 缺少 channel"))?;
        (
            ch,
            ch.children()
                .filter(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case("item"))
                .collect::<Vec<_>>(),
            false,
        )
    } else if root_name == "feed" {
        (
            root,
            root.children()
                .filter(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case("entry"))
                .collect::<Vec<_>>(),
            true,
        )
    } else if root_name == "rdf" {
        let ch = child(root, &["channel"]).ok_or_else(|| XyError::parse("RDF 缺少 channel"))?;
        (
            ch,
            root.children()
                .filter(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case("item"))
                .collect::<Vec<_>>(),
            false,
        )
    } else {
        return Err(XyError::parse(format!("不支持的订阅根节点：{root_name}")));
    };
    let title = child_text(channel, &["title"]).unwrap_or_default();
    let site_url = if atom {
        atom_link(channel)
            .or_else(|| child_text(channel, &["id"]))
            .unwrap_or_default()
    } else {
        child_text(channel, &["link"]).unwrap_or_default()
    };
    let description = child_text(channel, &["description", "subtitle"])
        .map(|s| truncate_chars(&html_to_text(&s), 240))
        .unwrap_or_default();
    let mut articles = Vec::new();
    for (idx, item) in entries.into_iter().enumerate() {
        let title =
            child_text(item, &["title"]).unwrap_or_else(|| format!("无标题文章 {}", idx + 1));
        let url = if atom {
            atom_link(item).unwrap_or_default()
        } else {
            child_text(item, &["link"]).unwrap_or_default()
        };
        let guid_raw = child_text(item, &["guid", "id"]).unwrap_or_default();
        let raw_summary = child_text(item, &["description", "summary"]).unwrap_or_default();
        let raw_content =
            child_text(item, &["encoded", "content"]).unwrap_or_else(|| raw_summary.clone());
        if raw_content.trim().is_empty()
            && raw_summary.trim().is_empty()
            && url.trim().is_empty()
            && title.trim().is_empty()
        {
            continue;
        }
        let date_raw =
            child_text(item, &["pubDate", "published", "updated", "date"]).unwrap_or_default();
        let published_at = parse_date(&date_raw);
        let author = child(item, &["creator", "author"])
            .map(|a| {
                // Atom <author><name>..</name></author>；RSS 可能是属性或直接文本
                let raw: String = a
                    .children()
                    .filter_map(|n| n.text())
                    .collect::<Vec<_>>()
                    .join(" ");
                html_to_text(&raw)
            })
            .unwrap_or_default();
        let content_html = if raw_content.trim().is_empty() {
            raw_summary.clone()
        } else {
            raw_content
        };
        let content_text = html_to_text(&content_html);
        let summary = truncate_chars(
            &html_to_text(&if raw_summary.trim().is_empty() {
                content_html.clone()
            } else {
                raw_summary
            }),
            200,
        );
        let guid = if !guid_raw.trim().is_empty() {
            guid_raw.trim().to_string()
        } else if !url.trim().is_empty() {
            url.trim().to_string()
        } else {
            fnv1a(&format!("{title}|{date_raw}|{content_text}"))
        };
        articles.push(ParsedArticle {
            guid,
            url: url.trim().to_string(),
            title: title.trim().to_string(),
            author: author.trim().to_string(),
            published_at,
            summary,
            content_html,
            content_text,
        });
    }
    Ok(ParsedFeed {
        title,
        site_url,
        description,
        articles,
    })
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 解析 OPML：读取所有带 xmlUrl 的 outline，父 outline 的 text/title 作为分组。
pub fn parse_opml(xml: &str) -> Result<Vec<OpmlOutline>, XyError> {
    let xml = xml.trim_start_matches('\u{feff}');
    let doc = Document::parse(xml).map_err(|e| XyError::parse(format!("OPML 解析失败：{e}")))?;
    let root = doc.root_element();
    if !root.tag_name().name().eq_ignore_ascii_case("opml") {
        return Err(XyError::parse("不是 OPML 文件（缺少 <opml> 根节点）"));
    }
    let mut out = Vec::new();
    for node in root
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case("outline"))
    {
        let Some(url) = node
            .attribute("xmlUrl")
            .or_else(|| node.attribute("xmlurl"))
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let title = node
            .attribute("title")
            .or_else(|| node.attribute("text"))
            .unwrap_or(url)
            .trim()
            .to_string();
        let group = node
            .parent_element()
            .filter(|p| p.tag_name().name().eq_ignore_ascii_case("outline"))
            .and_then(|p| p.attribute("title").or_else(|| p.attribute("text")))
            .unwrap_or("")
            .trim()
            .to_string();
        out.push(OpmlOutline {
            title,
            url: url.to_string(),
            group,
        });
    }
    if out.is_empty() {
        return Err(XyError::parse("OPML 中没有找到带 xmlUrl 的订阅"));
    }
    Ok(out)
}

/// 生成可重新导入的 OPML 2.0；按分组嵌套 outline。
pub fn build_opml(feeds: &[(String, String, String)]) -> String {
    // (title, url, group)
    use std::collections::BTreeMap;
    let mut groups: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (title, url, group) in feeds {
        groups
            .entry(group.trim().to_string())
            .or_default()
            .push((title.clone(), url.clone()));
    }
    let mut body = String::new();
    for (group, list) in groups {
        if group.is_empty() {
            for (title, url) in list {
                body.push_str(&format!(
                    "    <outline type=\"rss\" text=\"{}\" title=\"{}\" xmlUrl=\"{}\"/>\n",
                    xml_escape(&title),
                    xml_escape(&title),
                    xml_escape(&url)
                ));
            }
        } else {
            body.push_str(&format!(
                "    <outline text=\"{}\" title=\"{}\">\n",
                xml_escape(&group),
                xml_escape(&group)
            ));
            for (title, url) in list {
                body.push_str(&format!(
                    "      <outline type=\"rss\" text=\"{}\" title=\"{}\" xmlUrl=\"{}\"/>\n",
                    xml_escape(&title),
                    xml_escape(&title),
                    xml_escape(&url)
                ));
            }
            body.push_str("    </outline>\n");
        }
    }
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n  <head><title>星阅订阅</title></head>\n  <body>\n{body}  </body>\n</opml>\n")
}

#[cfg(test)]
mod tests {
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
}
