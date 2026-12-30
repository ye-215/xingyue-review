//! RSS 2.0 / Atom 1.0 / RDF 订阅解析与真实抓取（XY-PLAN-014 M5-3，自旧 `xy-net::feed` 与
//! 原 `platform::source_bridge::feed` 迁入新网络层）。
//!
//! 使用 `roxmltree` + `chrono`；解析失败返回 `FeedParseError`，由 `RealFeedFetch` 映射为
//! `SourceErrorKind::Parse`，不包含响应摘要与敏感内容。

mod article;
mod article_images;
mod fetch;
mod html;
mod opml;

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use roxmltree::{Document, Node};

pub use article::{
    extract_article_content, extract_article_text, RealArticleContent,
    ARTICLE_EXTRACT_FAILED_MESSAGE,
};
pub use fetch::RealFeedFetch;
pub use html::html_to_text;
pub use html::html_to_text as feed_html_to_text;
pub use opml::{build_opml, parse_opml, OpmlOutline};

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
    /// 是否来自 feed 自带全文（`content:encoded` / Atom `content`），而非摘要回退。
    pub has_full_content: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedFeed {
    pub title: String,
    pub site_url: String,
    pub description: String,
    pub articles: Vec<ParsedArticle>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedParseError {
    pub message: String,
}

impl FeedParseError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for FeedParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FeedParseError {}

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

/// 解析 RSS 2.0 或 Atom 1.0；不是订阅文档时返回 Parse 错误。
pub fn parse_feed(xml: &str) -> Result<ParsedFeed, FeedParseError> {
    let xml = xml.trim_start_matches('\u{feff}');
    let doc =
        Document::parse(xml).map_err(|e| FeedParseError::new(format!("订阅 XML 解析失败：{e}")))?;
    let root = doc.root_element();
    let root_name = root.tag_name().name().to_ascii_lowercase();
    let (channel, entries, atom) = if root_name == "rss" {
        let ch =
            child(root, &["channel"]).ok_or_else(|| FeedParseError::new("RSS 缺少 channel"))?;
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
        let ch =
            child(root, &["channel"]).ok_or_else(|| FeedParseError::new("RDF 缺少 channel"))?;
        (
            ch,
            root.children()
                .filter(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case("item"))
                .collect::<Vec<_>>(),
            false,
        )
    } else {
        return Err(FeedParseError::new(format!(
            "不支持的订阅根节点：{root_name}"
        )));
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
        let full_content = child_text(item, &["encoded", "content"]);
        let has_full_content = full_content
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        let raw_content = full_content.unwrap_or_else(|| raw_summary.clone());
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
            has_full_content,
        });
    }
    Ok(ParsedFeed {
        title,
        site_url,
        description,
        articles,
    })
}

#[cfg(test)]
mod tests;
