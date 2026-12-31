//! XY-PLAN-033 Part A 兼容补缺回归：URL options 宽松解析、Jsoup/CSS 索引归一化、
//! 模式前缀大小写、模板词法与 `<js>` 分支顺序、XPath `text()`/`@attr` + `@js:` 尾段。

use serde_json::json;
use xy_reader_model::failure::RuleStage;
use xy_reader_rule::exec::step::{ContentKind, RuleContext, RuleExecutor as Ex};
use xy_reader_rule::exec::template::parse_url_options;
use xy_reader_rule::ir::ast::*;
use xy_reader_rule::ir::compile::compile_rule;

const HTML: &str = r#"<html><body>
<div class="hover:text-primary bg-gray-950/95">Tail</div>
<div class="intro">Intro<span>X</span><p>Hello <b>World</b></p></div>
<ul class="list">
  <li class="item"><a href="/x/0">Zero</a></li>
  <li class="item"><a href="/x/1">One</a></li>
  <li class="item"><a href="/x/2">Two</a></li>
  <li class="item"><a href="/x/3">Three</a></li>
</ul>
<p class="bookintro">  Book  </p>
</body></html>"#;

const JSON_DOC: &str = r#"{"title":"T","id":42}"#;

fn eval(rule: &str, content: &str, kind: ContentKind) -> String {
    let compiled = compile_rule(rule, "t").unwrap_or_else(|e| panic!("compile {rule}: {e:?}"));
    Ex::new(RuleContext::new(RuleStage::Search, "t"))
        .eval_string(&compiled, content, kind)
        .unwrap_or_else(|e| panic!("eval {rule}: {e}"))
}

#[test]
fn url_options_accepts_js_object_literal() {
    let (base, opts) = parse_url_options(
        "https://e.com/s,{ charset: 'gbk', method: \"POST\", retry: 2, \
         headers: { 'User-Agent': 'x', }, }",
    )
    .unwrap();
    assert_eq!(base, "https://e.com/s");
    let o = opts.unwrap();
    assert_eq!(o.charset.as_deref(), Some("gbk"));
    assert_eq!(o.method.as_deref(), Some("POST"));
    assert_eq!(o.retry, Some(json!(2)));
    assert_eq!(o.headers.unwrap()["User-Agent"], json!("x"));

    let compiled = compile_rule("https://e.com/s,{ method: 'GET' }", "searchUrl").unwrap();
    assert!(matches!(compiled.value_mode, ValueMode::UrlTemplate { .. }));
    // `webView:true` 仍明确诊断（Part B 规格修订前不静默忽略）。
    assert_eq!(
        compile_rule("https://e.com/s,{ webView: true }", "searchUrl").unwrap_err()[0].code,
        "unsupported_url_option"
    );
    assert_eq!(
        compile_rule("https://e.com/s,{bad}", "searchUrl").unwrap_err()[0].code,
        "url_options_invalid"
    );
    // JS 脚本体内的对象字面量不误报 URL options。
    assert!(compile_rule("@js:return 'https://e.com/';if(x){a,{b:1}}", "searchUrl").is_ok());
}

#[test]
fn bracket_indexes_normalize_and_execute() {
    assert_eq!(
        eval("class.item[0]@tag.a@text", HTML, ContentKind::Html),
        "Zero"
    );
    assert_eq!(
        eval("class.item[-1]@tag.a@text", HTML, ContentKind::Html),
        "Three"
    );
    assert_eq!(
        eval("class.item[1:2]@tag.a@text", HTML, ContentKind::Html),
        "One\nTwo"
    );
    assert_eq!(
        eval("class.item[2:]@tag.a@text", HTML, ContentKind::Html),
        "Two\nThree"
    );
    assert_eq!(
        eval("class.item[:1]@tag.a@text", HTML, ContentKind::Html),
        "Zero\nOne"
    );
    assert_eq!(
        eval("class.item[2,0]@tag.a@text", HTML, ContentKind::Html),
        "Zero\nTwo"
    );
    assert_eq!(
        eval("class.item[!1]@tag.a@text", HTML, ContentKind::Html),
        "Zero\nTwo\nThree"
    );
    assert_eq!(
        eval("class.item[!1:2]@tag.a@text", HTML, ContentKind::Html),
        "Zero\nThree"
    );
    // CSS 属性选择器不受方括号索引识别影响。
    let compiled = compile_rule("meta[property=\"og:title\"]@content", "t").unwrap();
    assert!(matches!(
        compiled.pipeline.main,
        MainExpr::Plain(PlainExpr::Dom { .. })
    ));
}

#[test]
fn jsoup_class_prefix_escapes_tailwind_syntax() {
    assert_eq!(
        eval("class.hover:text-primary@text", HTML, ContentKind::Html),
        "Tail"
    );
    assert_eq!(
        eval("class.bg-gray-950/95@text", HTML, ContentKind::Html),
        "Tail"
    );
}

#[test]
fn prefix_aliases_are_case_insensitive() {
    assert_eq!(eval("@JSon:$.title", JSON_DOC, ContentKind::Json), "T");
    assert_eq!(
        eval(
            "@XPath://p[@class='bookintro']/text()",
            HTML,
            ContentKind::Html
        ),
        "Book"
    );
    assert_eq!(
        eval("@CSS:.intro@text", HTML, ContentKind::Html),
        "IntroXHello World"
    );
    assert_eq!(
        eval("css:.intro@text", HTML, ContentKind::Html),
        "IntroXHello World"
    );
}

#[test]
fn xpath_text_and_attr_with_at_js_tail() {
    let compiled = compile_rule("//p[@class='bookintro']/text()@js:result.trim()", "t").unwrap();
    match compiled.pipeline.main {
        MainExpr::SelectorJs { selector, kind, .. } => {
            assert_eq!(kind, ScriptKind::TailAtJs);
            assert!(matches!(
                *selector,
                MainExpr::Plain(PlainExpr::XPath { .. })
            ));
        }
        other => panic!("expected SelectorJs, got {other:?}"),
    }
    let compiled = compile_rule("//meta[@property='og:image']/@content@js:result", "t").unwrap();
    assert!(matches!(
        compiled.pipeline.main,
        MainExpr::SelectorJs { .. }
    ));
}

#[test]
fn template_lexer_and_js_selector_branches() {
    let compiled = compile_rule("{{//div/a}}", "t").unwrap();
    assert!(matches!(compiled.pipeline.main, MainExpr::Template { .. }));
    // 模板中的 HTML/CSS 花括号与 XPath `//*` 不破坏词法。
    let html_tpl = "<style>.a{color:red}</style>{{//div/a}}";
    assert!(compile_rule(html_tpl, "t").is_ok());
    let js_comment_tpl = "{{\n// 注释\nlet x = 'a}b'; x\n}}";
    assert!(compile_rule(js_comment_tpl, "t").is_ok());
    // selector 为模板/URL 常量时仍走模板分支，而非 CSS 校验。
    let compiled =
        compile_rule("https://e.com/api?title={{$.title}}\n<js>result</js>", "t").unwrap();
    assert!(matches!(
        compiled.pipeline.main,
        MainExpr::SelectorJs {
            selector,
            kind: ScriptKind::MiddleTagJs,
            ..
        } if matches!(*selector, MainExpr::Template { .. })
    ));
}
