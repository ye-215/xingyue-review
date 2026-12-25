//! DOM 执行：解析一次文档，按编译后的 `DomStep` 链定位元素并抽取属性（Jsoup 伪类已 lowering）。

use scraper::{ElementRef, Html};

use super::css::normalize_css_attr;
use super::fastpath;
use super::regex::{CompiledRegex, RegexBudget};
use super::template::resolve_url;
use crate::ir::ast::{DomStep, IndexSpec, Selector};

pub fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_nodes_joined(el: &ElementRef) -> String {
    let mut lines: Vec<String> = Vec::new();
    for node in el.descendants() {
        if let Some(t) = node.value().as_text() {
            let s = norm_ws(&t.text);
            if !s.is_empty() {
                lines.push(s);
            }
        }
    }
    lines.join("\n")
}

fn own_text(el: &ElementRef) -> String {
    let mut parts: Vec<String> = Vec::new();
    for node in el.children() {
        if let Some(t) = node.value().as_text() {
            let s = norm_ws(&t.text);
            if !s.is_empty() {
                parts.push(s);
            }
        }
    }
    parts.join(" ")
}

fn split_trailing_json_options(raw: &str) -> Option<(&str, &str)> {
    let pos = raw.rfind(",{")?;
    let tail = &raw[pos + 1..];
    match serde_json::from_str::<serde_json::Value>(tail) {
        Ok(serde_json::Value::Object(_)) => Some((&raw[..pos], &raw[pos..])),
        _ => None,
    }
}

fn attr_of(el: &ElementRef, name: &str, base: &str) -> String {
    let raw = el.value().attr(name).unwrap_or("");
    if raw.is_empty() {
        return String::new();
    }
    match name {
        "href" | "src" | "data-src" | "data-original" | "data-url" => {
            if raw.starts_with("javascript:") || raw.starts_with('#') || raw.starts_with("mailto:")
            {
                raw.to_string()
            } else if let Some((url_part, opts_part)) = split_trailing_json_options(raw) {
                format!("{}{}", resolve_url(base, url_part), opts_part)
            } else {
                resolve_url(base, raw)
            }
        }
        _ => raw.to_string(),
    }
}

fn extract_prop(el: &ElementRef, prop: &str, base: &str) -> String {
    match prop {
        "text" => norm_ws(&el.text().collect::<String>()),
        "textnodes" => text_nodes_joined(el),
        "owntext" => own_text(el),
        "html" => el.inner_html(),
        "all" => el.html(),
        other => {
            let v = attr_of(el, other, base);
            if v.is_empty() && other != "href" && other != "src" {
                norm_ws(&el.text().collect::<String>())
            } else {
                v
            }
        }
    }
}

fn apply_idx<'a>(items: Vec<ElementRef<'a>>, idx: &Option<IndexSpec>) -> Vec<ElementRef<'a>> {
    let Some(idx) = idx else { return items };
    match idx {
        IndexSpec::Single(n) => {
            let len = items.len() as i64;
            let real = if *n < 0 { len + *n } else { *n };
            if real >= 0 && real < len {
                vec![items[real as usize]]
            } else {
                vec![]
            }
        }
        IndexSpec::Range(a, b) => {
            let len = items.len() as i64;
            let ra = if *a < 0 { len + *a } else { *a };
            let rb = if *b < 0 { len + *b } else { *b };
            let mut out = Vec::new();
            if ra <= rb {
                let mut i = ra;
                while i <= rb {
                    if i >= 0 && i < len {
                        out.push(items[i as usize]);
                    }
                    i += 1;
                }
            } else {
                let mut i = ra;
                while i >= rb {
                    if i >= 0 && i < len {
                        out.push(items[i as usize]);
                    }
                    i -= 1;
                }
            }
            out
        }
        IndexSpec::List(ns) => {
            let len = items.len() as i64;
            let reals: Vec<i64> = ns
                .iter()
                .map(|n| if *n < 0 { len + *n } else { *n })
                .collect();
            items
                .into_iter()
                .enumerate()
                .filter(|(i, _)| reals.contains(&(*i as i64)))
                .map(|(_, e)| e)
                .collect()
        }
        IndexSpec::Exclude(n) => {
            let len = items.len() as i64;
            let real = if *n < 0 { len + *n } else { *n };
            items
                .into_iter()
                .enumerate()
                .filter(|(i, _)| *i as i64 != real)
                .map(|(_, e)| e)
                .collect()
        }
        IndexSpec::ExcludeMany(ns) => {
            let len = items.len() as i64;
            let reals: Vec<i64> = ns
                .iter()
                .map(|n| if *n < 0 { len + *n } else { *n })
                .collect();
            items
                .into_iter()
                .enumerate()
                .filter(|(i, _)| !reals.contains(&(*i as i64)))
                .map(|(_, e)| e)
                .collect()
        }
    }
}

