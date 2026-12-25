//! XY-IR 编译期边界：词法切分/诊断 Span/模板/`@get`/`@@`/`%%`/XPath/JSONPath/LRU/未知字段。

use serde_json::json;
use xy_reader_model::failure::{DiagnosticSeverity, RuleStage};
use xy_reader_rule::exec::template::ContentKind;
use xy_reader_rule::ir::ast::*;
use xy_reader_rule::ir::cache_key::{CacheKey, RuleCache, COMPILER_VERSION, IR_FORMAT_VERSION};
use xy_reader_rule::ir::compile::{compile_rule, compile_source};
use xy_reader_rule::ir::validate::validate_compiled;

fn pipeline(rule: &str) -> Pipeline {
    compile_rule(rule, "t").expect("compile ok").pipeline
}

#[test]
fn lexer_protects_js_tail_from_alt_and_replace() {
    let p = pipeline("class.li@js:result.replace('a', 'b') || result ##foo##bar");
    match p.main {
        MainExpr::SelectorJs { kind, script, .. } => {
            assert_eq!(kind, ScriptKind::TailAtJs);
            assert!(script.contains("|| result"));
        }
        other => panic!("expected SelectorJs, got {other:?}"),
    }
    assert_eq!(p.replacements.len(), 1);
    assert_eq!(p.replacements[0].pattern, "foo");
}

#[test]
fn pure_js_prefix_is_compiled_whole_before_alt() {
    let p = pipeline("@js:result.a || 'x'");
    match p.main {
        MainExpr::Js { kind, script, .. } => {
            assert_eq!(kind, ScriptKind::AtJs);
            assert_eq!(script, "result.a || 'x'");
        }
        other => panic!("expected Js, got {other:?}"),
    }
}

#[test]
fn alt_concat_and_double_percent() {
    let p = pipeline("class.a@text || class.b@text");
    assert!(matches!(p.main, MainExpr::Alt(ref v) if v.len() == 2));
    let p2 = pipeline("class.a@text %% class.b@text");
    assert!(matches!(p2.main, MainExpr::Interleave(ref v) if v.len() == 2));
    let p3 = pipeline("class.a@text && class.b@text");
    assert!(matches!(p3.main, MainExpr::Concat(ref v) if v.len() == 2));
    // 引号内的 || 不切
    let p4 = pipeline("a[title='x||y']@text");
    assert!(matches!(p4.main, MainExpr::Plain(PlainExpr::Dom { .. })));
}

#[test]
fn tags_template_at_and_get() {
    let p = pipeline("<js>result + 1</js>https://e.com/{{$.id}}");
    assert!(matches!(
        p.main,
        MainExpr::JsWithTail {
            kind: ScriptKind::TagJs,
            ..
        }
    ));
    let p = pipeline("tag.li<js>result.trim()</js>@text");
    assert!(matches!(
        p.main,
        MainExpr::SelectorJs {
            kind: ScriptKind::MiddleTagJs,
            tail: Some(_),
            ..
        }
    ));
    let p = pipeline("@@class.book@text");
    assert!(matches!(p.main, MainExpr::Plain(PlainExpr::Dom { .. })));
    assert_eq!(pipeline("@get:{cid}").main.main_as_get(), Some("cid"));
    assert!(matches!(
        pipeline("https://x/@get:{cid}/list").main,
        MainExpr::InlineGet { .. }
    ));
    let p = pipeline("class.li@text@put:{id:$.Id}");
    assert_eq!(p.puts.len(), 1);
    assert_eq!(p.puts[0].key, "id");
    assert_eq!(p.puts[0].value, "$.Id");
    let p = pipeline("{{$.a}}|{{@@class.b@text##x##y}}|{{\"lit\"}}|{{@js:result}}");
    match p.main {
        MainExpr::Template { parts, .. } => {
            assert_eq!(parts.len(), 7);
            assert!(matches!(parts[0], TemplatePart::JsonPath { .. }));
            assert!(matches!(
                parts[2],
                TemplatePart::RuleRef {
                    flag: TemplateFlag::DefaultRule,
                    ..
                }
            ));
            assert!(matches!(parts[4], TemplatePart::Literal(ref s) if s == "lit"));
        }
        other => panic!("expected Template, got {other:?}"),
    }
}

