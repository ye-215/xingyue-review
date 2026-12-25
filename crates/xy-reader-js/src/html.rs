//! Jsoup 最小互操作与文本抽取（旧 `xy-rule::html_dom` 的 `jsoup_*`/`outer_to_text` 行为对齐）。

use scraper::{Html, Selector};

fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize_css_attr(css: &str) -> String {
    let trimmed = css.trim();
    let css = if trimmed.starts_with('>')
        || trimmed.starts_with('+')
        || trimmed.starts_with('~')
        || trimmed.starts_with('-')
    {
        trimmed[1..].trim()
    } else {
        trimmed
    };
    let re =
        regex::Regex::new(r#"(\[[A-Za-z0-9_-]+\s*[~|^$*]?=\s*)([^"'\]\s][^\]]*?)(\s*\])"#).unwrap();
    re.replace_all(css, |caps: &regex::Captures| {
        let val = caps[2].trim();
        if val.starts_with('"') || val.starts_with('\'') {
            format!("{}{}{}", &caps[1], val, &caps[3])
        } else {
            format!("{}{:?}{}", &caps[1], val, &caps[3])
        }
    })
    .to_string()
}

fn resolve(base: &str, url: &str) -> String {
    crate::job::resolve_url(base, url)
}

pub fn jsoup_select(html: &str, css: &str, base: &str) -> Result<Vec<String>, String> {
    let _ = base;
    let doc = Html::parse_document(html);
    let sel = Selector::parse(&normalize_css_attr(css))
        .map_err(|e| format!("css_parse: {css}: {e:?}"))?;
    Ok(doc.select(&sel).map(|e| e.html()).collect())
}

pub fn jsoup_text(html: &str) -> String {
    let doc = Html::parse_fragment(html);
    norm_ws(&doc.root_element().text().collect::<String>())
}

pub fn jsoup_attr(html: &str, name: &str, base: &str) -> String {
    let doc = Html::parse_document(html);
    let el = match doc.select(&Selector::parse("*").unwrap()).next() {
        Some(e) => e,
        None => return String::new(),
    };
    if let Some(attr_name) = name.strip_prefix("abs:") {
        let v = el.value().attr(attr_name).unwrap_or("");
        if v.is_empty() {
            String::new()
        } else {
            resolve(base, v)
        }
    } else {
        el.value().attr(name).unwrap_or("").to_string()
    }
}

pub fn outer_to_text(outer: &str) -> String {
    let doc = Html::parse_fragment(outer);
    norm_ws(&doc.root_element().text().collect::<String>())
}
