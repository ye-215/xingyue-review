//! Legado 规则前端编译器：词法切分 → 指令抽取 → AST/IR → 静态校验（XY-SPEC-005 v0.2 §3–§4）。
//! 编译期诊断带字段、规则片段与字节 Span；不支持/非法语法直接拒绝，不落运行期静默失败。

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;

use super::ast::*;
use super::lexer::LexError;
use super::split::{
    extract_puts, find_at_js, find_close_js, find_js_tag, has_inline_get, split,
    split_replacements, whole_get_key,
};
pub use super::template_compile::compile_template;
use super::validate;
mod connectors;
use connectors::{check_connector, validate_js_directives, validate_puts};
mod url_rule;
use url_rule::{compile_url_field, is_url_field};
mod source;
use crate::exec::css::{
    css_of, extract_contains_pseudo, extract_index_pseudo, extract_matches_pseudo, is_prop,
    parse_index_suffix, split_dom_tokens,
};
use crate::exec::fastpath::validate_css;
use crate::exec::regex::{CompiledRegex, RegexBudget};
use crate::exec::xpath;
pub use source::compile_source;
use xy_reader_model::failure::{RuleDiagnostic, RuleSpan, RuleStage};

const URL_ONLY_FIELDS: &[&str] = &["searchUrl", "exploreUrl", "replaceRegex"];

/// 字段取值语义表：URL 单值字段与 URL 模板字段在这里显式归类，
/// 运行期只消费 `CompiledRule.value_mode`，避免在求值器里散落字段名判断。
fn value_mode_for_field(field: &str) -> ValueMode {
    if is_url_field(field) {
        // 具体字符集由 compile_url_field 根据 URL options 覆盖。
        ValueMode::UrlTemplate {
            charset: "utf-8".to_string(),
        }
    } else if matches!(field, "bookUrl" | "tocUrl")
        || field.ends_with(".bookUrl")
        || field.ends_with(".tocUrl")
    {
        ValueMode::SingleUrl
    } else {
        ValueMode::Text
    }
}

/// 大小写不敏感前缀剥离（`@JSon:`/`@JSON:`/`@XPath:`/`@css:` 等历史写法归一化）。
pub(crate) fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() < prefix.len() || !s.is_char_boundary(prefix.len()) {
        return None;
    }
    if s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

pub(crate) fn diag(
    code: &str,
    msg: impl Into<String>,
    field: &str,
    rule: &str,
    start: usize,
    end: usize,
) -> RuleDiagnostic {
    RuleDiagnostic::error(
        code,
        msg,
        field,
        rule,
        RuleSpan::new(start.min(rule.len()), end.min(rule.len())),
    )
}

pub(crate) fn lex_diag(e: LexError, field: &str, rule: &str) -> RuleDiagnostic {
    diag(e.code, e.message, field, rule, e.start, e.end)
}

/// 编译单条规则；失败返回全部编译期诊断（不会部分成功）。
pub fn compile_rule(rule: &str, field: &str) -> Result<CompiledRule, Vec<RuleDiagnostic>> {
    compile_rule_opts(rule, field, true)
}

/// 同 `compile_rule`，但不再把 `@get:{...}` 提升为 InlineGet（变量已展开后的二次编译）。
pub(crate) fn compile_rule_no_inline(
    rule: &str,
    field: &str,
) -> Result<CompiledRule, Vec<RuleDiagnostic>> {
    compile_rule_opts(rule, field, false)
}

