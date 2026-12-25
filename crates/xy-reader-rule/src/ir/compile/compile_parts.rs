//! 编译辅助：XPath 校验、DOM 步编译与整源字段编译。

use super::*;

pub(super) fn compile_xpath(
    expr: &str,
    field: &str,
    whole: &str,
) -> Result<MainExpr, Vec<RuleDiagnostic>> {
    match xpath::parse(expr) {
        Ok(_) => Ok(MainExpr::Plain(PlainExpr::XPath {
            expr: expr.to_string(),
        })),
        Err(msg) => {
            let code = if msg.starts_with("xpath_unsupported") {
                "xpath_unsupported"
            } else {
                "xpath_invalid"
            };
            Err(vec![diag(code, msg, field, whole, 0, whole.len())])
        }
    }
}

pub(super) fn compile_dom_steps(
    rule: &str,
    field: &str,
    whole: &str,
) -> Result<Vec<DomStep>, Vec<RuleDiagnostic>> {
    let tokens = split_dom_tokens(rule);
    if tokens.is_empty() {
        return Err(vec![diag(
            "empty_rule",
            "空 DOM 规则",
            field,
            whole,
            0,
            whole.len(),
        )]);
    }
    if tokens.len() == 1 && is_prop(&tokens[0]) {
        return Ok(vec![DomStep::Prop(tokens[0].to_lowercase())]);
    }
    if tokens.len() == 1 {
        if let Ok(n) = tokens[0].parse::<i64>() {
            return Ok(vec![DomStep::Select(Selector {
                kind: SelectKind::Css,
                expr: "body > *".to_string(),
                contains: None,
                matches: None,
                index: Some(IndexSpec::Single(n)),
                attr: None,
            })]);
        }
    }
    let mut steps = Vec::new();
    for (i, tok) in tokens.iter().enumerate() {
        if i > 0 && is_prop(tok) {
            steps.push(DomStep::Prop(tok.to_lowercase()));
            continue;
        }
        let (head, index) = parse_index_suffix(tok);
        let (h1, matches) = extract_matches_pseudo(&head);
        let (h2, contains) = extract_contains_pseudo(&h1);
        let (css, prefix_contains) = css_of(&h2);
        let contains = prefix_contains.or(contains);
        if let Err(e) = validate_css(&css) {
            return Err(vec![diag("css_invalid", e, field, whole, 0, whole.len())]);
        }
        if let Some(rx) = &matches {
            if let Err(e) = CompiledRegex::compile(rx, &RegexBudget::default()) {
                return Err(vec![diag(
                    crate::exec::regex::regex_error_code(&e),
                    e,
                    field,
                    whole,
                    0,
                    whole.len(),
                )]);
            }
        }
        let kind = if contains.is_some() || matches.is_some() {
            SelectKind::CssWithContains
        } else {
            SelectKind::Css
        };
        steps.push(DomStep::Select(Selector {
            kind,
            expr: css,
            contains,
            matches,
            index,
            attr: None,
        }));
    }
    Ok(steps)
}

pub(super) fn compile_plain(
    t: &str,
    field: &str,
    whole: &str,
) -> Result<MainExpr, Vec<RuleDiagnostic>> {
    if t.starts_with(':') && !t.starts_with("://") {
        let pattern = t[1..].to_string();
        match CompiledRegex::compile(&pattern, &RegexBudget::default()) {
            Ok(_) => return Ok(MainExpr::Plain(PlainExpr::RegexList { pattern })),
            Err(e) => {
                return Err(vec![diag(
                    crate::exec::regex::regex_error_code(&e),
                    e,
                    field,
                    whole,
                    0,
                    whole.len(),
                )])
            }
        }
    }
    if let Some(rest) = t.strip_prefix("@json:") {
        let rest = rest.trim();
        if let Some(path) = rest.strip_prefix('$') {
            let _ = path;
            validate::validate_json(rest, field, whole)?;
            return Ok(MainExpr::Plain(PlainExpr::JsonPath {
                path: rest.to_string(),
                join_all: false,
                first_only: true,
                at_json: true,
            }));
        }
        let parts = compile_template(rest, field, whole)?;
        return Ok(MainExpr::Template {
            parts,
            json_context: true,
        });
    }
    if t.starts_with('$') {
        validate::validate_json(t, field, whole)?;
        return Ok(MainExpr::Plain(PlainExpr::JsonPath {
            path: t.to_string(),
            join_all: true,
            first_only: false,
            at_json: false,
        }));
    }
    if let Some(rest) = t.strip_prefix("@xpath:") {
        return compile_xpath(rest.trim(), field, whole);
    }
    if t.starts_with("//") {
        return compile_xpath(t, field, whole);
    }
    let css_rule = t.strip_prefix("@css:").unwrap_or(t).trim();
    if css_rule.is_empty() {
        return Err(vec![diag(
            "empty_rule",
            "空规则",
            field,
            whole,
            0,
            whole.len(),
        )]);
    }
    // 裸路径（JSON 常用 name / data.chapterInfo.content）：kind=Json 时走 JSONPath
    let dotted = css_rule
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
        && !css_rule.is_empty()
        && !css_rule.starts_with('-')
        && !css_rule.contains('.');
    let _ = dotted;
    let steps = compile_dom_steps(css_rule, field, whole)?;
    Ok(MainExpr::Plain(PlainExpr::Dom {
        raw: t.to_string(),
        steps,
    }))
}
