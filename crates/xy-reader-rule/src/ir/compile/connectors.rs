//! 连接符静态校验（XY-SPEC-005 v0.2 校订 1 §3.2/§4）：`||`/`&&`/`%%`
//! 只能连接同种规则，且不能连接 JS 与正则；违规在编译期给出稳定诊断码。

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExprFamily {
    Empty,
    Dom,
    XPath,
    Json,
    Template,
    Var,
}

pub(crate) enum ConnectorError {
    JsOrRegex {
        kind: &'static str,
        branch: &'static str,
    },
    Mixed {
        kind: &'static str,
    },
}

impl ConnectorError {
    pub(crate) fn code(&self) -> &'static str {
        match self {
            ConnectorError::JsOrRegex { .. } => "connector_disallows_js_regex",
            ConnectorError::Mixed { .. } => "connector_mixed_rule",
        }
    }
    pub(crate) fn message(&self) -> String {
        match self {
            ConnectorError::JsOrRegex { kind, branch } => {
                format!("connector {kind} cannot join JS/regex rule ({branch})")
            }
            ConnectorError::Mixed { kind } => {
                format!("connector {kind} requires branches of the same rule family")
            }
        }
    }
}

fn branch_family(expr: &MainExpr) -> Result<ExprFamily, ConnectorError> {
    match expr {
        MainExpr::Empty => Ok(ExprFamily::Empty),
        MainExpr::Js { .. } | MainExpr::JsWithTail { .. } | MainExpr::SelectorJs { .. } => {
            Err(ConnectorError::JsOrRegex {
                kind: "connector",
                branch: "js",
            })
        }
        MainExpr::Plain(PlainExpr::RegexList { .. }) => Err(ConnectorError::JsOrRegex {
            kind: "connector",
            branch: "regex",
        }),
        MainExpr::Plain(PlainExpr::XPath { .. }) => Ok(ExprFamily::XPath),
        MainExpr::Plain(PlainExpr::JsonPath { .. } | PlainExpr::JsonTemplate { .. }) => {
            Ok(ExprFamily::Json)
        }
        MainExpr::Plain(PlainExpr::Dom { .. }) => Ok(ExprFamily::Dom),
        MainExpr::Template { .. } => Ok(ExprFamily::Template),
        MainExpr::Get { .. } | MainExpr::InlineGet { .. } => Ok(ExprFamily::Var),
        MainExpr::Alt(v) | MainExpr::Concat(v) | MainExpr::Interleave(v) => {
            let fam = connector_family(v, "nested")?;
            Ok(fam)
        }
    }
}

pub(crate) fn connector_family(
    branches: &[MainExpr],
    kind: &'static str,
) -> Result<ExprFamily, ConnectorError> {
    let mut fam: Option<ExprFamily> = None;
    for b in branches {
        let f = branch_family(b).map_err(|e| match e {
            ConnectorError::JsOrRegex { branch, .. } => ConnectorError::JsOrRegex { kind, branch },
            other => other,
        })?;
        if f == ExprFamily::Empty {
            continue;
        }
        match fam {
            None => fam = Some(f),
            Some(prev) if prev == f => {}
            Some(_) => return Err(ConnectorError::Mixed { kind }),
        }
    }
    Ok(fam.unwrap_or(ExprFamily::Empty))
}

pub(crate) fn check_connector(
    branches: &[MainExpr],
    kind: &'static str,
    field: &str,
    whole: &str,
) -> Result<(), Vec<RuleDiagnostic>> {
    match connector_family(branches, kind) {
        Ok(_) => Ok(()),
        Err(e) => Err(vec![diag(
            e.code(),
            e.message(),
            field,
            whole,
            0,
            whole.len(),
        )]),
    }
}

pub(crate) fn validate_js_directives(
    base: &str,
    main: &MainExpr,
    field: &str,
    whole: &str,
) -> Option<RuleDiagnostic> {
    let has_js = main.has_js()
        || base.contains("@js:")
        || base.contains("<js>")
        || base.trim_start().starts_with("js:");
    if !has_js {
        return None;
    }
    if base.contains("@put:{") || base.contains("@get:{") {
        return Some(diag(
            "js_directive_unsupported",
            "@put/@get only apply to non-JS rules; use java.put/java.get inside JS",
            field,
            whole,
            0,
            whole.len(),
        ));
    }
    None
}

pub(crate) fn validate_puts(puts: &[PutOp], field: &str, whole: &str) -> Vec<RuleDiagnostic> {
    let mut out = Vec::new();
    for p in puts {
        let v = p.value.trim_start();
        if v.starts_with("@js:") || v.starts_with("js:") || v.contains("<js>") {
            out.push(diag(
                "put_js_unsupported",
                "@put value must be a non-JS rule",
                field,
                whole,
                0,
                whole.len(),
            ));
        }
    }
    out
}
