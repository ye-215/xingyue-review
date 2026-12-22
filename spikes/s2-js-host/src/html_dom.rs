use crate::http::resolve_url;
use scraper::{ElementRef, Html, Selector};

#[derive(Debug, Clone)]
enum Idx {
    None,
    Single(i64),
    Range(i64, i64),
    Exclude(i64),
    ExcludeMany(Vec<i64>),
}

#[derive(Debug, Clone)]
enum Step {
    /// 选择器：css 或 `text.xxx` 文本包含
    Sel {
        css: String,
        text_contains: Option<String>,
        idx: Idx,
    },
    Prop(String),
}

const PROPS: &[&str] = &[
    "text",
    "textnodes",
    "owntext",
    "html",
    "all",
    "href",
    "src",
    "content",
    "value",
    "alt",
    "data-original",
    "data-src",
    "data-url",
    "data-id",
];

fn parse_index_suffix(tok: &str) -> (String, Idx) {
    if let Some(pos) = tok.rfind('!') {
        let (head, tail) = tok.split_at(pos);
        let num = &tail[1..];
        if !head.is_empty() && !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(n) = num.parse::<i64>() {
                return (head.to_string(), Idx::Exclude(n));
            }
        }
        // Legado 扩展：`sel!-1:-2:-3` 排除多个负索引
        if !head.is_empty() && num.contains(':') {
            let nums: Vec<i64> = num.split(':').filter_map(|x| x.parse::<i64>().ok()).collect();
            let parts = num.split(':').count();
            if parts > 1 && nums.len() == parts {
                return (head.to_string(), Idx::ExcludeMany(nums));
            }
        }
    }
    if let Some(pos) = tok.rfind('.') {
        let (head, tail) = tok.split_at(pos);
        let suf = &tail[1..];
        if !head.is_empty() && !suf.is_empty() {
            if let Some(colon) = suf.find(':') {
                let a = &suf[..colon];
                let b = &suf[colon + 1..];
                if let (Ok(ai), Ok(bi)) = (a.parse::<i64>(), b.parse::<i64>()) {
                    if a.chars().all(|c| c.is_ascii_digit() || c == '-')
                        && b.chars().all(|c| c.is_ascii_digit() || c == '-')
                    {
                        return (head.to_string(), Idx::Range(ai, bi));
                    }
                }
            } else if suf.chars().all(|c| c.is_ascii_digit() || c == '-') {
                if let Ok(n) = suf.parse::<i64>() {
                    return (head.to_string(), Idx::Single(n));
                }
            }
        }
    }
    (tok.to_string(), Idx::None)
}

fn css_of(tok: &str) -> (String, Option<String>) {
    if let Some(rest) = tok.strip_prefix("class.") {
        (format!(".{rest}"), None)
    } else if let Some(rest) = tok.strip_prefix("tag.") {
        (rest.to_string(), None)
    } else if let Some(rest) = tok.strip_prefix("id.") {
        (format!("#{rest}"), None)
    } else if let Some(rest) = tok.strip_prefix("text.") {
        ("*".to_string(), Some(rest.to_string()))
    } else if let Some(rest) = tok.strip_prefix("children.") {
        (format!("> {rest}"), None)
    } else {
        (tok.to_string(), None)
    }
}

fn is_prop(tok: &str) -> bool {
    let l = tok.to_lowercase();
    PROPS.contains(&l.as_str()) || l.starts_with("data-") || l.starts_with("aria-")
}

