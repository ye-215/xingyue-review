//! S-3 差分采集（XY-PLAN-014 §5 E2）：200 源真实规则字段在旧 `xy-rule` 与新 `xy-reader-rule`
//! 上跑同一输入，输出分类统计与样本，落 `docs/test/evidence/engine-slice/e2/s3_diff.json`。
//!
//! 运行：cargo run -p xy-reader-host --example s3_diff -- <manifest.json> <unique.json> <out.json>

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

use serde_json::{json, Value};
use xy_domain::{JsRequest, SourcePhase};
use xy_reader_model::failure::{RuleError, RuleErrorCause, RuleStage};
use xy_reader_model::ports::{BoxFuture, JsEvalRequest, JsEvalResponse, JsEvaluator};
use xy_reader_rule::exec::step::{ContentKind as NewKind, RuleContext, RuleExecutor};
use xy_reader_rule::ir::compile::compile_rule;
use xy_rule::state::{ContentKind as OldKind, Env};

const HTML_FIXTURE: &str = r#"<html><body>
<div id="info" class="book-info"><h1 class="name">测试书名</h1><span class="author">测试作者</span>
<a class="cover" href="/cover/1.jpg"><img src="/img/1.jpg" data-src="/lazy/1.jpg"></a>
<p class="intro">这是简介，包含连载、玄幻、测试关键字。</p><dd class="latest">最新章节 第3章</dd></div>
<div id="list" class="list"><dl><dt>第一卷</dt>
<dd><a href="/book/1.html">第1章 开始</a></dd><dd><a href="/book/2.html">第2章 继续</a></dd>
<dd><a href="/book/3.html">第3章 结束</a></dd></dl></div>
<div id="content" class="content" name="content"><h2 class="title">第1章 开始</h2>
<p>第一段正文，包含标点、数字123与示例内容。</p><p>第二段正文，包含测试关键字和更多内容。</p>
<a href="/book/2.html">下一章</a></div>
<ul class="chapter-list"><li class="chapter"><a href="/chapter/1">第1章</a></li>
<li class="chapter"><a href="/chapter/2">第2章</a></li></ul>
</body></html>"#;

const JSON_FIXTURE: &str = r#"{"code":0,"msg":"ok","data":{"id":1,"name":"测试书名","title":"第1章 开始","author":"测试作者","intro":"这是简介","content":"正文内容","url":"/book/1","cover":"/cover/1.jpg","list":[{"id":1,"name":"第1章","title":"第1章 开始","url":"/chapter/1","chapterName":"第1章","chapterUrl":"/chapter/1"}],"chapters":[{"id":1,"name":"第1章","url":"/chapter/1"},{"id":2,"name":"第2章","url":"/chapter/2"}]},"list":[{"id":1,"name":"第1章","title":"第1章 开始","url":"/chapter/1"},{"id":2,"name":"第2章","title":"第2章 继续","url":"/chapter/2"}],"items":[{"id":1,"name":"测试书名","title":"第1章 开始","url":"/book/1"}],"bookName":"测试书名","bookAuthor":"测试作者","chapterName":"第1章 开始","chapterUrl":"/chapter/1","isVolume":false}"#;

struct Bridge;

