//! JS 端口边界：纯 JS 前缀、`<js>` 中段/尾段、模板 JS 表达式、列表 JS、降级与无端口报错。

use std::sync::Arc;

use serde_json::{json, Value};
use xy_reader_model::failure::{RuleError, RuleErrorCause, RuleStage};
use xy_reader_model::ports::{BoxFuture, JsEvalRequest, JsEvalResponse, JsEvaluator};
use xy_reader_rule::exec::step::{ContentKind, Item, RuleContext, RuleExecutor};
use xy_reader_rule::ir::compile::compile_rule;

struct MockJs;

impl JsEvaluator for MockJs {
    fn eval<'a>(&'a self, req: JsEvalRequest) -> BoxFuture<'a, Result<JsEvalResponse, RuleError>> {
        Box::pin(async move {
            let script = req.script.clone();
            let b = req.bindings.clone();
            let stage = req.stage;
            let field = req.field.clone();
            let err = |msg: &str, stage: RuleStage, field: String| {
                RuleError::new(
                    stage,
                    field,
                    script.clone(),
                    RuleErrorCause::Script,
                    msg,
                    "snippet",
                )
            };
            match script.as_str() {
                "plus_one" => {
                    let n = b["result"]
                        .as_str()
                        .and_then(|s| s.parse::<i64>().ok())
                        .or_else(|| b["result"].as_i64())
                        .unwrap_or(0);
                    Ok(JsEvalResponse {
                        value: json!(n + 1),
                        logs: vec![],
                    })
                }
                "echo" | "result" => Ok(JsEvalResponse {
                    value: b["result"].clone(),
                    logs: vec![],
                }),
                "page" => Ok(JsEvalResponse {
                    value: b["page"].clone(),
                    logs: vec![],
                }),
                "key" | "searchKey" => Ok(JsEvalResponse {
                    value: b
                        .get("key")
                        .or_else(|| b.get("search_key"))
                        .cloned()
                        .unwrap_or(Value::Null),
                    logs: vec![],
                }),
                // 模拟墨坛文学 `@js:` 搜索地址：返回的 URL 仍带 {{key}} 占位符，需执行器做 URL 收尾。
                "url_with_key" => Ok(JsEvalResponse {
                    value: json!("https://e.com/s?q={{key}}&p=2"),
                    logs: vec![],
                }),
                "-page" => Ok(JsEvalResponse {
                    value: json!(-b["page"].as_i64().unwrap_or(0)),
                    logs: vec![],
                }),
                "(page-1)*25" => Ok(JsEvalResponse {
                    value: json!((b["page"].as_i64().unwrap_or(1) - 1) * 25),
                    logs: vec![],
                }),
                "return_tpl" => Ok(JsEvalResponse {
                    value: json!("{{@@tag.a@text}}"),
                    logs: vec![],
                }),
                "list" => Ok(JsEvalResponse {
                    value: json!([{"name": "A", "id": 1}, {"name": "B", "id": 2}]),
                    logs: vec![],
                }),
                "strlist" => Ok(JsEvalResponse {
                    value: json!("[\"x\",\"y\"]"),
                    logs: vec![],
                }),
                "bindings" => Ok(JsEvalResponse {
                    value: json!(format!(
                        "{}|{}|{}|{}",
                        b["stage"].as_str().unwrap_or(""),
                        b["variables"]["v"].as_str().unwrap_or(""),
                        b["search_key"].as_str().unwrap_or(""),
                        b["field"].as_str().unwrap_or("")
                    )),
                    logs: vec![],
                }),
                "boom" => Err(err("boom", stage, field)),
                s if s.contains("boom") => Err(err(
                    "js_exception: SyntaxError: Unexpected token",
                    stage,
                    field,
                )),
                _ => Ok(JsEvalResponse {
                    value: json!("JS_OK"),
                    logs: vec![],
                }),
            }
        })
    }
}

fn ex_with_js() -> RuleExecutor {
    let mut ctx = RuleContext::new(RuleStage::Search, "f").with_js(Arc::new(MockJs));
    ctx.vars.insert("v".into(), "V".into());
    ctx.search_key = "K".into();
    RuleExecutor::new(ctx)
}

fn eval_js(rule: &str, content: &str, kind: ContentKind) -> Result<String, RuleError> {
    let r = compile_rule(rule, "f").unwrap();
    ex_with_js().eval_string(&r, content, kind)
}

