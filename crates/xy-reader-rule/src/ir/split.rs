//! 顶层切分与指令抽取（## 替换、@put、@get、JS 标记），全部基于 lexer（禁止裸 split）。

use super::ast::PutOp;
use super::lexer::{find_top_level, split_top, LexError, Spanned};

/// 顶层切分封装（错误带上原始规则文本的字节区间）。
pub fn split(rule: &str, sep: &str) -> Result<Vec<Spanned>, LexError> {
    split_top(rule, sep)
}

/// 拆分 `##regex##repl`：首个 `##` 由 lexer 定位（保护 JS 尾部/引号/括号/模板）；
/// 后续交替段按 Legado 口径以字面 `##` 分隔（替换文本可含引号/括号等任意字符）。
pub fn split_replacements(
    rule: &str,
) -> Result<(String, Vec<(String, Option<String>, usize)>), LexError> {
    let Some(pos) = find_top_level(rule, "##") else {
        return Ok((rule.to_string(), Vec::new()));
    };
    let base = rule[..pos].to_string();
    let tail = &rule[pos + 2..];
    let parts: Vec<&str> = tail.split("##").collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < parts.len() {
        let pat = parts[i].to_string();
        let rep = if i + 1 < parts.len() {
            Some(parts[i + 1].to_string())
        } else {
            None
        };
        out.push((pat, rep, pos + 2));
        i += 2;
    }
    Ok((base, out))
}

/// 整个规则就是 `@get:{key}` 时返回 key。
pub fn whole_get_key(rule: &str) -> Option<String> {
    let t = rule.trim();
    let rest = t.strip_prefix("@get:{")?.strip_suffix('}')?;
    if rest.contains('}') {
        None
    } else {
        Some(rest.trim().to_string())
    }
}

/// 规则内是否还有（非整条规则的）内嵌 `@get:{...}`。
pub fn has_inline_get(rule: &str) -> bool {
    rule.contains("@get:{") && whole_get_key(rule).is_none()
}

/// 抽取所有顶层 `@put:{...}` 块（花括号配对，字符串内逗号/冒号/括号不切分）。
/// 返回（去掉 put 块后的规则，put 列表）。旧引擎只抽取第一个块，本实现支持多个且语义一致。
pub fn extract_puts(rule: &str) -> Result<(String, Vec<PutOp>), LexError> {
    let mut remaining = rule.to_string();
    let mut puts = Vec::new();
    loop {
        let Some(pos) = find_top_level(&remaining, "@put:{") else {
            break;
        };
        let after = &remaining[pos + 6..];
        let mut depth = 1i32;
        let mut end = None;
        let mut in_str: Option<char> = None;
        let mut escape = false;
        for (i, ch) in after.char_indices() {
            if let Some(q) = in_str {
                if escape {
                    escape = false;
                } else if ch == '\\' {
                    escape = true;
                } else if ch == q {
                    in_str = None;
                }
                continue;
            }
            match ch {
                '"' | '\'' => in_str = Some(ch),
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            return Err(LexError::new(
                "unclosed_put",
                "@put:{ 花括号未闭合",
                pos,
                remaining.len(),
            ));
        };
        let inner = &after[..end];
        parse_put_pairs(inner, &mut puts);
        let mut new_rule = String::new();
        new_rule.push_str(&remaining[..pos]);
        new_rule.push_str(&after[end + 1..]);
        remaining = new_rule;
        if puts.len() > 64 {
            break;
        }
    }
    Ok((remaining, puts))
}

/// 按 Legado 对象字面量解析 `k:"rule", a:"rule"`（键可省引号；值可含逗号/转义）。
fn parse_put_pairs(inner: &str, out: &mut Vec<PutOp>) {
    let mut segments: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_str: Option<char> = None;
    let mut escape = false;
    for ch in inner.chars() {
        if let Some(q) = in_str {
            cur.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == q {
                in_str = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                in_str = Some(ch);
                cur.push(ch);
            }
            ',' => segments.push(std::mem::take(&mut cur)),
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        segments.push(cur);
    }
    for seg in segments {
        let seg = seg.trim();
        let Some((k, v)) = seg.split_once(':') else {
            continue;
        };
        let key = k.trim().trim_matches('"').trim_matches('\'').to_string();
        let raw_val = v.trim();
        let val = if raw_val.starts_with('"') || raw_val.starts_with('\'') {
            let quote = raw_val.chars().next().unwrap_or('"');
            serde_json::from_str::<String>(raw_val)
                .ok()
                .unwrap_or_else(|| {
                    raw_val
                        .trim_matches(quote)
                        .replace("\\\"", "\"")
                        .replace("\\'", "'")
                })
        } else {
            raw_val.to_string()
        };
        if !key.is_empty() {
            out.push(PutOp { key, value: val });
        }
    }
}

/// 查找顶层 `<js>` 位置（引号/括号内不算）。
pub fn find_js_tag(rule: &str) -> Option<usize> {
    find_top_level(rule, "<js>")
}

/// 查找顶层 `@js:` 位置（非纯前缀时用）。
pub fn find_at_js(rule: &str) -> Option<usize> {
    find_top_level(rule, "@js:")
}

/// 在 `<js>` 代码块内找配对的 `</js>`（JS 代码里的 `</js>` 字符串罕见，按首个匹配）。
pub fn find_close_js(rule: &str, tag_pos: usize) -> Option<usize> {
    rule[tag_pos + 4..].find("</js>").map(|p| tag_pos + 4 + p)
}
