//! 执行层边界：DOM/伪类/索引、XPath、JSONPath、模板、替换、正则三档、列表与字段求值。

use serde_json::Value;
use xy_reader_model::failure::RuleStage;
use xy_reader_rule::exec::json as jpath;
use xy_reader_rule::exec::regex::{CompiledRegex, RegexBudget, RegexRuntimeError, RegexTier};
use xy_reader_rule::exec::step::{ContentKind, Item, RuleContext, RuleExecutor as Ex};
use xy_reader_rule::ir::compile::compile_rule;

const HTML: &str = r#"<html><body>
<div class="book"><a href="/b/1" title="t">A</a><span class="author">Author</span></div>
<ul class="list">
  <li class="item"><a href="/x/1">One</a></li>
  <li class="item"><a href="/x/2">Two</a></li>
</ul>
<div class="intro">Intro<span>X</span><p>Hello <b>World</b></p><a href="/p">link</a></div>
<dl><dd><a href="/d/1">D1</a></dd><dd><a href="/d/2">D2</a></dd></dl>
</body></html>"#;

const JSON_DOC: &str =
    r#"{"title":"T","id":42,"items":[{"name":"N1","id":1},{"name":"N2","id":2}]}"#;

fn ex() -> Ex {
    Ex::new(RuleContext::new(RuleStage::Search, "t").with_base_url("https://e.com/a/"))
}

fn eval(rule: &str, content: &str, kind: ContentKind) -> String {
    let r = compile_rule(rule, "t").unwrap_or_else(|e| panic!("compile {rule}: {e:?}"));
    ex().eval_string(&r, content, kind)
        .unwrap_or_else(|e| panic!("eval {rule}: {e}"))
}

#[test]
fn html_dom_and_url_resolution() {
    assert_eq!(
        eval("class.book@tag.a@href", HTML, ContentKind::Html),
        "https://e.com/b/1"
    );
    assert_eq!(eval("class.book@tag.a@text", HTML, ContentKind::Html), "A");
    assert_eq!(
        eval("class.book@tag.span@text", HTML, ContentKind::Html),
        "Author"
    );
    assert_eq!(
        eval("@@class.book@tag.a@text", HTML, ContentKind::Html),
        "A"
    );
    assert!(eval("tag.a@href", HTML, ContentKind::Html).starts_with("https://e.com/b/1"));
    assert_eq!(
        eval("class.book@tag.a@all", HTML, ContentKind::Html).contains("href=\"/b/1\""),
        true
    );
}

#[test]
fn css_index_pseudo_exclude_and_range() {
    assert_eq!(eval("class.item.0@text", HTML, ContentKind::Html), "One");
    assert_eq!(eval("class.item.-1@text", HTML, ContentKind::Html), "Two");
    assert_eq!(
        eval("class.item:contains(Two)@text", HTML, ContentKind::Html),
        "Two"
    );
    assert_eq!(
        eval("class.item:matches(Two)@text", HTML, ContentKind::Html),
        "Two"
    );
    assert_eq!(
        eval("class.item.0:1@text", HTML, ContentKind::Html),
        "One\nTwo"
    );
    assert_eq!(eval("class.item!0@text", HTML, ContentKind::Html), "Two");
    let html2 = "<p>连载中</p><p>完结</p>";
    assert_eq!(
        eval("text.连载@text", html2, ContentKind::Html),
        "连载中完结\n连载中完结\n连载中"
    );
}