#[test]
fn pure_js_prefix_with_html_and_json() {
    assert_eq!(
        eval_js("@js:plus_one", "41", ContentKind::Html).unwrap(),
        "42"
    );
    assert_eq!(
        eval_js("js:plus_one", "41", ContentKind::Html).unwrap(),
        "42"
    );
    assert_eq!(
        eval_js("<js>plus_one</js>", "41", ContentKind::Html).unwrap(),
        "42"
    );
    assert_eq!(
        eval_js("{{result}}", "abc", ContentKind::Html).unwrap(),
        "abc"
    );
}

#[test]
fn js_split_browser_keeps_tail_and_replace() {
    // `@js:` 后的 `||` 与 `##` 不应被外层切分：脚本为 echo（无匹配），替换 A→B 在 JS 输出后生效
    let r = compile_rule("class.book@tag.a@js:echo ##A##B", "f").unwrap();
    let out = ex_with_js()
        .eval_string(&r, "<div class=\"book\"><a>A</a></div>", ContentKind::Html)
        .unwrap();
    assert_eq!(out, "B");
}

#[test]
fn js_output_template_uses_original_content() {
    let html = r#"<div><a>标题正文</a></div>"#;
    assert_eq!(
        eval_js("@js:return_tpl", html, ContentKind::Html).unwrap(),
        "标题正文"
    );
}

#[test]
fn js_middle_and_tail_selectors() {
    let html = r#"<div class="book"><a href="/b">A</a></div>"#;
    assert_eq!(
        eval_js("class.book@tag.a@js:echo", html, ContentKind::Html).unwrap(),
        "A"
    );
    assert_eq!(
        eval_js("class.book@tag.a<js>echo</js>", html, ContentKind::Html).unwrap(),
        "A"
    );
    // `<js>` 前缀 + tail：JS 输出作为新内容继续按规则求值
    let html2 = "<p>hi</p>";
    assert_eq!(
        eval_js("<js>echo</js>tag.p@text", html2, ContentKind::Html).unwrap(),
        "hi"
    );
}

#[test]
fn js_bindings_include_stage_vars_search_key_field() {
    let out = eval_js("@js:bindings", "x", ContentKind::Html).unwrap();
    assert_eq!(out, "search|V|K|f");
}

#[test]
fn js_list_nesting_and_stringify() {
    let r = compile_rule("@js:strlist", "bookList").unwrap();
    let mut e = ex_with_js();
    let items = e.eval_list(&r, "<p>x</p>", ContentKind::Html).unwrap();
    assert_eq!(items.len(), 2);
    assert!(matches!(&items[0], Item::Json(Value::String(s)) if s == "x"));
    let r2 = compile_rule("class.item@js:echo", "bookList").unwrap();
    let items2 = e
        .eval_list(&r2, "<ul><li class=\"item\"><a href=\"/1\">One</a></li><li class=\"item\"><a href=\"/2\">Two</a></li></ul>", ContentKind::Html)
        .unwrap();
    assert_eq!(items2.len(), 2);
    assert!(matches!(&items2[0], Item::Json(Value::String(h)) if h.contains("/1")));
    let r3 = compile_rule("@js:list", "bookList").unwrap();
    let items3 = e.eval_list(&r3, "<p>x</p>", ContentKind::Html).unwrap();
    assert_eq!(items3.len(), 2);
    let field_rule = compile_rule("$.name", "name").unwrap();
    assert_eq!(e.eval_field(&field_rule, &items3[1]).unwrap(), "B");
}

#[test]
fn js_degradable_only_for_input_parse_errors() {
    // 空响应 + JSON 解析类异常 → 降级为空串
    assert_eq!(eval_js("@js:boom_json", "", ContentKind::Html).unwrap(), "");
    // 非 JSON 输入 + 显式 JSON.parse → 降级
    assert_eq!(
        eval_js("@js:JSON.parse(boom_json)", "plain text", ContentKind::Html).unwrap(),
        ""
    );
    // 输入是合法 JSON 对象 → 不降级
    let err = eval_js("@js:JSON.parse(boom_json)", "{\"a\":1}", ContentKind::Html).unwrap_err();
    assert_eq!(err.cause, RuleErrorCause::Script);
    // 普通脚本异常不降级
    let err = eval_js("@js:boom", "", ContentKind::Html).unwrap_err();
    assert_eq!(err.cause, RuleErrorCause::Script);
    assert!(err.message.contains("boom"));
}