trait MainGet {
    fn main_as_get(&self) -> Option<&str>;
}
impl MainGet for MainExpr {
    fn main_as_get(&self) -> Option<&str> {
        if let MainExpr::Get { key } = self {
            Some(key)
        } else {
            None
        }
    }
}

#[test]
fn diagnostics_carry_field_span_and_codes() {
    let d = compile_rule("##(##x", "ruleSearch.name").unwrap_err();
    assert_eq!(d[0].code, "regex_invalid");
    assert_eq!(d[0].field, "ruleSearch.name");
    assert_eq!(d[0].severity, DiagnosticSeverity::Error);
    assert!(d[0].span.end >= d[0].span.start);
    let d = compile_rule("{{$.a", "f").unwrap_err();
    assert_eq!(d[0].code, "unclosed_template");
    let d = compile_rule("//div/following::a", "f").unwrap_err();
    assert_eq!(d[0].code, "xpath_unsupported");
    let d = compile_rule("//a|//b", "f").unwrap_err();
    assert_eq!(d[0].code, "xpath_unsupported");
    let d = compile_rule("//div[contains(text(),'x')]", "f").unwrap_err();
    assert_eq!(d[0].code, "xpath_unsupported");
    let d = compile_rule("//div[position()>2]", "f").unwrap_err();
    assert_eq!(d[0].code, "xpath_unsupported");
    let d = compile_rule("$.", "f").unwrap_err();
    assert_eq!(d[0].code, "jsonpath_invalid");
    let d = compile_rule("a[title='x", "f").unwrap_err();
    assert!(!d.is_empty());
}

#[test]
fn compile_valid_rules_pass_static_validation() {
    for r in [
        "class.book.0@tag.a@href",
        "//div[@class=\"intro\"]/text()",
        "//li/a/@href",
        "@xpath://dd[position()<4]/text()",
        "$.data.list[*].name",
        "@json:$.items[0].title",
        "tag.li:contains(连载)@text",
        "tag.li:matches(\\d+)章@text",
        "@css:.book > h3@text",
        "a,b",
    ] {
        let rule = compile_rule(r, "f").unwrap_or_else(|e| panic!("compile {r}: {e:?}"));
        let diags = validate_compiled(&rule);
        assert!(diags.is_empty(), "{r} validation: {diags:?}");
    }
}

#[test]
fn unknown_fields_do_not_error_and_bad_fields_are_collected() {
    let src = json!({
        "bookSourceName": "示例源",
        "bookSourceUrl": "https://e.com",
        "unknownTop": {"x": 1},
        "ruleSearch": {
            "bookList": "class.book",
            "name": "tag.h3@text",
            "unknownField": "whatever",
            "author": "{{$.author"
        },
        "ruleContent": {"content": "id.content@html"}
    });
    let key = CacheKey::current(&src.to_string());
    let cs = compile_source(&src, "示例源", "https://e.com", key);
    assert_eq!(cs.groups.len(), 2);
    assert_eq!(cs.diagnostics.len(), 1);
    assert_eq!(cs.diagnostics[0].field, "ruleSearch.author");
    let search = cs
        .groups
        .iter()
        .find(|g| g.stage == RuleStage::Search)
        .unwrap();
    assert!(search.fields.contains_key("bookList"));
    assert!(search.fields.contains_key("name"));
    assert!(!search.fields.contains_key("author"));
}

