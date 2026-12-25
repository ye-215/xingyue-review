//! 替换净化最小集（T14）：
//! - 书源 `ruleContent.replaceRegex` 的 `##正则##替换` 语义；
//! - 用户全局替换规则（正则/字面量，标题/正文/全部，按 `sort_order` 顺序应用）。

use regex::Regex;
use xy_domain::{ReplaceRule, ReplaceScope, XyError};

/// 顶层切分（跳过 `<js>...</js>` 与 `{{...}}` 内部的分隔符）。
fn split_top(rule: &str, sep: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = rule.chars().collect();
    let sep_chars: Vec<char> = sep.chars().collect();
    let mut i = 0usize;
    let mut brace = 0i32;
    let mut in_js = false;
    while i < chars.len() {
        let byte_pos: usize = chars[..i].iter().map(|c| c.len_utf8()).sum();
        let rest = &rule[byte_pos..];
        if !in_js && rest.starts_with("<js>") {
            in_js = true;
            cur.push(chars[i]);
            i += 1;
            continue;
        }
        if in_js && rest.starts_with("</js>") {
            in_js = false;
            for _ in 0..5 {
                if i < chars.len() {
                    cur.push(chars[i]);
                    i += 1;
                }
            }
            continue;
        }
        if !in_js && chars[i] == '{' && i + 1 < chars.len() && chars[i + 1] == '{' {
            brace += 1;
            cur.push('{');
            cur.push('{');
            i += 2;
            continue;
        }
        if !in_js && chars[i] == '}' && i + 1 < chars.len() && chars[i + 1] == '}' && brace > 0 {
            brace -= 1;
            cur.push('}');
            cur.push('}');
            i += 2;
            continue;
        }
        if brace == 0
            && !in_js
            && i + sep_chars.len() <= chars.len()
            && chars[i..i + sep_chars.len()] == sep_chars[..]
        {
            out.push(std::mem::take(&mut cur));
            i += sep_chars.len();
            continue;
        }
        cur.push(chars[i]);
        i += 1;
    }
    out.push(cur);
    out
}

/// 解析 `##pattern##replacement`（支持连续多段 `##p1##r1##p2##r2`）。
/// 不以 `##` 开头时，整串按单条正则（删除匹配）处理。
pub fn parse_legacy_replace_rule(raw: &str) -> Vec<(String, Option<String>)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if !trimmed.starts_with("##") {
        return vec![(trimmed.to_string(), None)];
    }
    let parts = split_top(trimmed, "##");
    let mut out = Vec::new();
    let mut i = 1usize;
    while i < parts.len() {
        let pat = parts[i].clone();
        let rep = if i + 1 < parts.len() {
            Some(parts[i + 1].clone())
        } else {
            None
        };
        if !pat.is_empty() {
            out.push((pat, rep));
        }
        i += 2;
    }
    out
}

/// 应用书源 `ruleContent.replaceRegex` 的 `##` 替换；非法正则退化为字面量替换（无替换串则保留原文）。
pub fn apply_legacy_replace_regex(text: &str, raw_rule: &str) -> String {
    let repls = parse_legacy_replace_rule(raw_rule);
    if repls.is_empty() {
        return text.to_string();
    }
    let mut out = text.to_string();
    for (pat, rep) in repls {
        match Regex::new(&pat) {
            Ok(re) => {
                let r = rep.unwrap_or_default();
                out = re.replace_all(&out, r.as_str()).to_string();
            }
            Err(_) => {
                if let Some(r) = rep {
                    out = out.replace(&pat, r.as_str());
                }
            }
        }
    }
    out
}

fn scope_applies(rule_scope: ReplaceScope, target: ReplaceScope) -> bool {
    match target {
        ReplaceScope::All => rule_scope == ReplaceScope::All,
        _ => rule_scope == target || rule_scope == ReplaceScope::All,
    }
}