fn parse_steps(rule: &str) -> Result<Vec<Step>, String> {
    let rule = rule.trim();
    let rule = rule.strip_prefix("@css:").unwrap_or(rule);
    if rule.starts_with("//") || rule.starts_with("@xpath:") {
        return Err(format!("xpath_unsupported: {rule}"));
    }
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    for ch in rule.chars() {
        match ch {
            '[' => {
                depth += 1;
                cur.push(ch);
            }
            ']' => {
                depth -= 1;
                cur.push(ch);
            }
            '@' if depth == 0 => {
                if !cur.trim().is_empty() {
                    tokens.push(cur.trim().to_string());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        tokens.push(cur.trim().to_string());
    }
    if tokens.is_empty() {
        return Err("empty_rule".to_string());
    }
    let mut steps = Vec::new();
    // 规则本身就是单个属性（如 chapterUrl = "href"、chapterName = "text"）：作用于当前项根元素
    if tokens.len() == 1 && is_prop(&tokens[0]) {
        return Ok(vec![Step::Prop(tokens[0].to_lowercase())]);
    }
    for (i, tok) in tokens.iter().enumerate() {
        if i > 0 && is_prop(tok) {
            steps.push(Step::Prop(tok.to_lowercase()));
            continue;
        }
        let (head, idx) = parse_index_suffix(tok);
        let (css, text_contains) = css_of(&head);
        steps.push(Step::Sel {
            css,
            text_contains,
            idx,
        });
    }
    if !matches!(steps.last(), Some(Step::Prop(_))) {
        // 默认取文本
    }
    Ok(steps)
}

fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn apply_idx<'a>(items: Vec<ElementRef<'a>>, idx: &Idx) -> Vec<ElementRef<'a>> {
    match idx {
        Idx::None => items,
        Idx::Single(n) => {
            let len = items.len() as i64;
            let real = if *n < 0 { len + *n } else { *n };
            if real >= 0 && real < len {
                vec![items[real as usize]]
            } else {
                vec![]
            }
        }
        Idx::Range(a, b) => {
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
        Idx::Exclude(n) => {
            let len = items.len() as i64;
            let real = if *n < 0 { len + *n } else { *n };
            items
                .into_iter()
                .enumerate()
                .filter(|(i, _)| *i as i64 != real)
                .map(|(_, e)| e)
                .collect()
        }
        Idx::ExcludeMany(ns) => {
            let len = items.len() as i64;
            let reals: Vec<i64> = ns.iter().map(|n| if *n < 0 { len + *n } else { *n }).collect();
            items
                .into_iter()
                .enumerate()
                .filter(|(i, _)| !reals.contains(&(*i as i64)))
                .map(|(_, e)| e)
                .collect()
        }
    }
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

fn attr_of(el: &ElementRef, name: &str, base: &str) -> String {
    let raw = el.value().attr(name).unwrap_or("");
    if raw.is_empty() {
        return String::new();
    }
    match name {
        "href" | "src" | "data-src" | "data-original" | "data-url" => {
            if raw.starts_with("javascript:") || raw.starts_with("#") || raw.starts_with("mailto:") {
                raw.to_string()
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
                // 有些规则把属性写成未知 token，回退为文本
                norm_ws(&el.text().collect::<String>())
            } else {
                v
            }
        }
    }
}

fn run(html: &str, rule: &str, base: &str, list_mode: bool) -> Result<Vec<String>, String> {
    let doc = Html::parse_document(html);
    let steps = parse_steps(rule)?;
    // 规则本身是单个属性时，作用于片段根元素（parse_document 后位于 body 下）
    let root_prop = matches!(steps.first(), Some(Step::Prop(_)));
    let mut cur: Vec<ElementRef> = if root_prop {
        let sel = Selector::parse("body *").map_err(|e| format!("css_parse: {e:?}"))?;
        match doc.select(&sel).next() {
            Some(el) => vec![el],
            None => vec![],
        }
    } else {
        Vec::new()
    };
    let mut first = !root_prop;
    for step in &steps {
        match step {
            Step::Sel {
                css,
                text_contains,
                idx,
            } => {
                let mut next: Vec<ElementRef> = Vec::new();
                if first {
                    let sel = Selector::parse(css)
                        .map_err(|e| format!("css_parse: {css}: {e:?}"))?;
                    for el in doc.select(&sel) {
                        if let Some(tc) = text_contains {
                            let txt = norm_ws(&el.text().collect::<String>());
                            let attr_hit = el
                                .value()
                                .attr("value")
                                .map(|a| a.contains(tc))
                                .unwrap_or(false);
                            if txt.contains(tc) || attr_hit {
                                next.push(el);
                            }
                        } else {
                            next.push(el);
                        }
                    }
                    first = false;
                } else {
                    for parent in &cur {
                        let sel = Selector::parse(css)
                            .map_err(|e| format!("css_parse: {css}: {e:?}"))?;
                        for el in parent.select(&sel) {
                            if let Some(tc) = text_contains {
                                let txt = norm_ws(&el.text().collect::<String>());
                                let attr_hit = el
                                    .value()
                                    .attr("value")
                                    .map(|a| a.contains(tc))
                                    .unwrap_or(false);
                                if txt.contains(tc) || attr_hit {
                                    next.push(el);
                                }
                            } else {
                                next.push(el);
                            }
                        }
                    }
                }
                cur = apply_idx(next, idx);
                if cur.is_empty() {
                    break;
                }
            }
            Step::Prop(prop) => {
                let out: Vec<String> = cur
                    .iter()
                    .map(|el| extract_prop(el, prop, base))
                    .filter(|s| !s.trim().is_empty())
                    .collect();
                return Ok(out);
            }
        }
    }
    if list_mode {
        Ok(cur.iter().map(|el| el.html()).collect())
    } else {
        match cur.first() {
            Some(el) => Ok(vec![norm_ws(&el.text().collect::<String>())]),
            None => Ok(vec![]),
        }
    }
}

/// 返回匹配到的元素 outer HTML 列表。
pub fn eval_html_list(html: &str, rule: &str, base: &str) -> Result<Vec<String>, String> {
    run(html, rule, base, true)
}

/// 返回字符串结果（第一个非空）。
pub fn eval_html_string(html: &str, rule: &str, base: &str) -> Result<String, String> {
    let v = run(html, rule, base, false)?;
    // 多元素命中（如正文 #booktxt@p@html）以换行拼接，与 Legado getString 对齐
    Ok(v.into_iter().filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join("\n"))
}

/// 在已选元素 outer HTML 上抽取文本（给 getElements 用）。
pub fn outer_to_text(outer: &str) -> String {
    let doc = Html::parse_fragment(outer);
    norm_ws(&doc.root_element().text().collect::<String>())
}