//! 模板编译：`{{...}}` 与单花括号 `{$...}` 切成字面量与表达式片段。
//! 上下文规则（XY-SPEC-005 v0.2 校订 1 §3/§4）：普通字段默认 JS，`@@`/`@css:`/
//! `@xpath:`/`//`/`@json:`/`$.` 显式切到规则求值；搜索/发现 URL 只允许 JS 表达式。

use std::sync::Arc;

use super::split::split_replacements;
use crate::exec::regex::{regex_error_code, CompiledRegex, RegexBudget};
use crate::ir::ast::{ReplaceOp, TemplateFlag, TemplatePart};
use crate::ir::compile::{compile_expr, diag, lex_diag};
use xy_reader_model::failure::RuleDiagnostic;

/// 模板所在上下文。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateContext {
    RuleField,
    Url,
}

/// URL 字段模板收尾：把内置变量 `key/searchKey/page` 固定为 `UrlVar` 节点，
/// 保证 `{{key}}` 在正常模板与 `@js:` 返回的 URL 残片中走同一套字符集编码。
pub(crate) fn tag_url_template_parts(parts: Vec<TemplatePart>, charset: &str) -> Vec<TemplatePart> {
    parts
        .into_iter()
        .map(|part| match part {
            TemplatePart::JsExpr {
                script,
                replacements,
            } if replacements.is_empty() => {
                let name = script.trim();
                if matches!(name, "key" | "searchKey" | "page") {
                    TemplatePart::UrlVar {
                        name: name.to_string(),
                        charset: charset.to_string(),
                    }
                } else {
                    TemplatePart::JsExpr {
                        script,
                        replacements,
                    }
                }
            }
            other => other,
        })
        .collect()
}

/// 模板编译（普通规则字段上下文）。
pub fn compile_template(
    tpl: &str,
    field: &str,
    whole: &str,
) -> Result<Vec<TemplatePart>, Vec<RuleDiagnostic>> {
    compile_template_in(tpl, field, whole, TemplateContext::RuleField)
}

