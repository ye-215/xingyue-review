//! 连接符 `%%` 交替求值与模板显式标志执行边界。

use xy_reader_model::failure::RuleStage;
use xy_reader_rule::exec::step::{ContentKind, Item, RuleContext, RuleExecutor as Ex};
use xy_reader_rule::ir::compile::compile_rule;

const HTML: &str = r#"<html><body>
<div class="book"><a href="/b/1" title="t">A</a><span class="author">Author</span></div>
<ul class="list">
  <li class="item"><a href="/x/1">One</a></li>
  <li class="item"><a href="/x/2">Two</a></li>
</ul>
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
fn interleave_alternates_strings_lines_and_lists() {
    let html = r#"<div class="line_en">EN1</div><div class="line_en">EN2</div>
<div class="line_cn">CN1</div><div class="line_cn">CN2</div>"#;
    assert_eq!(
        eval(
            "class.line_en@text %% class.line_cn@text",
            html,
            ContentKind::Html
        ),
        "EN1\nCN1\nEN2\nCN2"
    );
    let list_html = r#"<ul><li class="a">A1</li><li class="a">A2</li>
<li class="b">B1</li><li class="b">B2</li></ul>"#;
    let rule = compile_rule("class.a %% class.b", "bookList").unwrap();
    let mut e = ex();
    let items = e.eval_list(&rule, list_html, ContentKind::Html).unwrap();
    let rendered: Vec<String> = items
        .iter()
        .map(|it| match it {
            Item::Html(h) => h.clone(),
            Item::Json(v) => v.to_string(),
        })
        .collect();
    assert_eq!(rendered.len(), 4);
    assert!(rendered[0].contains("A1") && rendered[1].contains("B1"));
    assert!(rendered[2].contains("A2") && rendered[3].contains("B2"));
    assert_eq!(
        eval(
            "class.missing@text %% class.line_en@text",
            html,
            ContentKind::Html
        ),
        "EN1\nEN2"
    );
}

#[test]
fn template_explicit_json_and_js_flags() {
    assert_eq!(eval("{{@json:$.title}}", JSON_DOC, ContentKind::Html), "T");
    assert_eq!(
        eval(
            "{{//div[@class=\"book\"]/a/text()}}",
            HTML,
            ContentKind::Html
        ),
        "A"
    );
}