#[test]
fn rule_cache_lru_bound_and_source_recompile() {
    let cache = RuleCache::new(2, 1);
    let r1 = cache.compile_rule("class.a@text", "f1").unwrap();
    let r2 = cache.compile_rule("class.a@text", "f1").unwrap();
    assert!(std::sync::Arc::ptr_eq(&r1, &r2));
    assert_eq!(cache.stats().rule_hits, 1);
    let _ = cache.compile_rule("class.b@text", "f1").unwrap();
    let _ = cache.compile_rule("class.c@text", "f1").unwrap();
    assert_eq!(cache.stats().rule_entries, 2);
    // 失败的编译不进入缓存
    assert!(cache.compile_rule("##(##x", "f1").is_err());
    let _ = cache.compile_rule("class.a@text", "f1").unwrap();
    assert!(cache.stats().rule_misses >= 4);
    // 源缓存按内容哈希/版本键失效
    let src1 = json!({"ruleSearch": {"name": "tag.h3@text"}});
    let src2 = json!({"ruleSearch": {"name": "tag.h4@text"}});
    let s1 = cache.compile_source(&src1, "n", "https://e.com");
    let s1b = cache.compile_source(&src1, "n", "https://e.com");
    assert!(std::sync::Arc::ptr_eq(&s1, &s1b));
    assert_eq!(cache.stats().source_hits, 1);
    let s2 = cache.compile_source(&src2, "n", "https://e.com");
    assert_eq!(s2.key, CacheKey::current(&src2.to_string()));
    assert_ne!(s1.key, s2.key);
    assert_eq!(cache.stats().source_entries, 1);
    cache.invalidate_all();
    assert_eq!(cache.stats().rule_entries, 0);
    assert_eq!(cache.stats().source_entries, 0);
}

#[test]
fn cache_key_changes_with_versions_or_text() {
    let a = CacheKey::new(IR_FORMAT_VERSION, COMPILER_VERSION, "x");
    let b = CacheKey::new(IR_FORMAT_VERSION + 1, COMPILER_VERSION, "x");
    let c = CacheKey::new(IR_FORMAT_VERSION, COMPILER_VERSION + 1, "x");
    assert_ne!(a, b);
    assert_ne!(a, c);
    let cache_v2 = RuleCache::new_with_versions(2, COMPILER_VERSION, 4, 4);
    let k = cache_v2.current_key("x");
    assert_eq!(k.ir_format_version, 2);
    assert_ne!(k, a);
}

#[test]
fn json_and_template_debug_smoke() {
    // ContentKind 仅用于确认公开导出路径可用
    assert_eq!(ContentKind::Json, ContentKind::Json);
}

#[test]
fn template_flags_and_url_context() {
    let p = pipeline("{{@@class.x@text}}|{{@json:$.id}}|{{//div/a}}|{{@js:page}}");
    match p.main {
        MainExpr::Template { parts, .. } => {
            let flags: Vec<TemplateFlag> = parts
                .iter()
                .filter_map(|p| match p {
                    TemplatePart::RuleRef { flag, .. } => Some(*flag),
                    _ => None,
                })
                .collect();
            assert_eq!(
                flags,
                vec![
                    TemplateFlag::DefaultRule,
                    TemplateFlag::ExplicitRule,
                    TemplateFlag::ExplicitRule
                ]
            );
        }
        other => panic!("expected template, got {other:?}"),
    }
    assert!(compile_rule("https://e.com/list?page=<,{{page}}>", "searchUrl").is_ok());
    for bad in [
        "https://e.com/{{@@class.x@text}}",
        "https://e.com/{{$.id}}",
        "https://e.com/{{@css:.a@text}}",
        "https://e.com/{{//div}}",
    ] {
        assert_eq!(
            compile_rule(bad, "searchUrl").unwrap_err()[0].code,
            "template_context_js_only",
            "{bad}"
        );
    }
    let d = compile_rule("https://e.com/s,{ \"webView\": true }", "searchUrl").unwrap_err();
    assert_eq!(d[0].code, "unsupported_url_option");
    let d = compile_rule("https://e.com/s,{bad}", "searchUrl").unwrap_err();
    assert_eq!(d[0].code, "url_options_invalid");
    let (_, opts) =
        xy_reader_rule::exec::template::parse_url_options(
            "https://e.com/s,{ \"retry\": 2, \"proxy\": \"http://p\", \"type\": \"GET\", \"charset\": \"gbk\" }",
        )
        .unwrap();
    let o = opts.unwrap();
    assert_eq!(o.retry, Some(json!(2)));
    assert_eq!(o.proxy.as_deref(), Some("http://p"));
    assert_eq!(o.req_type.as_deref(), Some("GET"));
    assert_eq!(o.charset.as_deref(), Some("gbk"));
}

