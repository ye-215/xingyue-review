use scraper::{ElementRef, Html, Selector};
use xy_net::resolve_url;

#[derive(Debug, Clone)]
enum Idx {
    None,
    Single(i64),
    Range(i64, i64),
    List(Vec<i64>),
    Exclude(i64),
    ExcludeMany(Vec<i64>),
}

#[derive(Debug, Clone)]
enum Step {
    /// 选择器：css 或 `text.xxx` 文本包含
    Sel {
        css: String,
        text_contains: Option<String>,
        regex_text: Option<String>,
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
    // Legado 扩展：`sel[0:4]` / `sel[-1:-3]` 索引区间
    if tok.ends_with(']') {
        if let Some(open) = tok.rfind('[') {
            let inner = &tok[open + 1..tok.len() - 1];
            if !inner.contains('=') && inner.contains(':') && open > 0 {
                let parts: Vec<&str> = inner.split(':').collect();
                if parts.len() == 2 {
                    if let (Ok(a), Ok(b)) = (
                        parts[0].trim().parse::<i64>(),
                        parts[1].trim().parse::<i64>(),
                    ) {
                        return (tok[..open].to_string(), Idx::Range(a, b));
                    }
                }
            }
        }
    }
    if let Some(pos) = tok.rfind('!') {
        let (head, tail) = tok.split_at(pos);
        let num = &tail[1..];
        let num_clean = num.strip_prefix('-').unwrap_or(num);
        let head = head.trim_end_matches('.');
        if !head.is_empty()
            && !num_clean.is_empty()
            && num_clean.chars().all(|c| c.is_ascii_digit())
        {
            if let Ok(n) = num.parse::<i64>() {
                return (head.to_string(), Idx::Exclude(n));
            }
        }
        // Legado 扩展：`sel!-1:-2:-3` / `sel.!0:1:2` 排除多个索引
        if !head.is_empty() && num.contains(':') {
            let nums: Vec<i64> = num
                .split(':')
                .filter_map(|x| x.parse::<i64>().ok())
                .collect();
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
            if let Some(_colon) = suf.find(':') {
                let nums: Vec<&str> = suf.split(':').collect();
                if nums
                    .iter()
                    .all(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit() || c == '-'))
                {
                    if nums.len() == 2 {
                        if let (Ok(ai), Ok(bi)) = (nums[0].parse::<i64>(), nums[1].parse::<i64>()) {
                            return (head.to_string(), Idx::Range(ai, bi));
                        }
                    } else if nums.len() > 2 {
                        if let Ok(list) = nums
                            .iter()
                            .map(|x| x.parse::<i64>())
                            .collect::<Result<Vec<_>, _>>()
                        {
                            return (head.to_string(), Idx::List(list));
                        }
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
        // Legado 的 `class.a b` 表示同时具备多个 class 的元素。
        let class_sel = rest
            .split_whitespace()
            .filter(|x| !x.is_empty())
            .map(|c| format!(".{}", c.replace('.', "\\.")))
            .collect::<String>();
        if class_sel.is_empty() {
            (".".to_string(), None)
        } else {
            (class_sel, None)
        }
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
    // Legado 纯数字规则（常见于误填的 wordCount="0"）：按正文顶层子元素索引处理，避免 CSS 解析异常中断详情阶段。
    if tokens.len() == 1 {
        if let Ok(n) = tokens[0].parse::<i64>() {
            return Ok(vec![Step::Sel {
                css: "body > *".to_string(),
                text_contains: None,
                regex_text: None,
                idx: Idx::Single(n),
            }]);
        }
    }
    for (i, tok) in tokens.iter().enumerate() {
        if i > 0 && is_prop(tok) {
            steps.push(Step::Prop(tok.to_lowercase()));
            continue;
        }
        let (head, idx) = parse_index_suffix(tok);
        let (head2, regex_text) = extract_matches_pseudo(&head);
        let (head3, contains_text) = extract_contains_pseudo(&head2);
        let (css, prefix_contains) = css_of(&head3);
        let text_contains = prefix_contains.or(contains_text);
        steps.push(Step::Sel {
            css,
            text_contains,
            regex_text,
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
        Idx::List(ns) => {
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
            if raw.starts_with("javascript:") || raw.starts_with("#") || raw.starts_with("mailto:")
            {
                raw.to_string()
            } else if let Some((url_part, opts_part)) = split_trailing_json_options(raw) {
                // Legado 章节 URL 可带 `,{options}`；只解析 URL 部分，避免 url::Url 把 JSON 百分号编码
                format!("{}{}", resolve_url(base, url_part), opts_part)
            } else {
                resolve_url(base, raw)
            }
        }
        _ => raw.to_string(),
    }
}

fn split_trailing_json_options(raw: &str) -> Option<(&str, &str)> {
    let pos = raw.rfind(",{")?;
    let tail = &raw[pos + 1..];
    match serde_json::from_str::<serde_json::Value>(tail) {
        Ok(serde_json::Value::Object(_)) => Some((&raw[..pos], &raw[pos..])),
        _ => None,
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
    let rtrim = rule.trim();
    if rtrim.starts_with("//") || rtrim.starts_with("@xpath:") {
        return run_xpath(
            html,
            rtrim.trim_start_matches("@xpath:").trim(),
            base,
            list_mode,
        );
    }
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
                regex_text,
                idx,
            } => {
                let mut next: Vec<ElementRef> = Vec::new();
                if first {
                    let sel = Selector::parse(&normalize_css_attr(css))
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
                        let sel = Selector::parse(&normalize_css_attr(css))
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
                if let Some(rx) = regex_text {
                    if let Ok(re) = regex::Regex::new(rx) {
                        next.retain(|el| {
                            let txt = norm_ws(&el.text().collect::<String>());
                            let href = el.value().attr("href").unwrap_or("");
                            re.is_match(&txt) || re.is_match(href)
                        });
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
    Ok(v.into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n"))
}

/// 在已选元素 outer HTML 上抽取文本（给 getElements 用）。
pub fn outer_to_text(outer: &str) -> String {
    let doc = Html::parse_fragment(outer);
    norm_ws(&doc.root_element().text().collect::<String>())
}

/// jsoup 互操作最小实现：选择 HTML 片段/文档并返回 outer HTML 列表。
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
            resolve_url(base, v)
        }
    } else {
        el.value().attr(name).unwrap_or("").to_string()
    }
}

/// 给未加引号的属性选择器值补引号（如 `[href^=/novel]` -> `[href^="/novel"]`）。
#[allow(dead_code)]
fn normalize_jsoup_selector(css: &str) -> String {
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

fn extract_contains_pseudo(css: &str) -> (String, Option<String>) {
    if let Some(pos) = css.find(":contains(") {
        let rest = &css[pos + 10..];
        let mut depth = 1i32;
        let mut end = None;
        for (i, ch) in rest.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        if let Some(e) = end {
            let text = rest[..e]
                .trim()
                .trim_matches(|c| c == '\'' || c == '"')
                .to_string();
            let mut base = css[..pos].to_string();
            base.push_str(&rest[e + 1..]);
            return (base.trim().to_string(), Some(text));
        }
    }
    (css.to_string(), None)
}

fn extract_matches_pseudo(css: &str) -> (String, Option<String>) {
    if let Some(pos) = css.find(":matches(") {
        let rest = &css[pos + 9..];
        let mut depth = 1i32;
        let mut end = None;
        for (i, ch) in rest.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        if let Some(e) = end {
            let regex = rest[..e].to_string();
            let mut base = css[..pos].to_string();
            base.push_str(&rest[e + 1..]);
            return (base.trim().to_string(), Some(regex));
        }
    }
    (css.to_string(), None)
}

/// 简化 XPath 子集：`//tag[@attr="v"]`, `/child`, `[tag]`, `[-1]`, `following-sibling::tag`。
fn run_xpath(html: &str, xp: &str, _base: &str, list_mode: bool) -> Result<Vec<String>, String> {
    let doc = Html::parse_document(html);
    let root = doc.root_element();
    let xp = xp.trim();
    let mut rest = xp;
    let mut cur: Vec<ElementRef> = Vec::new();
    let mut first = true;
    while !rest.is_empty() {
        let (descendant, r2) = if let Some(r) = rest.strip_prefix("//") {
            (true, r)
        } else if let Some(r) = rest.strip_prefix('/') {
            (false, r)
        } else {
            (true, rest)
        };
        rest = r2;
        let mut depth = 0i32;
        let mut cut = rest.len();
        for (i, ch) in rest.char_indices() {
            match ch {
                '[' => depth += 1,
                ']' => depth -= 1,
                '/' if depth == 0 => {
                    cut = i;
                    break;
                }
                _ => {}
            }
        }
        let seg = &rest[..cut];
        rest = &rest[cut..];
        let seg = seg.trim();
        if seg.is_empty() {
            continue;
        }
        let (axis, seg) = if let Some(p) = seg.find("::") {
            (&seg[..p], &seg[p + 2..])
        } else {
            ("", seg)
        };
        let (name, pred) = if let Some(open) = seg.find('[') {
            if let Some(close) = seg.rfind(']') {
                (&seg[..open], Some(&seg[open + 1..close]))
            } else {
                (seg, None)
            }
        } else {
            (seg, None)
        };
        let name = name.trim();
        let mut next: Vec<ElementRef> = Vec::new();
        if first {
            let iter_desc = descendant || axis.is_empty();
            if iter_desc {
                for el in root.descendants().filter_map(|n| ElementRef::wrap(n)) {
                    if name == "*" || el.value().name() == name {
                        next.push(el);
                    }
                }
            } else {
                for el in root.children().filter_map(|n| ElementRef::wrap(n)) {
                    if name == "*" || el.value().name() == name {
                        next.push(el);
                    }
                }
            }
            first = false;
        } else {
            for el in &cur {
                if axis == "following-sibling" {
                    for sib in el.next_siblings() {
                        if let Some(s) = ElementRef::wrap(sib) {
                            if name == "*" || s.value().name() == name {
                                next.push(s);
                            }
                        }
                    }
                } else if descendant {
                    for d in el.descendants().filter_map(|n| ElementRef::wrap(n)) {
                        if name == "*" || d.value().name() == name {
                            next.push(d);
                        }
                    }
                } else {
                    for c in el.children().filter_map(|n| ElementRef::wrap(n)) {
                        if name == "*" || c.value().name() == name {
                            next.push(c);
                        }
                    }
                }
            }
        }
        if let Some(p) = pred {
            let p = p.trim();
            if let Some(attr) = p.strip_prefix('@') {
                if let Some((k, v)) = attr.split_once('=') {
                    let k = k.trim();
                    let v = v.trim().trim_matches('"').trim_matches('\'');
                    next.retain(|e| e.value().attr(k) == Some(v));
                } else {
                    next.retain(|e| e.value().attr(attr.trim()).is_some());
                }
            } else if let Ok(idx) = p.parse::<i64>() {
                let len = next.len() as i64;
                let real = if idx < 0 { len + idx } else { idx };
                next = if real >= 0 && real < len {
                    vec![next[real as usize]]
                } else {
                    vec![]
                };
            } else if !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '*' || c == '-')
            {
                next.retain(|e| {
                    e.children()
                        .filter_map(|n| ElementRef::wrap(n))
                        .any(|c| c.value().name() == p)
                });
            }
        }
        cur = next;
        if cur.is_empty() {
            break;
        }
    }
    if list_mode {
        Ok(cur.iter().map(|e| e.html()).collect())
    } else {
        Ok(cur
            .first()
            .map(|e| vec![norm_ws(&e.text().collect::<String>())])
            .unwrap_or_default())
    }
}
