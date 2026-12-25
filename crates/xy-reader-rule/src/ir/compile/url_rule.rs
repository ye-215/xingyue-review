//! 搜索/发现 URL 字段编译（XY-SPEC-005 v0.2 校订 1 §3.2）：
//! - `{{...}}` 在 URL 字段只按 JS 表达式求值（`template_context_js_only`）；
//! - `<,{{page}}>` 分页简写：`<,`/`>` 为不可输出分隔符，内部按 URL 模板递归编译；
//! - `,{...}` URL options 严格解析，`retry/proxy/type` 映射保留到 E4；
//! - `webView:true` 在 1.0 不生效，给 `unsupported_url_option` 显式诊断。

use std::sync::Arc;

use super::*;
use crate::exec::regex::regex_error_code;
use crate::exec::template::parse_url_options;

pub(super) fn is_url_field(field: &str) -> bool {
    matches!(field, "searchUrl" | "exploreUrl")
        || field.ends_with(".searchUrl")
        || field.ends_with(".exploreUrl")
}

pub(super) fn compile_url_field(
    rule: &str,
    field: &str,
) -> Result<CompiledRule, Vec<RuleDiagnostic>> {
    let mut diags = Vec::new();
    let (full_base, opts) = match parse_url_options(rule) {
        Ok(v) => v,
        Err(e) => {
            return Err(vec![diag(
                "url_options_invalid",
                e,
                field,
                rule,
                0,
                rule.len(),
            )])
        }
    };
    if let Some(o) = &opts {
        if o.web_view {
            diags.push(diag(
                "unsupported_url_option",
                "webView:true is not supported in 1.0 and has no effect",
                field,
                rule,
                0,
                rule.len(),
            ));
        }
    }
    let (base, raw_repls) = match super::super::split::split_replacements(&full_base) {
        Ok(v) => v,
        Err(e) => return Err(vec![lex_diag(e, field, rule)]),
    };
    let budget = RegexBudget::default();
    let mut replacements = Vec::new();
    for (pattern, replacement, offset) in raw_repls {
        if pattern.is_empty() {
            continue;
        }
        match CompiledRegex::compile(&pattern, &budget) {
            Ok(re) => replacements.push(ReplaceOp {
                pattern,
                replacement,
                regex: Arc::new(re),
            }),
            Err(e) => diags.push(diag(
                regex_error_code(&e),
                e,
                field,
                rule,
                offset,
                (offset + pattern.len()).min(rule.len()),
            )),
        }
    }
    let base = base.trim();
    let main = if base.contains("{{") || base.contains("{$") {
        if base.contains("{$") {
            diags.push(diag(
                "template_context_js_only",
                "searchUrl/exploreUrl templates only evaluate JS expressions",
                field,
                rule,
                0,
                rule.len(),
            ));
            MainExpr::Empty
        } else {
            match super::super::template_compile::compile_template_in(
                base,
                field,
                rule,
                super::super::template_compile::TemplateContext::Url,
            ) {
                Ok(parts) => MainExpr::Template {
                    parts,
                    json_context: false,
                },
                Err(mut e) => {
                    diags.append(&mut e);
                    MainExpr::Empty
                }
            }
        }
    } else if base.contains("@get:{") {
        MainExpr::InlineGet {
            raw: base.to_string(),
        }
    } else {
        MainExpr::Template {
            parts: vec![TemplatePart::Literal(base.to_string())],
            json_context: false,
        }
    };
    if !diags.is_empty() {
        return Err(diags);
    }
    Ok(CompiledRule {
        field: field.to_string(),
        source: rule.to_string(),
        pipeline: Pipeline {
            main,
            replacements,
            puts: vec![],
        },
    })
}