#[test]
fn alt_concat_replace_chain() {
    assert_eq!(
        eval(
            "class.missing@text || class.author@text",
            HTML,
            ContentKind::Html
        ),
        "Author"
    );
    assert_eq!(
        eval(
            "class.book@tag.a@text && class.author@text",
            HTML,
            ContentKind::Html
        ),
        "A Author"
    );
    assert_eq!(
        eval("class.book@tag.a@text##A##B", HTML, ContentKind::Html),
        "B"
    );
    assert_eq!(
        eval("class.book@tag.a@text##A##B##B##C", HTML, ContentKind::Html),
        "C"
    );
    assert_eq!(
        eval(
            "class.missing@text %% class.author@text",
            HTML,
            ContentKind::Html
        ),
        "Author"
    );
    // 旧引擎 `&&` 跳过空分支，不在首个空分支短路（S-3 对齐）。
    assert_eq!(
        eval(
            "class.missing@text && class.author@text",
            HTML,
            ContentKind::Html
        ),
        "Author"
    );
    assert_eq!(
        eval(
            "class.missing@text && class.other@text",
            HTML,
            ContentKind::Html
        ),
        ""
    );
    // 纯 @put 在 JSON 模式下不得因 put 选择器非 JSONPath 报错。
    assert_eq!(
        eval("@put:{n:\"tag.a@text\"}", JSON_DOC, ContentKind::Json),
        ""
    );
}

#[test]
fn xpath_subset_extended() {
    assert_eq!(
        eval("//div[@class=\"intro\"]/p/text()", HTML, ContentKind::Html),
        "Hello"
    );
    assert_eq!(
        eval("//div[@class=\"intro\"]/a/@href", HTML, ContentKind::Html),
        "/p"
    );
    assert_eq!(eval("//dd/a/@href", HTML, ContentKind::Html), "/d/1");
    assert_eq!(
        eval("//dd[position()<2]/a/text()", HTML, ContentKind::Html),
        "D1"
    );
    assert_eq!(eval("//dd[last()]/a/text()", HTML, ContentKind::Html), "D2");
    assert_eq!(eval("//dd[2]/a/@href", HTML, ContentKind::Html), "/d/2");
    assert_eq!(
        eval(
            "//dd[1]/following-sibling::dd/a/text()",
            HTML,
            ContentKind::Html
        ),
        "D2"
    );
    assert_eq!(
        eval(
            "//div[contains(@class,'int')]/p/text()",
            HTML,
            ContentKind::Html
        ),
        "Hello"
    );
    assert_eq!(eval("//a[@href^=\"/d/\"]", HTML, ContentKind::Html), "D1"); // string 模式取首元素文本
    assert_eq!(
        eval("//*[@title=\"t\"]/text()", HTML, ContentKind::Html),
        "A"
    );
}

#[test]
fn json_path_and_filter() {
    assert_eq!(eval("$.title", JSON_DOC, ContentKind::Json), "T");
    assert_eq!(
        eval("$.items[*].name", JSON_DOC, ContentKind::Json),
        "N1\nN2"
    );
    assert_eq!(
        eval("$.items[?(@.id == 2)].name", JSON_DOC, ContentKind::Json),
        "N2"
    );
    assert_eq!(eval("$.items[0].name", JSON_DOC, ContentKind::Json), "N1");
    assert_eq!(eval("name", JSON_DOC, ContentKind::Json), "");
    let err = ex()
        .eval_string(
            &compile_rule("class.list@tag.a@text", "t").unwrap(),
            JSON_DOC,
            ContentKind::Json,
        )
        .unwrap_err();
    assert!(err.message.contains("json_rule_unparsed"));
    assert_eq!(
        eval("$.items", JSON_DOC, ContentKind::Json),
        "[{\"id\":1,\"name\":\"N1\"},{\"id\":2,\"name\":\"N2\"}]"
    );
    assert!(jpath::parse_path("$.a[0].b").is_ok());
    assert!(jpath::parse_path("$.a[").is_err());
}

