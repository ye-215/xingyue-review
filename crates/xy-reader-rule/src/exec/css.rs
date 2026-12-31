//! CSS / Jsoup 伪类 lowering 辅助（XY-PLAN-013 §5.1 第 4 条）：`class.`/`tag.`/`id.`/`children.`/`text.`
//! 前缀、`:contains(...)`、`:matches(...)`、`!n` 排除、`.n`/`.a:b` 索引与 `[a:b]` 区间。
//! 伪类在此 lowering 为显式过滤字段，不依赖选择器库对 Jsoup 扩展的支持。

use std::sync::OnceLock;

use crate::ir::ast::IndexSpec;

pub const PROPS: &[&str] = &[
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

pub fn is_prop(tok: &str) -> bool {
    let l = tok.to_lowercase();
    PROPS.contains(&l.as_str()) || l.starts_with("data-") || l.starts_with("aria-")
}

/// 给未加引号的属性选择器值补引号（如 `[href^=/novel]` → `[href^="/novel"]`）。
pub fn normalize_css_attr(css: &str) -> String {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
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
    let re = RE.get_or_init(|| {
        regex::Regex::new(r#"(\[[A-Za-z0-9_-]+\s*[~|^$*]?=\s*)([^"'\]\s][^\]]*?)(\s*\])"#).unwrap()
    });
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

/// 顶层按 `@` 切分 DOM 规则 token（方括号内与引号内不切）。
pub fn split_dom_tokens(rule: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for ch in rule.chars() {
        if let Some(q) = quote {
            cur.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                cur.push(ch);
            }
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
    tokens
}

/// 解析方括号索引语法：`[0]`、`[-1]`、`[1:5]`、`[1:]`、`[:5]`、`[2,4]`、`[!0]`、`[!0:5]`、`[!0,2]`。
fn parse_bracket_index(inner: &str) -> Option<IndexSpec> {
    let inner = inner.trim();
    if let Some(rest) = inner.strip_prefix('!') {
        if rest.contains(':') {
            let (a, b) = rest.split_once(':')?;
            let a = a.trim();
            let b = b.trim();
            if a.is_empty() || b.is_empty() {
                return None;
            }
            let (a, b) = (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?);
            if a >= 0 && b >= 0 && a <= b {
                return Some(IndexSpec::ExcludeMany((a..=b).collect()));
            }
            if a < 0 && b < 0 && a <= b {
                return Some(IndexSpec::ExcludeMany((a..=b).collect()));
            }
            return None;
        }
        if rest.contains(',') {
            let nums = rest
                .split(',')
                .map(|x| x.trim().parse::<i64>().ok())
                .collect::<Option<Vec<_>>>()?;
            return Some(IndexSpec::ExcludeMany(nums));
        }
        return rest.trim().parse::<i64>().ok().map(IndexSpec::Exclude);
    }
    if inner.contains(':') {
        let (a, b) = inner.split_once(':')?;
        let a = a.trim();
        let b = b.trim();
        if a.is_empty() && b.is_empty() {
            return None;
        }
        let ai = if a.is_empty() {
            0
        } else {
            a.parse::<i64>().ok()?
        };
        let bi = if b.is_empty() {
            -1
        } else {
            b.parse::<i64>().ok()?
        };
        return Some(IndexSpec::Range(ai, bi));
    }
    if inner.contains(',') {
        let nums = inner
            .split(',')
            .map(|x| x.trim().parse::<i64>().ok())
            .collect::<Option<Vec<_>>>()?;
        return Some(IndexSpec::List(nums));
    }
    inner.parse::<i64>().ok().map(IndexSpec::Single)
}

/// 解析 token 尾部的索引扩展：`.n`、`.a:b`、`.n:m:k`、`!n`、`!n:m`、`[n]`、`[a:b]`、`[!n]` 等。
pub fn parse_index_suffix(tok: &str) -> (String, Option<IndexSpec>) {
    if tok.ends_with('.') && tok.len() > 1 {
        return (tok[..tok.len() - 1].to_string(), None);
    }
    if tok.ends_with(']') {
        if let Some(open) = tok.rfind('[') {
            let inner = &tok[open + 1..tok.len() - 1];
            let index_like = open > 0
                && !inner.is_empty()
                && inner
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '-' | ',' | ':' | '!'));
            if index_like {
                if let Some(spec) = parse_bracket_index(inner) {
                    return (tok[..open].to_string(), Some(spec));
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
                return (head.to_string(), Some(IndexSpec::Exclude(n)));
            }
        }
        if !head.is_empty() && num.contains(':') {
            let nums: Vec<i64> = num
                .split(':')
                .filter_map(|x| x.parse::<i64>().ok())
                .collect();
            let parts = num.split(':').count();
            if parts > 1 && nums.len() == parts {
                return (head.to_string(), Some(IndexSpec::ExcludeMany(nums)));
            }
        }
    }
    if let Some(pos) = tok.rfind('.') {
        let (head, tail) = tok.split_at(pos);
        let suf = &tail[1..];
        if !head.is_empty() && !suf.is_empty() {
            if suf.contains(':') {
                let nums: Vec<&str> = suf.split(':').collect();
                if nums
                    .iter()
                    .all(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit() || c == '-'))
                {
                    if nums.len() == 2 {
                        if let (Ok(ai), Ok(bi)) = (nums[0].parse::<i64>(), nums[1].parse::<i64>()) {
                            return (head.to_string(), Some(IndexSpec::Range(ai, bi)));
                        }
                    } else if nums.len() > 2 {
                        if let Ok(list) = nums
                            .iter()
                            .map(|x| x.parse::<i64>())
                            .collect::<Result<Vec<_>, _>>()
                        {
                            return (head.to_string(), Some(IndexSpec::List(list)));
                        }
                    }
                }
            } else if suf.chars().all(|c| c.is_ascii_digit() || c == '-') {
                if let Ok(n) = suf.parse::<i64>() {
                    return (head.to_string(), Some(IndexSpec::Single(n)));
                }
            }
        }
    }
    (tok.to_string(), None)
}

/// 转义 CSS 标识符中的 Tailwind/特殊字符（`/`、`:`、`[`、`]`、`#` 等），避免被当作伪类或属性选择器。
fn escape_css_ident(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || !ch.is_ascii() {
            out.push(ch);
        } else {
            out.push('\\');
            out.push(ch);
        }
    }
    out
}

/// Legado 前缀 lowering：`class.a b`、`tag.x`、`id.x`、`text.xxx`、`children.x`。
/// 返回（CSS，前缀文本包含过滤）。
pub fn css_of(tok: &str) -> (String, Option<String>) {
    if let Some(rest) = tok.strip_prefix("class.") {
        let class_sel = rest
            .split(|c: char| c.is_whitespace() || c == '.')
            .filter(|x| !x.is_empty())
            .map(|c| format!(".{}", escape_css_ident(c)))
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

fn extract_pseudo(css: &str, marker: &str) -> (String, Option<String>) {
    if let Some(pos) = css.find(marker) {
        let rest = &css[pos + marker.len()..];
        let mut depth = 1i32;
        let mut end = None;
        let mut quote: Option<char> = None;
        for (i, ch) in rest.char_indices() {
            if let Some(q) = quote {
                if ch == q {
                    quote = None;
                }
                continue;
            }
            match ch {
                '\'' | '"' => quote = Some(ch),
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
            let inner = rest[..e].trim().trim_matches(|c| c == '\'' || c == '"');
            let mut base = css[..pos].to_string();
            base.push_str(&rest[e + 1..]);
            return (base.trim().to_string(), Some(inner.to_string()));
        }
    }
    (css.to_string(), None)
}

pub fn extract_contains_pseudo(css: &str) -> (String, Option<String>) {
    let (css, value) = extract_pseudo(css, ":contains(");
    if value.is_some() {
        return (css, value);
    }
    let (css, value) = extract_pseudo(&css, ":containsOwn(");
    if value.is_some() {
        return (css, value);
    }
    extract_pseudo(&css, ":matchesWholeOwnText(")
}

pub fn extract_matches_pseudo(css: &str) -> (String, Option<String>) {
    extract_pseudo(css, ":matches(")
}

/// Jsoup 索引伪类：`:eq(n)`、`:gt(n)`、`:lt(n)`、`:first`、`:last`。
/// `gt(n)` 降为排除 `0..=n`，`lt(n)` 降为 `0..=n-1`，避免扩展 IR 的 IndexSpec 枚举。
pub fn extract_index_pseudo(css: &str) -> (String, Option<IndexSpec>) {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r":(eq|gt|lt)\(\s*(-?\d+)\s*\)").unwrap());
    if let Some(caps) = re.captures(css) {
        let whole = caps.get(0).unwrap();
        let kind = &caps[1];
        let n: i64 = caps[2].parse().unwrap_or(0);
        let spec = match kind {
            "eq" => IndexSpec::Single(n),
            "gt" => {
                if n < 0 {
                    IndexSpec::ExcludeMany(Vec::new())
                } else {
                    IndexSpec::ExcludeMany((0..=n).collect())
                }
            }
            _ => IndexSpec::Range(0, if n > 0 { n - 1 } else { -1 }),
        };
        let mut out = String::with_capacity(css.len());
        out.push_str(&css[..whole.start()]);
        out.push_str(&css[whole.end()..]);
        return (out.trim().to_string(), Some(spec));
    }
    if let Some(idx) = css.find(":first") {
        // `:first-child` 等标准结构伪类保持原样，仅识别独立的 Jsoup `:first`。
        let next = css[idx + 6..].chars().next();
        let boundary =
            !matches!(next, Some(ch) if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
        if boundary {
            let mut out = css.to_string();
            out.replace_range(idx..idx + 6, "");
            return (out, Some(IndexSpec::Single(0)));
        }
    }
    if let Some(idx) = css.find(":last") {
        let next = css[idx + 5..].chars().next();
        let boundary =
            !matches!(next, Some(ch) if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
        if boundary {
            let mut out = css.to_string();
            out.replace_range(idx..idx + 5, "");
            return (out, Some(IndexSpec::Single(-1)));
        }
    }
    (css.to_string(), None)
}