/// 应用全局替换净化规则：仅启用项生效；按 `sort_order` 稳定排序（同序号保持输入顺序）；
/// 作用范围 `All` 同时作用于标题与正文。
pub fn apply_replace_rules(
    text: &str,
    rules: &[ReplaceRule],
    target: ReplaceScope,
) -> Result<String, XyError> {
    let mut selected: Vec<(usize, &ReplaceRule)> = rules
        .iter()
        .enumerate()
        .filter(|(_, r)| r.enabled && scope_applies(r.scope, target))
        .collect();
    selected.sort_by_key(|(idx, r)| (r.sort_order, *idx));

    let mut out = text.to_string();
    for (_, r) in selected {
        if r.pattern.is_empty() {
            continue;
        }
        if r.is_regex {
            let re = Regex::new(&r.pattern).map_err(|e| {
                let label = if r.name.trim().is_empty() {
                    r.pattern.clone()
                } else {
                    r.name.clone()
                };
                XyError::Parse {
                    message: format!("全局替换规则「{label}」正则无效: {e}"),
                }
            })?;
            out = re.replace_all(&out, r.replacement.as_str()).to_string();
        } else {
            out = out.replace(&r.pattern, &r.replacement);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(
        name: &str,
        pattern: &str,
        replacement: &str,
        is_regex: bool,
        scope: ReplaceScope,
        sort_order: i64,
    ) -> ReplaceRule {
        ReplaceRule {
            id: None,
            name: name.into(),
            group_name: None,
            pattern: pattern.into(),
            replacement: replacement.into(),
            is_regex,
            scope,
            enabled: true,
            sort_order,
            raw_json: "{}".into(),
        }
    }

    #[test]
    fn legacy_double_hash_delete_and_replace() {
        assert_eq!(
            apply_legacy_replace_regex("正文章广告节", "##广告"),
            "正文章节"
        );
        assert_eq!(
            apply_legacy_replace_regex("a1b22c", "##(\\d+)##<$1>"),
            "a<1>b<22>c"
        );
        // 多段替换
        assert_eq!(
            apply_legacy_replace_regex("foo bar baz", "##foo##FOO##bar"),
            "FOO  baz"
        );
        // 非法正则退化为字面量替换（无替换串则保留原文）
        assert_eq!(apply_legacy_replace_regex("a[b]c", r"##a[b##X"), "X]c");
        assert_eq!(apply_legacy_replace_regex("foo", "x##y"), "foo");
        assert_eq!(apply_legacy_replace_regex("foo", "##("), "foo");
    }

    #[test]
    fn legacy_js_markers_are_kept_for_caller() {
        let raw = "@js:result.replace(/x/g,'y')";
        assert_eq!(
            parse_legacy_replace_rule(raw),
            vec![(raw.to_string(), None)]
        );
        assert_eq!(apply_legacy_replace_regex("x", raw), "x");
    }

    #[test]
    fn global_rules_regex_and_literal_with_scope() {
        let rules = vec![
            rule("去广告", r"广告\d+", "", true, ReplaceScope::Content, 1),
            rule("改词", "旧词", "新词", false, ReplaceScope::All, 2),
            rule("标题清理", "【.*?】", "", true, ReplaceScope::Title, 0),
        ];
        let content =
            apply_replace_rules("旧词正文 广告123 旧词", &rules, ReplaceScope::Content).unwrap();
        assert_eq!(content, "新词正文  新词");
        let title = apply_replace_rules("【公告】旧词标题", &rules, ReplaceScope::Title).unwrap();
        assert_eq!(
            title, "新词标题",
            "Title 作用域不应用 Content 规则，All 规则生效"
        );
        let all_target = apply_replace_rules("旧词 广告1", &rules, ReplaceScope::All).unwrap();
        assert_eq!(all_target, "新词 广告1", "target=All 仅 All 规则");
    }

    #[test]
    fn global_rules_respect_order_disabled_and_empty_pattern() {
        let mut a = rule("b", "b", "B", false, ReplaceScope::Content, 2);
        let b = rule("a", "a", "A", false, ReplaceScope::Content, 1);
        let mut disabled = rule("off", "x", "y", false, ReplaceScope::Content, 0);
        disabled.enabled = false;
        let empty = rule("empty", "", "Z", false, ReplaceScope::Content, 0);
        // sort_order: a=1 先于 b=2；同序号保持输入顺序
        let same1 = rule("s1", "1", "一", false, ReplaceScope::Content, 5);
        let same2 = rule("s2", "一", "壹", false, ReplaceScope::Content, 5);
        let out = apply_replace_rules(
            "abx1",
            &[a.clone(), b, disabled, empty, same1, same2],
            ReplaceScope::Content,
        )
        .unwrap();
        assert_eq!(out, "ABx壹");
        a.enabled = false;
        let out = apply_replace_rules("b", &[a], ReplaceScope::Content).unwrap();
        assert_eq!(out, "b");
    }

    #[test]
    fn global_rules_invalid_regex_reports_error() {
        let bad = rule("坏规则", "(unclosed", "", true, ReplaceScope::Content, 0);
        let err = apply_replace_rules("正文", &[bad], ReplaceScope::Content).unwrap_err();
        match err {
            XyError::Parse { message } => {
                assert!(message.contains("正则无效") && message.contains("坏规则"))
            }
            other => panic!("unexpected: {other:?}"),
        }
    }
}