#[test]
fn templates_and_json_prefix() {
    assert_eq!(eval("{{$.title}}", JSON_DOC, ContentKind::Json), "T");
    assert_eq!(
        eval(
            "{{$.title}}-{{$.items[0].name}}",
            JSON_DOC,
            ContentKind::Json
        ),
        "T-N1"
    );
    assert_eq!(
        eval("@json:$.items[0].name", JSON_DOC, ContentKind::Html),
        "N1"
    );
    assert_eq!(
        eval(
            "{{$.title}}/{{$.items[1].name}}",
            JSON_DOC,
            ContentKind::Json
        ),
        "T/N2"
    );
    assert_eq!(
        eval("@json:{{$.title}}", JSON_DOC, ContentKind::Json),
        "@json:T"
    );
    assert_eq!(
        eval("{{@@class.author@text}}", HTML, ContentKind::Html),
        "Author"
    );
    assert_eq!(
        eval("{{@@class.book@tag.a@text##A##Z}}", HTML, ContentKind::Html),
        "Z"
    );
    assert_eq!(
        eval("Chapter-{{$.id}}", JSON_DOC, ContentKind::Json),
        "Chapter-42"
    );
}

#[test]
fn put_and_get_vars() {
    let put_rule = compile_rule("$.title@put:{id:$.id}", "t").unwrap();
    let mut e = ex();
    let out = e
        .eval_string(&put_rule, JSON_DOC, ContentKind::Json)
        .unwrap();
    assert_eq!(out, "T");
    assert_eq!(e.vars().get("id").map(|s| s.as_str()), Some("42"));
    let get_rule = compile_rule("@get:{id}", "t").unwrap();
    assert_eq!(
        ex().eval_string(&get_rule, "", ContentKind::Html).unwrap(),
        ""
    );
    let out2 = e
        .eval_string(&get_rule, JSON_DOC, ContentKind::Json)
        .unwrap();
    assert_eq!(out2, "42");
}

#[test]
fn regex_three_tiers_and_budget() {
    let linear = CompiledRegex::compile("a+", &RegexBudget::default()).unwrap();
    assert_eq!(linear.tier(), RegexTier::Linear);
    assert_eq!(linear.replace_all("baaac", "X").unwrap(), "bXc");
    let lookbehind = compile_rule("class.x@text##(?<=a)b##c", "t").unwrap();
    assert_eq!(
        lookbehind.pipeline.replacements[0].regex.tier(),
        RegexTier::Fancy
    );
    let mut e = ex();
    assert_eq!(
        e.eval_string(&lookbehind, "<div class=\"x\">ab</div>", ContentKind::Html)
            .unwrap(),
        "ac"
    );
    let capture = compile_rule("class.x@text##(?<=a)(b)##$1x", "t").unwrap();
    assert_eq!(
        e.eval_string(&capture, "<div class=\"x\">ab</div>", ContentKind::Html)
            .unwrap(),
        "abx"
    );
    let backref = compile_rule("class.x@text##(a)\\1##b", "t").unwrap();
    assert_eq!(
        backref.pipeline.replacements[0].regex.tier(),
        RegexTier::Fancy
    );
    assert_eq!(
        e.eval_string(&backref, "<div class=\"x\">aa</div>", ContentKind::Html)
            .unwrap(),
        "b"
    );
    assert!(compile_rule("class.x@text##(?<=##x", "t").is_err());
    let tiny = RegexBudget {
        backtrack_limit: 200,
    };
    let re = CompiledRegex::compile("(?=(a+)+\\1b)a", &tiny).unwrap();
    let text = format!("{}cb", "a".repeat(30));
    match re.replace_all(&text, "x") {
        Err(RegexRuntimeError::BudgetExceeded(_)) => {}
        other => panic!("expected budget exceeded, got {other:?}"),
    }
    let diag = compile_rule("class.x@text##(?<=##x", "t").unwrap_err();
    assert_eq!(diag[0].code, "regex_invalid");
}