/// 按上下文编译模板（URL 字段走 `TemplateContext::Url`）。
pub fn compile_template_in(
    tpl: &str,
    field: &str,
    whole: &str,
    ctx: TemplateContext,
) -> Result<Vec<TemplatePart>, Vec<RuleDiagnostic>> {
    let chars: Vec<(usize, char)> = tpl.char_indices().collect();
    let mut parts = Vec::new();
    let mut lit = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let (bi, ch) = chars[i];
        if ch == '{' && i + 1 < chars.len() && chars[i + 1].1 == '{' {
            let mut j = i + 2;
            let mut end = None;
            while j + 1 < chars.len() {
                if chars[j].1 == '}' && chars[j + 1].1 == '}' {
                    end = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(end_j) = end {
                if !lit.is_empty() {
                    parts.push(TemplatePart::Literal(std::mem::take(&mut lit)));
                }
                let expr: String = chars[i + 2..end_j].iter().map(|(_, c)| *c).collect();
                parts.push(compile_template_expr(&expr, field, whole, ctx)?);
                i = end_j + 2;
                continue;
            }
            return Err(vec![diag(
                "unclosed_template",
                "{{ 模板未闭合",
                field,
                whole,
                bi,
                tpl.len(),
            )]);
        }
        if ctx == TemplateContext::Url && ch == '<' && i + 1 < chars.len() && chars[i + 1].1 == ','
        {
            // URL 分页简写 `<,...>`：`<,` 与 `>` 是分隔符不输出，内部按 URL 模板递归求值。
            let mut end = None;
            for (k, (_, c)) in chars.iter().enumerate().skip(i + 2) {
                if *c == '>' {
                    end = Some(k);
                    break;
                }
            }
            let Some(end_i) = end else {
                return Err(vec![diag(
                    "unclosed_template",
                    "<, 模板未闭合（缺少 '>'）",
                    field,
                    whole,
                    bi,
                    tpl.len(),
                )]);
            };
            if !lit.is_empty() {
                parts.push(TemplatePart::Literal(std::mem::take(&mut lit)));
            }
            let inner: String = chars[i + 2..end_i].iter().map(|(_, c)| *c).collect();
            parts.extend(compile_template_in(&inner, field, whole, ctx)?);
            i = end_i + 1;
            continue;
        }
        if ch == '{' && i + 1 < chars.len() && chars[i + 1].1 == '$' {
            if let Some(rel) = chars[i + 1..].iter().position(|(_, c)| *c == '}') {
                let end_i = i + 1 + rel;
                if !lit.is_empty() {
                    parts.push(TemplatePart::Literal(std::mem::take(&mut lit)));
                }
                let expr: String = chars[i + 1..end_i].iter().map(|(_, c)| *c).collect();
                parts.push(compile_template_expr(&expr, field, whole, ctx)?);
                i = end_i + 1;
                continue;
            }
            return Err(vec![diag(
                "unclosed_template",
                "{$...} 模板未闭合",
                field,
                whole,
                bi,
                tpl.len(),
            )]);
        }
        lit.push(ch);
        i += 1;
    }
    if !lit.is_empty() {
        parts.push(TemplatePart::Literal(lit));
    }
    Ok(parts)
}

fn compile_template_expr(
    expr: &str,
    field: &str,
    whole: &str,
    ctx: TemplateContext,
) -> Result<TemplatePart, Vec<RuleDiagnostic>> {
    let e = expr.trim();
    if e.is_empty() {
        return Ok(TemplatePart::Literal(String::new()));
    }
    let (path_part, raw_repls) =
        split_replacements(e).map_err(|err| vec![lex_diag(err, field, whole)])?;
    let budget = RegexBudget::default();
    let mut repls = Vec::new();
    for (pattern, replacement, _) in raw_repls {
        match CompiledRegex::compile(&pattern, &budget) {
            Ok(re) => repls.push(ReplaceOp {
                pattern,
                replacement,
                regex: Arc::new(re),
            }),
            Err(err) => {
                return Err(vec![diag(
                    regex_error_code(&err),
                    err,
                    field,
                    whole,
                    0,
                    whole.len(),
                )])
            }
        }
    }
    let p = path_part.trim();
    if p.len() >= 2
        && ((p.starts_with('"') && p.ends_with('"')) || (p.starts_with('\'') && p.ends_with('\'')))
    {
        return Ok(TemplatePart::Literal(p[1..p.len() - 1].to_string()));
    }
    if ctx == TemplateContext::Url
        && (p.starts_with('$') || p.starts_with('@') || p.starts_with("//"))
    {
        if let Some(script) = p.strip_prefix("@js:") {
            return Ok(TemplatePart::JsExpr {
                script: script.to_string(),
                replacements: repls,
            });
        }
        return Err(vec![diag(
            "template_context_js_only",
            "searchUrl/exploreUrl templates only evaluate JS expressions",
            field,
            whole,
            0,
            whole.len(),
        )]);
    }
    if p.starts_with("@@") {
        let plan = compile_expr(p.strip_prefix("@@").unwrap_or(p).trim(), field, whole, true)?;
        return Ok(TemplatePart::RuleRef {
            plan: Box::new(plan),
            replacements: repls,
            flag: TemplateFlag::DefaultRule,
        });
    }
    if let Some(script) = p.strip_prefix("@js:") {
        return Ok(TemplatePart::JsExpr {
            script: script.to_string(),
            replacements: repls,
        });
    }
    if p.starts_with("@json:") || p.starts_with("@css:") || p.starts_with("@xpath:") {
        let plan = compile_expr(p, field, whole, true)?;
        return Ok(TemplatePart::RuleRef {
            plan: Box::new(plan),
            replacements: repls,
            flag: TemplateFlag::ExplicitRule,
        });
    }
    if p.starts_with('$') {
        // 与旧引擎一致：模板内 JSONPath 非法不在编译期拒绝，运行期输出空串
        return Ok(TemplatePart::JsonPath {
            path: p.to_string(),
            replacements: repls,
        });
    }
    if p.starts_with("//") || p.starts_with('@') {
        // `//` 为显式 XPath；单 `@规则` 为旧方言兼容，均保留 ExplicitRule 标志。
        let sub = p.strip_prefix("@@").unwrap_or(p);
        let plan = compile_expr(sub.trim(), field, whole, true)?;
        return Ok(TemplatePart::RuleRef {
            plan: Box::new(plan),
            replacements: repls,
            flag: TemplateFlag::ExplicitRule,
        });
    }
    Ok(TemplatePart::JsExpr {
        script: p.to_string(),
        replacements: repls,
    })
}
