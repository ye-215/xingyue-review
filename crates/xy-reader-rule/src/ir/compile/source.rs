//! 整源规则字段编译（XY-SPEC-005 v0.2 校订 1 §3.2）：坏字段/不支持字段进入诊断、
//! 不阻塞整源；URL 字段单独编译并保存 options（供 E4 请求层消费）。

use super::*;
use crate::exec::template::parse_url_options;

const URL_FIELDS: &[&str] = &["searchUrl", "exploreUrl"];
const UNSUPPORTED_SOURCE_FIELDS: &[&str] = &[
    "themeAware",
    "bookInfoInit",
    "relatedBooks",
    "homepageModules",
];

fn unsupported_rule_field(section: &str, key: &str) -> bool {
    matches!(
        (section, key),
        ("ruleBookInfo", "canReName") | ("ruleContent", "sourceRegex")
    )
}

fn warning(code: &str, msg: impl Into<String>, field: &str, rule: &str) -> RuleDiagnostic {
    RuleDiagnostic::warning(code, msg, field, rule, RuleSpan::new(0, rule.len()))
}

fn non_empty(v: Option<&Value>) -> Option<String> {
    let v = v?;
    match v {
        Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
        Value::Bool(true) => Some("true".to_string()),
        Value::Array(a) if !a.is_empty() => Some(v.to_string()),
        Value::Object(m) if !m.is_empty() => Some(v.to_string()),
        _ => None,
    }
}

fn stage_fields(stage: RuleStage) -> (&'static str, &'static [&'static str]) {
    match stage {
        RuleStage::Search => (
            "ruleSearch",
            &[
                "bookList",
                "name",
                "author",
                "kind",
                "lastChapter",
                "intro",
                "coverUrl",
                "wordCount",
                "bookUrl",
                "checkKeyWord",
            ],
        ),
        RuleStage::Explore => (
            "ruleExplore",
            &[
                "bookList",
                "name",
                "author",
                "kind",
                "lastChapter",
                "intro",
                "coverUrl",
                "wordCount",
                "bookUrl",
            ],
        ),
        RuleStage::Detail => (
            "ruleBookInfo",
            &[
                "init",
                "name",
                "author",
                "kind",
                "lastChapter",
                "intro",
                "coverUrl",
                "tocUrl",
                "wordCount",
                "canReName",
            ],
        ),
        RuleStage::Toc => (
            "ruleToc",
            &[
                "tocUrl",
                "chapterList",
                "chapterName",
                "chapterUrl",
                "isVolume",
                "isVip",
                "isPay",
                "updateTime",
                "nextTocUrl",
            ],
        ),
        RuleStage::Content => (
            "ruleContent",
            &[
                "content",
                "title",
                "nextContentUrl",
                "webJs",
                "sourceRegex",
                "imageStyle",
                "payAction",
            ],
        ),
    }
}

/// 编组编译书源规则字段：坏字段不阻塞整源（进入 `diagnostics`，不进入 fields/groups）。
pub fn compile_source(
    source: &Value,
    name: &str,
    url: &str,
    key: crate::ir::cache_key::CacheKey,
) -> CompiledSource {
    let mut groups = Vec::new();
    let mut diagnostics = Vec::new();
    let mut urls = BTreeMap::new();
    let mut url_options = BTreeMap::new();
    for field in UNSUPPORTED_SOURCE_FIELDS {
        if let Some(raw) = non_empty(source.get(*field)) {
            diagnostics.push(warning(
                "unsupported_field",
                format!("field {field} is not supported in 1.0"),
                field,
                &raw,
            ));
        }
    }
    for uf in URL_FIELDS {
        let Some(rule) = source.get(*uf).and_then(|v| v.as_str()) else {
            continue;
        };
        if rule.trim().is_empty() {
            continue;
        }
        if let Ok((_, Some(opts))) = parse_url_options(rule) {
            url_options.insert((*uf).to_string(), opts);
        }
        match compile_rule(rule, uf) {
            Ok(compiled) => {
                urls.insert((*uf).to_string(), compiled);
            }
            Err(mut ds) => diagnostics.append(&mut ds),
        }
    }
    for stage in [
        RuleStage::Search,
        RuleStage::Explore,
        RuleStage::Detail,
        RuleStage::Toc,
        RuleStage::Content,
    ] {
        let (sec, keys) = stage_fields(stage);
        let Some(obj) = source.get(sec).and_then(|v| v.as_object()) else {
            continue;
        };
        let mut fields = BTreeMap::new();
        for key in keys {
            if URL_ONLY_FIELDS.contains(key) {
                continue;
            }
            let Some(rule) = obj.get(*key).and_then(|v| v.as_str()) else {
                continue;
            };
            if rule.trim().is_empty() {
                continue;
            }
            let field_name = format!("{sec}.{key}");
            if unsupported_rule_field(sec, key) {
                diagnostics.push(warning(
                    "unsupported_field",
                    format!("field {field_name} is not supported in 1.0"),
                    &field_name,
                    rule,
                ));
                continue;
            }
            // `ruleContent.webJs` 是页面内脚本原文（非规则 DSL），由真实页面上下文执行（XY-ADR-0021）；
            // 不经规则 JS 静态校验（页面脚本可用浏览器 API/语法，误报会阻断整源），仅保存原文。
            if sec == "ruleContent" && *key == "webJs" {
                fields.insert(
                    (*key).to_string(),
                    CompiledRule {
                        field: field_name.clone(),
                        source: rule.to_string(),
                        pipeline: Pipeline {
                            main: MainExpr::Js {
                                kind: ScriptKind::AtJs,
                                script: rule.to_string(),
                                template: false,
                            },
                            ..Pipeline::default()
                        },
                        value_mode: value_mode_for_field(&field_name),
                    },
                );
                continue;
            }
            match compile_rule(rule, &field_name) {
                Ok(compiled) => {
                    fields.insert((*key).to_string(), compiled);
                }
                Err(mut diags) => diagnostics.append(&mut diags),
            }
        }
        if !fields.is_empty() {
            groups.push(GroupPlan { stage, fields });
        }
    }
    CompiledSource {
        name: name.to_string(),
        url: url.to_string(),
        key,
        groups,
        urls,
        url_options,
        diagnostics,
    }
}