#[test]
fn static_context_validation_codes() {
    assert_eq!(
        compile_rule("class.a@text || //div", "f").unwrap_err()[0].code,
        "connector_mixed_rule"
    );
    assert_eq!(
        compile_rule("class.a@text && a@js:result", "f").unwrap_err()[0].code,
        "connector_disallows_js_regex"
    );
    assert_eq!(
        compile_rule(":a+ || class.a", "f").unwrap_err()[0].code,
        "connector_disallows_js_regex"
    );
    assert_eq!(
        compile_rule("class.a@text %% $.id", "f").unwrap_err()[0].code,
        "connector_mixed_rule"
    );
    assert_eq!(
        compile_rule("@js:result.trim()+\"@get:{k}\"", "f").unwrap_err()[0].code,
        "js_directive_unsupported"
    );
    assert_eq!(
        compile_rule("class.a@put:{k:\"@js:result\"}@text", "f").unwrap_err()[0].code,
        "put_js_unsupported"
    );
    assert!(compile_rule("intro@put:{Intro:$.Intro}@js:result.trim()", "f").is_ok());
}

#[test]
fn source_url_options_and_unsupported_fields_diagnostics() {
    let src = json!({
        "bookSourceName": "示例源",
        "bookSourceUrl": "https://e.com",
        "searchUrl": "https://e.com/s?k={{key}},{\"charset\":\"gbk\",\"retry\":1}",
        "themeAware": true,
        "ruleBookInfo": {"name": "tag.h1@text", "canReName": "@js:result"},
        "ruleContent": {"content": "id.content@html", "webJs": "window.x"}
    });
    let key = CacheKey::current(&src.to_string());
    let cs = compile_source(&src, "示例源", "https://e.com", key);
    assert!(cs.urls.contains_key("searchUrl"));
    assert_eq!(cs.url_options["searchUrl"].charset.as_deref(), Some("gbk"));
    assert_eq!(cs.url_options["searchUrl"].retry, Some(json!(1)));
    let unsupported: Vec<_> = cs
        .diagnostics
        .iter()
        .filter(|d| d.code == "unsupported_field")
        .collect();
    assert_eq!(unsupported.len(), 3);
    assert!(unsupported
        .iter()
        .all(|d| d.severity == DiagnosticSeverity::Warning));
    let detail = cs
        .groups
        .iter()
        .find(|g| g.stage == RuleStage::Detail)
        .unwrap();
    assert!(detail.fields.contains_key("name"));
    assert!(!detail.fields.contains_key("canReName"));
    let content = cs
        .groups
        .iter()
        .find(|g| g.stage == RuleStage::Content)
        .unwrap();
    assert!(content.fields.contains_key("content"));
    assert!(!content.fields.contains_key("webJs"));
}

#[test]
fn regex_feature_table_and_unsupported_codes() {
    for pat in ["a++", "a*+", r"\Qa.b\E", "(?>a)", r"a\G", "[a&&b]"] {
        let rule = format!("class.x@text##{pat}##x");
        let d = compile_rule(&rule, "t").unwrap_err();
        assert_eq!(d[0].code, "regex_unsupported", "{pat}");
    }
    for pat in ["(?i)abc", r"\p{L}+", r"(a)\1", "(?=a)b", "(?<=a)b"] {
        let rule = format!("class.x@text##{pat}##x");
        assert!(compile_rule(&rule, "t").is_ok(), "{pat}");
    }
}