fn filter_contains<'a>(items: Vec<ElementRef<'a>>, tc: &str) -> Vec<ElementRef<'a>> {
    items
        .into_iter()
        .filter(|el| {
            let txt = norm_ws(&el.text().collect::<String>());
            let attr_hit = el
                .value()
                .attr("value")
                .map(|a| a.contains(tc))
                .unwrap_or(false);
            txt.contains(tc) || attr_hit
        })
        .collect()
}

fn filter_matches<'a>(items: Vec<ElementRef<'a>>, rx: &str) -> Result<Vec<ElementRef<'a>>, String> {
    let re = CompiledRegex::compile(rx, &RegexBudget::default())?;
    let mut out = Vec::new();
    for el in items {
        let txt = norm_ws(&el.text().collect::<String>());
        let href = el.value().attr("href").unwrap_or("");
        if re.is_match(&txt).map_err(|e| e.to_string())?
            || re.is_match(href).map_err(|e| e.to_string())?
        {
            out.push(el);
        }
    }
    Ok(out)
}

fn select_in<'a>(parent: &ElementRef<'a>, css: &str) -> Result<Vec<ElementRef<'a>>, String> {
    let sel = fastpath::cached_selector(css)?;
    Ok(parent.select(&sel).collect())
}

/// 执行 DOM 步骤链。`list_mode=true` 且末步不是 Prop 时返回 outer HTML 列表；
/// `list_mode=false` 且无 Prop 时返回首个匹配元素的规范化文本（与旧引擎一致）。
pub fn run_dom_steps(
    html: &str,
    steps: &[DomStep],
    base: &str,
    list_mode: bool,
) -> Result<Vec<String>, String> {
    let doc = Html::parse_document(html);
    let root_prop = matches!(steps.first(), Some(DomStep::Prop(_)));
    let mut cur: Vec<ElementRef> = if root_prop {
        let sel = fastpath::cached_selector("body *")?;
        doc.select(&sel).next().into_iter().collect()
    } else {
        Vec::new()
    };
    let mut first = !root_prop;
    for step in steps {
        match step {
            DomStep::Select(sel) => {
                let mut next: Vec<ElementRef> = Vec::new();
                if first {
                    next = fastpath::select(&doc, &sel.expr)?;
                    first = false;
                } else {
                    for parent in &cur {
                        next.extend(select_in(parent, &sel.expr)?);
                    }
                }
                if let Some(tc) = &sel.contains {
                    next = filter_contains(next, tc);
                }
                if let Some(rx) = &sel.matches {
                    next = filter_matches(next, rx)?;
                }
                cur = apply_idx(next, &sel.index);
                if cur.is_empty() {
                    break;
                }
            }
            DomStep::Prop(prop) => {
                let base_used = if base.is_empty() { "" } else { base };
                return Ok(cur
                    .iter()
                    .map(|el| extract_prop(el, prop, base_used))
                    .filter(|s| !s.trim().is_empty())
                    .collect());
            }
        }
    }
    if list_mode {
        Ok(cur.iter().map(|el| el.html()).collect())
    } else {
        Ok(cur
            .first()
            .map(|el| vec![norm_ws(&el.text().collect::<String>())])
            .unwrap_or_default())
    }
}

/// 给构建/诊断用：判断选择器是否只含标准 CSS（可走纯 CSS 快路径）。
pub fn selector_is_pure_css(sel: &Selector) -> bool {
    sel.contains.is_none()
        && sel.matches.is_none()
        && !sel.expr.contains(":contains(")
        && !sel.expr.contains(":matches(")
        && normalize_css_attr(&sel.expr) == sel.expr.trim()
}