impl JsEvaluator for Bridge {
    fn eval<'a>(&'a self, req: JsEvalRequest) -> BoxFuture<'a, Result<JsEvalResponse, RuleError>> {
        Box::pin(async move {
            let phase = match req.stage {
                RuleStage::Search => SourcePhase::Search,
                RuleStage::Explore => SourcePhase::Explore,
                RuleStage::Detail => SourcePhase::Detail,
                RuleStage::Toc => SourcePhase::Toc,
                RuleStage::Content => SourcePhase::Content,
            };
            let mut jreq = JsRequest::new(req.script.clone(), phase, req.bindings.clone());
            jreq.timeout_ms = req.timeout_ms;
            jreq.memory_limit_bytes = req.memory_limit_bytes;
            let ev = xy_js::QuickJsEvaluator::new();
            match xy_domain::JsEvaluator::eval(&ev, jreq) {
                Ok(r) => Ok(JsEvalResponse {
                    value: r.value,
                    logs: r.logs,
                }),
                Err(e) => Err(RuleError::new(
                    req.stage,
                    req.field,
                    req.script,
                    RuleErrorCause::Script,
                    e.to_string(),
                    "",
                )),
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    StrHtml,
    StrJson,
    StrJsText,
    ListHtml,
    ListJson,
}

impl Mode {
    fn label(self) -> &'static str {
        match self {
            Mode::StrHtml => "string_html",
            Mode::StrJson => "string_json",
            Mode::StrJsText => "string_json_as_text",
            Mode::ListHtml => "list_html",
            Mode::ListJson => "list_json",
        }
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

fn collect_fields(src: &Value) -> Vec<(RuleStage, String, String)> {
    let mut out = Vec::new();
    for stage in [
        RuleStage::Search,
        RuleStage::Explore,
        RuleStage::Detail,
        RuleStage::Toc,
        RuleStage::Content,
    ] {
        let (sec, keys) = stage_fields(stage);
        let Some(obj) = src.get(sec).and_then(|v| v.as_object()) else {
            continue;
        };
        for k in keys {
            if let Some(r) = obj.get(*k).and_then(|v| v.as_str()) {
                if !r.trim().is_empty() {
                    out.push((stage, format!("{sec}.{k}"), r.to_string()));
                }
            }
        }
    }
    out
}

fn old_eval(src: &Value, rule: &str, mode: Mode) -> Result<String, String> {
    let mut env = Env::new(src);
    env.js_lib = src
        .get("jsLib")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let base = src
        .get("bookSourceUrl")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (content, kind) = match mode {
        Mode::StrHtml | Mode::ListHtml => (HTML_FIXTURE, OldKind::Html),
        Mode::StrJson => (JSON_FIXTURE, OldKind::Json),
        Mode::StrJsText => (JSON_FIXTURE, OldKind::Html),
        Mode::ListJson => (JSON_FIXTURE, OldKind::Json),
    };
    env.content = content.to_string();
    env.content_kind = kind;
    env.base_url = base.clone();
    let env = Rc::new(RefCell::new(env));
    match mode {
        Mode::ListHtml | Mode::ListJson => {
            let items = xy_rule::eval_list(&env, rule, content, kind, &base)?;
            Ok(items
                .iter()
                .map(|i| i.content_string())
                .collect::<Vec<_>>()
                .join("\x1f"))
        }
        _ => xy_rule::eval_string(&env, rule, content, kind, &base),
    }
}

fn new_eval(
    src: &Value,
    stage: RuleStage,
    field: &str,
    rule: &str,
    mode: Mode,
) -> Result<String, String> {
    let compiled = compile_rule(rule, field).map_err(|ds| {
        format!(
            "compile:{}",
            ds.iter()
                .map(|d| d.code.as_str())
                .collect::<Vec<_>>()
                .join(",")
        )
    })?;
    let base = src
        .get("bookSourceUrl")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mut ctx = RuleContext::new(stage, field)
        .with_base_url(base)
        .with_js(std::sync::Arc::new(Bridge));
    ctx.source = src.clone();
    ctx.js_lib = src
        .get("jsLib")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (content, kind) = match mode {
        Mode::StrHtml | Mode::ListHtml => (HTML_FIXTURE, NewKind::Html),
        Mode::StrJson => (JSON_FIXTURE, NewKind::Json),
        Mode::StrJsText => (JSON_FIXTURE, NewKind::Html),
        Mode::ListJson => (JSON_FIXTURE, NewKind::Json),
    };
    let mut ex = RuleExecutor::new(ctx);
    match mode {
        Mode::ListHtml | Mode::ListJson => {
            let items = ex
                .eval_list(&compiled, content, kind)
                .map_err(|e| e.to_string())?;
            Ok(items
                .iter()
                .map(|it| match it {
                    xy_reader_rule::exec::step::Item::Html(h) => h.clone(),
                    xy_reader_rule::exec::step::Item::Json(v) => match v {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    },
                })
                .collect::<Vec<_>>()
                .join("\x1f"))
        }
        _ => ex
            .eval_string(&compiled, content, kind)
            .map_err(|e| e.to_string()),
    }
}

fn is_js(rule: &str) -> bool {
    rule.contains("@js:") || rule.contains("<js>") || rule.trim_start().starts_with("js:")
}

fn is_jsonish(rule: &str) -> bool {
    rule.contains('$') || rule.contains("@json:") || is_js(rule)
}

fn classify_new_compile(code: &str) -> &'static str {
    if code.contains("xpath_unsupported") || code.contains("xpath_invalid") {
        "new_compile_xpath_subset_policy"
    } else if code.contains("regex_unsupported") {
        "new_compile_regex_unsupported"
    } else if code.contains("regex_invalid") {
        "new_compile_regex_invalid_old_silent"
    } else if code.contains("connector_disallows_js_regex") || code.contains("connector_mixed_rule")
    {
        "new_compile_connector_policy"
    } else if code.contains("put_js_unsupported") || code.contains("js_directive_unsupported") {
        "new_compile_js_directive_policy"
    } else if code.contains("template_context_js_only") {
        "new_compile_template_context"
    } else if code.contains("unclosed_template")
        || code.contains("unclosed_quote")
        || code.contains("unbalanced_bracket")
        || code.contains("unclosed_js_tag")
        || code.contains("unclosed_put")
    {
        "new_compile_lexer_strict_diag"
    } else if code.contains("css_invalid") {
        "new_compile_css_invalid"
    } else {
        "new_compile_other"
    }
}

fn explain_output_diff(rule: &str) -> &'static str {
    if rule.contains("%%") {
        return "new_support_double_percent_interleave";
    }
    if rule.contains("##") {
        let reps: Vec<&str> = rule.split("##").skip(2).collect();
        if reps.iter().any(|r| r.contains('\\') || r.contains('$')) {
            return "new_replacement_java_semantics_fix";
        }
    }
    if rule.contains("(?=")
        || rule.contains("(?<=")
        || rule.contains("(?<!")
        || rule.contains("(?!")
    {
        return "new_regex_lookaround_supported";
    }
    if let Some(pos) = rule.find("@js:") {
        let tail = &rule[pos + 4..];
        if tail.contains("||") || tail.contains("&&") || tail.contains("%%") {
            return "old_lexer_split_js_tail_bug";
        }
    }
    if rule.trim_start().starts_with("//")
        || rule.contains("@xpath:")
        || rule.contains("/text()")
        || rule.contains("/@")
        || rule.contains("following-sibling")
        || rule.contains("position()")
    {
        return "xpath_subset_extension_or_fix";
    }
    if rule.contains("@put:") && rule.matches("@put:").count() > 1 {
        return "new_multi_put";
    }
    "unexplained"
}

/// XY-SPEC-005 §4.1 四分类归因：legacy_bug / unsupported_1_0 / md3_only_deferred / implementation_gap。
fn attribution(cat: &str, new: &str) -> &'static str {
    match cat {
        "new_compile_xpath_subset_policy" => {
            if new.contains("xpath_invalid") {
                "legacy_bug"
            } else {
                "unsupported_1_0"
            }
        }
        "new_compile_connector_policy"
        | "new_compile_js_directive_policy"
        | "new_compile_template_context" => "unsupported_1_0",
        "xpath_subset_extension_or_fix"
        | "new_replacement_java_semantics_fix"
        | "old_lexer_split_js_tail_bug"
        | "new_regex_lookaround_supported"
        | "new_support_double_percent_interleave" => "legacy_bug",
        "unexplained" | "new_runtime_err_old_ok" => "implementation_gap",
        c if c.starts_with("new_compile_") => "legacy_bug",
        _ => "implementation_gap",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: s3_diff <manifest.json> <unique.json> <out.json>");
        std::process::exit(2);
    }
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let corpus: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(&args[2]).unwrap()).unwrap();
    xy_js::install_js_hook();

    let items = manifest["items"].as_array().unwrap();
    let mut total_fields = 0usize;
    let mut total_cases = 0usize;
    let mut equal = 0usize;
    let mut both_err = 0usize;
    let mut cats: BTreeMap<String, usize> = BTreeMap::new();
    let mut attrs: BTreeMap<String, usize> = BTreeMap::new();
    let mut samples: Vec<Value> = Vec::new();
    let mut xpath_stats: BTreeMap<String, usize> = BTreeMap::new();
    let mut xpath_rules = 0usize;
    let mut field_count_by_stage: BTreeMap<String, usize> = BTreeMap::new();

    for it in items {
        let ci = it["corpus_index"].as_u64().unwrap() as usize;
        let src = &corpus[ci];
        let sid = it["id"].as_str().unwrap_or("");
        let fields = collect_fields(src);
        total_fields += fields.len();
        for (stage, fname, rule) in &fields {
            *field_count_by_stage
                .entry(format!("{:?}", stage))
                .or_default() += 1;
            let rt = rule.trim();
            let is_xp = rt.starts_with("//")
                || rt.starts_with("@xpath:")
                || rt.contains("/text()")
                || rt.contains("/@");
            if is_xp {
                xpath_rules += 1;
                for (k, pat) in [
                    ("slash_text", "/text()"),
                    ("slash_at", "/@"),
                    ("following_sibling", "following-sibling"),
                    ("contains_pred", "contains("),
                    ("position_pred", "position()"),
                    ("class_prefix", "@class^="),
                    ("attr_compare", "@href"),
                    ("double_percent", "%%"),
                    ("at_xpath", "@xpath:"),
                ] {
                    if rule.contains(pat) {
                        *xpath_stats.entry(k.to_string()).or_default() += 1;
                    }
                }
            }
            let mut modes = vec![Mode::StrHtml];
            if is_jsonish(rule) {
                modes.push(Mode::StrJson);
            }
            if is_js(rule) {
                modes.push(Mode::StrJsText);
            }
            if fname.ends_with("bookList") || fname.ends_with("chapterList") {
                modes.push(Mode::ListHtml);
                if is_jsonish(rule) {
                    modes.push(Mode::ListJson);
                }
            }
            for mode in modes {
                total_cases += 1;
                let old = catch_unwind(AssertUnwindSafe(|| old_eval(src, rule, mode)))
                    .unwrap_or_else(|p| Err(format!("panic: old engine: {}", panic_msg(&p))));
                let new = catch_unwind(AssertUnwindSafe(|| {
                    new_eval(src, *stage, fname, rule, mode)
                }))
                .unwrap_or_else(|p| Err(format!("panic: new engine: {}", panic_msg(&p))));
                let outcome: Option<(&str, &str)> = match (&old, &new) {
                    (Ok(a), Ok(b)) if a == b => {
                        equal += 1;
                        None
                    }
                    (Err(_), Err(_)) => {
                        both_err += 1;
                        None
                    }
                    (Ok(a), Ok(b)) => {
                        let _ = (a, b);
                        Some((explain_output_diff(rule), "output_diff"))
                    }
                    (Ok(_), Err(e)) => {
                        if e.starts_with("compile:") {
                            Some((classify_new_compile(e), "old_ok_new_compile_err"))
                        } else {
                            Some(("new_runtime_err_old_ok", "old_ok_new_err"))
                        }
                    }
                    (Err(_), Ok(_)) => Some((explain_output_diff(rule), "old_err_new_ok")),
                };
                if let Some((cat, sub)) = outcome {
                    let new_summary = new
                        .as_ref()
                        .map(|s| trunc(s))
                        .unwrap_or_else(|e| format!("ERR: {}", trunc(e)));
                    let attr = attribution(cat, &new_summary);
                    *attrs.entry(attr.to_string()).or_default() += 1;
                    *cats.entry(cat.to_string()).or_default() += 1;
                    if cat == "unexplained" || cat.starts_with("new_runtime") || samples.len() < 400
                    {
                        if samples.iter().filter(|s| s["category"] == cat).count() < 80 {
                            samples.push(json!({
                                "category": cat, "attribution": attr, "sub": sub, "source_id": sid,
                                "stage": format!("{:?}", stage), "field": fname, "mode": mode.label(),
                                "rule": rule,
                                "old": old.as_ref().map(|s| trunc(s)).unwrap_or_else(|e| format!("ERR: {}", trunc(e))),
                                "new": new_summary,
                            }));
                        }
                    }
                }
                let _ = &rule;
            }
        }
    }
    let out = json!({
        "tool": "xy-reader-host/examples/s3_diff.rs",
        "sources": items.len(),
        "total_fields": total_fields,
        "total_cases": total_cases,
        "equal": equal,
        "both_error": both_err,
        "diff_cases": total_cases - equal - both_err,
        "categories": cats,
        "attribution": attrs,
        "field_count_by_stage": field_count_by_stage,
        "xpath_corpus": {"rules_touched": xpath_rules, "features": xpath_stats},
        "samples": samples,
    });
    std::fs::write(&args[3], serde_json::to_string_pretty(&out).unwrap()).unwrap();
    println!(
        "total_cases={} equal={} both_err={} diff={}",
        total_cases,
        equal,
        both_err,
        total_cases - equal - both_err
    );
    for (k, v) in out["categories"].as_object().unwrap() {
        println!("  {k}: {v}");
    }
    for (k, v) in out["attribution"].as_object().unwrap() {
        println!("  attribution.{k}: {v}");
    }
}

fn panic_msg(p: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown".to_string()
    }
}

fn trunc(s: &str) -> String {
    s.chars().take(300).collect()
}