#[test]
fn js_missing_port_is_structured_error_and_template_swallows() {
    let r = compile_rule("@js:anything", "f").unwrap();
    let mut e = RuleExecutor::new(RuleContext::new(RuleStage::Toc, "f"));
    let err = e.eval_string(&r, "x", ContentKind::Html).unwrap_err();
    assert_eq!(err.cause, RuleErrorCause::JsUnavailable);
    assert!(err.message.contains("JsEvaluator"));
    // 模板 JS 表达式失败时与旧引擎一致：记 missing 并返回空串
    let tpl = compile_rule("pre-{{result}}-post", "f").unwrap();
    let out = e.eval_string(&tpl, "abc", ContentKind::Html).unwrap();
    assert_eq!(out, "pre--post");
}

#[test]
fn url_template_page_shorthand_renders_without_delimiters_and_supports_options() {
    let make = |page: u32, field: &str| {
        let mut ctx = RuleContext::new(RuleStage::Search, field).with_js(Arc::new(MockJs));
        ctx.page = page;
        RuleExecutor::new(ctx)
    };
    let rule = compile_rule(
        "https://e.com/list?page=<,{{page}}>&off=<,-{{page}}>&size=<,{{(page-1)*25}}>",
        "searchUrl",
    )
    .unwrap();
    let out = make(2, "searchUrl")
        .eval_string(&rule, "", ContentKind::Html)
        .unwrap();
    assert_eq!(out, "https://e.com/list?page=2&off=-2&size=25");
    assert!(!out.contains("<,"), "out={out}");
    assert!(!out.contains('>'), "out={out}");

    // URL options 与分页简写共存：options 被剥离，`<,...>` 仍按模板渲染。
    let with_opts = compile_rule(
        "https://e.com/list?page=<,{{page}}>,{\"charset\":\"gbk\"}",
        "searchUrl",
    )
    .unwrap();
    let out = make(3, "searchUrl")
        .eval_string(&with_opts, "", ContentKind::Html)
        .unwrap();
    assert_eq!(out, "https://e.com/list?page=3");
}

#[test]
fn url_template_unclosed_page_shorthand_is_compile_diagnostic() {
    let diags = compile_rule("https://e.com/list?page=<,{{page}}", "searchUrl")
        .expect_err("missing '>' must be rejected");
    assert!(
        diags.iter().any(|d| d.code == "unclosed_template"),
        "diags={diags:?}"
    );
}

#[test]
fn rule_field_keeps_page_shorthand_characters_literal() {
    // 非 URL 字段不启用 `<,` 语义，避免影响普通文本规则。
    let r = compile_rule("x<,{{page}}>y", "name").unwrap();
    let out = make_page_executor()
        .eval_string(&r, "", ContentKind::Html)
        .unwrap();
    assert_eq!(out, "x<,2>y");
}

fn make_page_executor() -> RuleExecutor {
    let mut ctx = RuleContext::new(RuleStage::Detail, "name").with_js(Arc::new(MockJs));
    ctx.page = 2;
    RuleExecutor::new(ctx)
}

#[test]
fn url_template_key_uses_declared_charset_and_js_url_rerenders_placeholders() {
    let make = |field: &str, key: &str| {
        let mut ctx = RuleContext::new(RuleStage::Search, field).with_js(Arc::new(MockJs));
        ctx.search_key = key.to_string();
        ctx.vars.insert("key".into(), key.to_string());
        ctx.vars.insert("searchKey".into(), key.to_string());
        RuleExecutor::new(ctx)
    };
    // GBK 站点：key 必须按 GBK 百分号编码，而不是把中文原样塞进查询串。
    let gbk = compile_rule(
        "https://e.com/s?q={{key}}&p={{page}},{\"charset\":\"gbk\"}",
        "searchUrl",
    )
    .unwrap();
    let mut e = make("searchUrl", "凡人修仙传");
    let out = e.eval_string(&gbk, "", ContentKind::Html).unwrap();
    assert_eq!(out, "https://e.com/s?q=%B7%B2%C8%CB%D0%DE%CF%C9%B4%AB&p=1");

    // `@js:` 不能当字面量 URL；脚本返回 URL 中的 {{key}} 也要按 GBK 重新渲染。
    let js_url = compile_rule("@js:url_with_key,{\"charset\":\"gbk\"}", "searchUrl").unwrap();
    assert!(matches!(
        js_url.pipeline.main,
        xy_reader_rule::ir::ast::MainExpr::Js {
            template: false,
            ..
        }
    ));
    let mut e = make("searchUrl", "凡人修仙传");
    let out = e.eval_string(&js_url, "", ContentKind::Html).unwrap();
    assert_eq!(out, "https://e.com/s?q=%B7%B2%C8%CB%D0%DE%CF%C9%B4%AB&p=2");
}
