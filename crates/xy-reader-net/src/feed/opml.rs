//! OPML 2.0 导入导出（M5-3 自旧 `xy-net::feed` 迁移）。

use roxmltree::Document;

use super::FeedParseError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpmlOutline {
    pub title: String,
    pub url: String,
    pub group: String,
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 解析 OPML：读取所有带 xmlUrl 的 outline，父 outline 的 text/title 作为分组。
pub fn parse_opml(xml: &str) -> Result<Vec<OpmlOutline>, FeedParseError> {
    let xml = xml.trim_start_matches('\u{feff}');
    let doc =
        Document::parse(xml).map_err(|e| FeedParseError::new(format!("OPML 解析失败：{e}")))?;
    let root = doc.root_element();
    if !root.tag_name().name().eq_ignore_ascii_case("opml") {
        return Err(FeedParseError::new("不是 OPML 文件（缺少 <opml> 根节点）"));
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
        return Err(FeedParseError::new("OPML 中没有找到带 xmlUrl 的订阅"));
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
