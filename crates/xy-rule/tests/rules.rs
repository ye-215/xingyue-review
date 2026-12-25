use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use xy_rule::{
    eval_string,
    state::{ContentKind, Env},
};

fn env() -> Rc<RefCell<Env>> {
    Rc::new(RefCell::new(Env::new(
        &json!({"bookSourceUrl":"https://example.invalid","bookSourceName":"t"}),
    )))
}

#[test]
fn static_rules_without_js_hook() {
    let e = env();
    let html = r#"<ul><li><a href="/1">A</a></li><li><a href="/2">B</a></li></ul>"#;
    assert_eq!(
        eval_string(
            &e,
            "tag.li@tag.a@text",
            html,
            ContentKind::Html,
            "https://example.invalid/"
        )
        .unwrap(),
        "A\nB"
    );
    assert_eq!(
        eval_string(
            &e,
            "tag.li.1@tag.a@href",
            html,
            ContentKind::Html,
            "https://example.invalid/"
        )
        .unwrap(),
        "https://example.invalid/2"
    );
    assert_eq!(
        eval_string(
            &e,
            "@json:$[0].n",
            r#"[{"n":"x"}]"#,
            ContentKind::Json,
            "https://e.invalid/"
        )
        .unwrap(),
        "x"
    );
}

#[test]
fn js_rule_without_hook_is_error_not_panic() {
    let e = env();
    let res = eval_string(
        &e,
        "@js:1+1",
        "",
        ContentKind::Html,
        "https://example.invalid/",
    );
    assert!(res.is_err());
    assert!(res.unwrap_err().contains("js evaluator not installed"));
}