#[test]
fn html_list_and_field_eval() {
    let rule = compile_rule("class.item", "bookList").unwrap();
    let mut e = ex();
    let items = e.eval_list(&rule, HTML, ContentKind::Html).unwrap();
    assert_eq!(items.len(), 2);
    assert!(matches!(&items[0], Item::Html(h) if h.contains("href=\"/x/1\"")));
    let name_rule = compile_rule("tag.a@href", "bookUrl").unwrap();
    assert_eq!(
        e.eval_field(&name_rule, &items[0]).unwrap(),
        "https://e.com/x/1"
    );
    let text_rule = compile_rule("tag.a@text", "name").unwrap();
    assert_eq!(e.eval_field(&text_rule, &items[1]).unwrap(), "Two");
}

#[test]
fn json_list_and_regex_list() {
    let rule = compile_rule("$.items", "bookList").unwrap();
    let mut e = Ex::new(RuleContext::new(RuleStage::Search, "bookList"));
    let items = e.eval_list(&rule, JSON_DOC, ContentKind::Json).unwrap();
    assert_eq!(items.len(), 2);
    let name_rule = compile_rule("$.name", "name").unwrap();
    assert_eq!(e.eval_field(&name_rule, &items[0]).unwrap(), "N1");
    let regex_rule = compile_rule(":\\d+", "list").unwrap();
    let ritems = e
        .eval_list(&regex_rule, "a1 b22", ContentKind::Html)
        .unwrap();
    assert_eq!(ritems.len(), 2);
    let placeholder = compile_rule("$0", "x").unwrap();
    assert_eq!(e.eval_field(&placeholder, &ritems[0]).unwrap(), "1");
    assert_eq!(e.eval_field(&placeholder, &ritems[1]).unwrap(), "22");
}

#[test]
fn empty_list_rule_and_empty_string() {
    let empty = compile_rule("", "t").unwrap();
    let mut e = ex();
    assert_eq!(e.eval_string(&empty, HTML, ContentKind::Html).unwrap(), "");
    let err = e.eval_list(&empty, HTML, ContentKind::Html).unwrap_err();
    assert_eq!(err.cause, xy_reader_model::failure::RuleErrorCause::Rule);
    assert!(err.message.contains("empty_list_rule"));
}

#[test]
fn trace_digest_and_value_render() {
    let rule = compile_rule("class.author@text", "t").unwrap();
    let mut e = Ex::new(RuleContext::new(RuleStage::Search, "t").with_trace());
    let out = e.eval_string(&rule, HTML, ContentKind::Html).unwrap();
    assert_eq!(out, "Author");
    let trace = e.ctx.trace.as_ref().unwrap();
    assert!(!trace.is_empty());
    let _ = Value::Null;
    let rv = xy_reader_rule::ir::ast::RuleValue::Text("x".into());
    assert_eq!(rv.render(), "x");
}

#[test]
fn bookurl_and_tocurl_take_first_match_only() {
    // 回归：搜索/详情里的 bookUrl、tocUrl 按 MD3 isUrl=true（getString0）语义只取首条；
    // 多个 <a> 不能再用换行拼接成非法 URL。普通字段仍保留多条换行拼接。
    let html =
        r#"<div class="card"><a href="/book/first/">1</a><a href="/book/second/">2</a></div>"#;
    for field in ["bookUrl", "tocUrl"] {
        let rule = compile_rule("tag.a@href", field).unwrap();
        let mut e =
            Ex::new(RuleContext::new(RuleStage::Search, field).with_base_url("https://e.com/"));
        assert_eq!(
            e.eval_string(&rule, html, ContentKind::Html).unwrap(),
            "https://e.com/book/first/",
            "field={field}"
        );
        assert_eq!(
            rule.value_mode,
            xy_reader_rule::ir::ast::ValueMode::SingleUrl
        );
    }
    // 普通字段不能被连带截断。
    let normal = compile_rule("tag.a@href", "name").unwrap();
    let mut e =
        Ex::new(RuleContext::new(RuleStage::Search, "name").with_base_url("https://e.com/"));
    assert_eq!(
        e.eval_string(&normal, html, ContentKind::Html).unwrap(),
        "https://e.com/book/first/
https://e.com/book/second/"
    );
}