fn compile_rule_opts(
    rule: &str,
    field: &str,
    allow_inline: bool,
) -> Result<CompiledRule, Vec<RuleDiagnostic>> {
    let mut diags = Vec::new();
    let trimmed = rule.trim();
    if trimmed.is_empty() {
        return Ok(CompiledRule {
            field: field.to_string(),
            source: rule.to_string(),
            pipeline: Pipeline::default(),
            value_mode: value_mode_for_field(field),
        });
    }
    if is_url_field(field) {
        return compile_url_field(rule, field);
    }
    if let Some(key) = whole_get_key(trimmed) {
        return Ok(CompiledRule {
            field: field.to_string(),
            source: rule.to_string(),
            pipeline: Pipeline {
                main: MainExpr::Get { key },
                replacements: vec![],
                puts: vec![],
            },
            value_mode: value_mode_for_field(field),
        });
    }
    if trimmed.starts_with(':')
        && !trimmed.starts_with("://")
        && !trimmed.contains("||")
        && !trimmed.contains("&&")
        && !trimmed.contains("%%")
    {
        let pattern = trimmed[1..].to_string();
        return match CompiledRegex::compile(&pattern, &RegexBudget::default()) {
            Ok(_) => Ok(CompiledRule {
                field: field.to_string(),
                source: rule.to_string(),
                pipeline: Pipeline {
                    main: MainExpr::Plain(PlainExpr::RegexList { pattern }),
                    replacements: vec![],
                    puts: vec![],
                },
                value_mode: value_mode_for_field(field),
            }),
            Err(e) => Err(vec![diag(
                crate::exec::regex::regex_error_code(&e),
                e,
                field,
                rule,
                0,
                rule.len(),
            )]),
        };
    }
    let xpath_prefixed = strip_prefix_ci(trimmed, "@xpath:").is_some();
    let pure_xpath = (trimmed.starts_with("//") || xpath_prefixed)
        && !trimmed.contains("##")
        && !trimmed.contains("||")
        && !trimmed.contains("&&")
        && !trimmed.contains("%%")
        && !trimmed.contains("@put:")
        && !trimmed.contains("@get:")
        && !trimmed.contains("@js:")
        && !trimmed.contains("<js>")
        && !trimmed.contains("{{");
    if pure_xpath {
        let expr = if xpath_prefixed {
            &trimmed["@xpath:".len()..]
        } else {
            trimmed
        }
        .trim();
        let main = compile_xpath(expr, field, rule)?;
        return Ok(CompiledRule {
            field: field.to_string(),
            source: rule.to_string(),
            pipeline: Pipeline {
                main,
                replacements: vec![],
                puts: vec![],
            },
            value_mode: value_mode_for_field(field),
        });
    }
    let (no_puts, puts) = match extract_puts(trimmed) {
        Ok(v) => v,
        Err(e) => return Err(vec![lex_diag(e, field, rule)]),
    };
    let (base, raw_repls) = match split_replacements(&no_puts) {
        Ok(v) => v,
        Err(e) => return Err(vec![lex_diag(e, field, rule)]),
    };
    let budget = RegexBudget::default();
    let mut replacements = Vec::new();
    for (pattern, replacement, offset) in raw_repls {
        if pattern.is_empty() {
            // 旧引擎 apply_replacements 跳过空 pattern；兼容空替换段（如 `rule##`）。
            continue;
        }
        match CompiledRegex::compile(&pattern, &budget) {
            Ok(re) => replacements.push(ReplaceOp {
                pattern,
                replacement,
                regex: Arc::new(re),
            }),
            Err(e) => diags.push(diag(
                crate::exec::regex::regex_error_code(&e),
                e,
                field,
                rule,
                offset,
                (offset + pattern.len()).min(rule.len()),
            )),
        }
    }
    let main = match compile_expr(base.trim(), field, rule, allow_inline) {
        Ok(m) => m,
        Err(mut e) => {
            diags.append(&mut e);
            MainExpr::Empty
        }
    };
    diags.extend(validate_puts(&puts, field, rule));
    if let Some(d) = validate_js_directives(&base, &main, field, rule) {
        diags.push(d);
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    Ok(CompiledRule {
        field: field.to_string(),
        source: rule.to_string(),
        pipeline: Pipeline {
            main,
            replacements,
            puts,
        },
        value_mode: value_mode_for_field(field),
    })
}

pub(crate) fn compile_expr(
    rule: &str,
    field: &str,
    whole: &str,
    allow_inline: bool,
) -> Result<MainExpr, Vec<RuleDiagnostic>> {
    let t = rule.trim();
    if t.is_empty() {
        return Ok(MainExpr::Empty);
    }
    if whole_get_key(t).is_some() {
        return Ok(MainExpr::Get {
            key: whole_get_key(t).unwrap_or_default(),
        });
    }
    // 纯 JS 前缀：内部可含 `||`/`&&`，必须先整体编译
    if t.starts_with("@js:") || t.starts_with("js:") {
        let (kind, code) = if let Some(c) = t.strip_prefix("@js:") {
            (ScriptKind::AtJs, c)
        } else {
            (ScriptKind::JsPrefix, t.strip_prefix("js:").unwrap_or(""))
        };
        return Ok(MainExpr::Js {
            kind,
            script: code.to_string(),
            template: true,
        });
    }
    if t.starts_with("<js>") {
        let Some(close) = find_close_js(t, 0) else {
            return Err(vec![diag(
                "unclosed_js_tag",
                "<js> 缺少 </js>",
                field,
                whole,
                0,
                t.len(),
            )]);
        };
        let code = t[4..close].to_string();
        let tail = t[close + 5..].trim();
        if tail.is_empty() {
            return Ok(MainExpr::Js {
                kind: ScriptKind::TagJs,
                script: code,
                template: true,
            });
        }
        let tail_plan = compile_expr(tail, field, whole, allow_inline)?;
        return Ok(MainExpr::JsWithTail {
            kind: ScriptKind::TagJs,
            script: code,
            tail: Box::new(tail_plan),
        });
    }
    if allow_inline && has_inline_get(t) {
        return Ok(MainExpr::InlineGet { raw: t.to_string() });
    }
    // 连接符：`||`（Alt）、`&&`（Concat）、`%%`（Interleave，交替取值）；
    // 只允许连接同种规则，且不能连接 JS/正则（compile/connectors.rs）。
    for (sep, kind) in [("||", "||"), ("&&", "&&"), ("%%", "%%")] {
        let parts = split(t, sep).map_err(|e| vec![lex_diag(e, field, whole)])?;
        if parts.len() > 1 {
            let mut branches = Vec::with_capacity(parts.len());
            for p in parts {
                branches.push(compile_expr(p.text.trim(), field, whole, allow_inline)?);
            }
            check_connector(&branches, kind, field, whole)?;
            return Ok(match sep {
                "||" => MainExpr::Alt(branches),
                "&&" => MainExpr::Concat(branches),
                _ => MainExpr::Interleave(branches),
            });
        }
    }
    // JS 中段/尾段：selector<js>code</js>tail 或 selector@js:code
    if let Some(pos) = find_js_tag(t) {
        if pos > 0 {
            let Some(close) = find_close_js(t, pos) else {
                return Err(vec![diag(
                    "unclosed_js_tag",
                    "<js> 缺少 </js>",
                    field,
                    whole,
                    pos,
                    t.len(),
                )]);
            };
            let sel_src = t[..pos].trim();
            // 选择器本身可以是模板/URL 常量/规则表达式；统一按 compile_expr 分支编译，
            // 避免 `{{...}}`、`https://...{{$.id}}` 等被误当 CSS 选择器校验。
            let selector = compile_expr(sel_src, field, whole, allow_inline)?;
            let script = t[pos + 4..close].to_string();
            let tail = t[close + 5..].trim();
            let tail_plan = if tail.is_empty() {
                None
            } else {
                Some(Box::new(compile_expr(tail, field, whole, allow_inline)?))
            };
            return Ok(MainExpr::SelectorJs {
                selector: Box::new(selector),
                kind: ScriptKind::MiddleTagJs,
                script,
                tail: tail_plan,
                template: tail.is_empty(),
            });
        }
    }
    if let Some(pos) = find_at_js(t) {
        if pos > 0 {
            let selector = compile_expr(t[..pos].trim(), field, whole, allow_inline)?;
            let script = t[pos + 4..].to_string();
            return Ok(MainExpr::SelectorJs {
                selector: Box::new(selector),
                kind: ScriptKind::TailAtJs,
                script,
                tail: None,
                template: true,
            });
        }
    }
    if t.contains("{{") || t.contains("{$") {
        let parts = compile_template(t, field, whole)?;
        return Ok(MainExpr::Template {
            parts,
            json_context: false,
        });
    }
    if let Some(rest) = t.strip_prefix("@@") {
        return compile_expr(rest.trim(), field, whole, allow_inline);
    }
    compile_plain(t, field, whole)
}

mod compile_parts;
use compile_parts::{compile_plain, compile_xpath};
