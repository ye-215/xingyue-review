//! 编译后静态校验（XY-SPEC-005 §4.3）：正则/CSS/XPath/JSONPath 的复核与诊断聚合。

use super::ast::{CompiledRule, MainExpr, Pipeline, PlainExpr, SelectKind};
use crate::exec::css::normalize_css_attr;
use crate::exec::fastpath::validate_css;
use crate::exec::json;
use crate::exec::regex::{regex_error_code, CompiledRegex, RegexBudget};
use crate::exec::xpath;
use xy_reader_model::failure::{RuleDiagnostic, RuleSpan};

fn d(code: &str, msg: impl Into<String>, field: &str, rule: &str) -> RuleDiagnostic {
    RuleDiagnostic::error(code, msg, field, rule, RuleSpan::new(0, rule.len()))
}

pub fn validate_json(path: &str, field: &str, rule: &str) -> Result<(), Vec<RuleDiagnostic>> {
    match json::parse_path(path) {
        Ok(_) => Ok(()),
        Err(e) => Err(vec![d("jsonpath_invalid", e, field, rule)]),
    }
}

/// 对单条已编译规则做静态复核，返回全部诊断（正常应为空）。
pub fn validate_compiled(rule: &CompiledRule) -> Vec<RuleDiagnostic> {
    let mut out = Vec::new();
    validate_pipeline(&rule.pipeline, &rule.field, &rule.source, &mut out);
    out
}

fn validate_pipeline(p: &Pipeline, field: &str, src: &str, out: &mut Vec<RuleDiagnostic>) {
    validate_expr(&p.main, field, src, out);
}

fn validate_expr(expr: &MainExpr, field: &str, src: &str, out: &mut Vec<RuleDiagnostic>) {
    match expr {
        MainExpr::Empty
        | MainExpr::Get { .. }
        | MainExpr::InlineGet { .. }
        | MainExpr::Js { .. } => {}
        MainExpr::Alt(v) | MainExpr::Concat(v) | MainExpr::Interleave(v) => {
            for e in v {
                validate_expr(e, field, src, out);
            }
        }
        MainExpr::Plain(p) => {
            if let Err(e) = validate_plain(p) {
                out.push(d(&e.0, e.1, field, src));
            }
        }
        MainExpr::Template { parts, .. } => {
            for part in parts {
                if let super::ast::TemplatePart::RuleRef { plan, .. } = part {
                    validate_expr(plan, field, src, out);
                }
            }
        }
        MainExpr::JsWithTail { tail, .. } => validate_expr(tail, field, src, out),
        MainExpr::SelectorJs { selector, tail, .. } => {
            validate_expr(selector, field, src, out);
            if let Some(t) = tail {
                validate_expr(t, field, src, out);
            }
        }
    }
}

fn validate_plain(p: &PlainExpr) -> Result<(), (String, String)> {
    match p {
        PlainExpr::Dom { steps, .. } => {
            for s in steps {
                if let super::ast::DomStep::Select(sel) = s {
                    if let Err(e) = validate_css(&normalize_css_attr(&sel.expr)) {
                        return Err(("css_invalid".into(), e));
                    }
                    if let Some(m) = &sel.matches {
                        CompiledRegex::compile(m, &RegexBudget::default())
                            .map_err(|e| (regex_error_code(&e).to_string(), e))?;
                    }
                }
            }
            Ok(())
        }
        PlainExpr::XPath { expr } => xpath::parse(expr).map(|_| ()).map_err(|e| {
            let code = if e.starts_with("xpath_unsupported") {
                "xpath_unsupported"
            } else {
                "xpath_invalid"
            };
            (code.to_string(), e)
        }),
        PlainExpr::JsonPath { path, .. } => json::parse_path(path)
            .map(|_| ())
            .map_err(|e| ("jsonpath_invalid".to_string(), e)),
        PlainExpr::JsonTemplate { .. } | PlainExpr::RegexList { .. } => Ok(()),
    }
}

/// 选择器类型是否属于 XPath 子集（供统计/报告用）。
pub fn is_xpath_selector(kind: &SelectKind) -> bool {
    matches!(kind, SelectKind::XPathSubset)
}
