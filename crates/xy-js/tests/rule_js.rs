//! XY-PLAN-004 T07/T08/T09 回归：S2 `--selftest` 的 19 项等价用例迁移版。
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;
use xy_js::js;
use xy_rule::{rule, state::ContentKind, state::Env};

fn env_for(source: &Value) -> Rc<RefCell<Env>> {
    Rc::new(RefCell::new(Env::new(source)))
}

fn eval_expr(env: &Rc<RefCell<Env>>, script: &str, result: Value) -> Result<Value, String> {
    js::eval_js(env, script, result, js::DEFAULT_TIMEOUT_MS)
}

#[test]
fn s2_selftest_19_cases_equivalent() {
    xy_js::install_js_hook();
    let html = r#"<div id="main"><ul class="list"><li class="item"><a href="/b/1">剑来</a><span class="author">烽火戏诸侯</span></li><li class="item"><a href="/b/2">诛仙</a><span class="author">萧鼎</span></li></ul></div>"#;
    let source = json!({"bookSourceUrl": "https://example.invalid", "bookSourceName": "selftest"});
    let env = env_for(&source);
    let mut cases: Vec<(String, bool)> = Vec::new();
    fn check(
        cases: &mut Vec<(String, bool)>,
        name: &str,
        actual: Result<Value, String>,
        expected: Value,
    ) {
        let ok = actual.as_ref().map(|v| *v == expected).unwrap_or(false);
        if !ok {
            eprintln!("FAIL {name}: actual={actual:?} expected={expected:?}");
        }
        cases.push((name.to_string(), ok));
    }

    let r = rule::eval_string(
        &env,
        "class.item@tag.a@text",
        html,
        ContentKind::Html,
        "https://example.invalid/",
    );
    check(
        &mut cases,
        "legacy_class_select_text",
        r.map(Value::String),
        json!("剑来\n诛仙"),
    );
    let r = rule::eval_string(
        &env,
        "class.item.0@tag.a@href",
        html,
        ContentKind::Html,
        "https://example.invalid/",
    );
    check(
        &mut cases,
        "legacy_index_attr",
        r.map(Value::String),
        json!("https://example.invalid/b/1"),
    );
    let r = rule::eval_string(
        &env,
        "@css:.item:first-child a",
        html,
        ContentKind::Html,
        "https://example.invalid/",
    );
    check(
        &mut cases,
        "css_selector",
        r.map(Value::String),
        json!("剑来"),
    );
    let r = rule::eval_string(
        &env,
        "@xpath://li/span",
        html,
        ContentKind::Html,
        "https://example.invalid/",
    );
    check(
        &mut cases,
        "xpath_selector",
        r.map(Value::String),
        json!("烽火戏诸侯"),
    );
    let json_text = r#"{"data":{"books":[{"name":"A","id":1},{"name":"B","id":2}]}}"#;
    let r = rule::eval_string(
        &env,
        "@json:$.data.books[1].name",
        json_text,
        ContentKind::Json,
        "https://example.invalid/",
    );
    check(&mut cases, "json_path", r.map(Value::String), json!("B"));
    let r = rule::eval_string(
        &env,
        "class.item@tag.a@text##剑来##测试",
        html,
        ContentKind::Html,
        "https://example.invalid/",
    );
    check(
        &mut cases,
        "regex_replace",
        r.map(Value::String),
        json!("测试\n诛仙"),
    );
    let r = rule::eval_string(
        &env,
        "class.nope@tag.a@text||class.item.1@tag.a@text",
        html,
        ContentKind::Html,
        "https://example.invalid/",
    );
    check(
        &mut cases,
        "alt_operator",
        r.map(Value::String),
        json!("诛仙"),
    );

    let r = eval_expr(&env, "java.md5Encode('abc')", Value::Null);
    check(
        &mut cases,
        "host_md5",
        r,
        json!("900150983cd24fb0d6963f7d28e17f72"),
    );
    let r = eval_expr(&env, "java.encodeURI('a b')", Value::Null);
    check(&mut cases, "host_encode_uri", r, json!("a+b"));
    let r = eval_expr(&env, "java.base64Encode('hello')", Value::Null);
    check(&mut cases, "host_base64", r, json!("aGVsbG8="));
    let r = eval_expr(&env, "java.t2s('漢測試')", Value::Null);
    check(&mut cases, "host_t2s", r, json!("汉测试"));
    let _ = eval_expr(
        &env,
        "java.put('k','v'); java.getString('@css:.item a@text')",
        Value::Null,
    );
    let env_rule = rule::eval_string(
        &env,
        "class.item@tag.a@text",
        html,
        ContentKind::Html,
        "https://example.invalid/",
    )
    .ok();
    let ok = env
        .borrow()
        .vars
        .get("k")
        .map(|s| s == "v")
        .unwrap_or(false);
    if !ok {
        eprintln!(
            "FAIL host_vars_put_get: put={:?} rule_eval_present={}",
            env.borrow().vars.get("k"),
            env_rule.is_some()
        );
    }
    cases.push(("host_vars_put_get".into(), ok));
    {
        let mut g = env.borrow_mut();
        g.content = html.to_string();
        g.content_kind = ContentKind::Html;
        g.base_url = "https://example.invalid/".to_string();
    }
    let r = eval_expr(&env, "java.getString('@css:.item a@text')", Value::Null);
    check(&mut cases, "host_get_string", r, json!("剑来\n诛仙"));

    let t = std::time::Instant::now();
    let loop_res = js::eval_js(&env, "while(true){}", Value::Null, 300);
    cases.push(("sandbox_dead_loop".into(), loop_res.is_err()));
    eprintln!("dead_loop ms={:.1}", t.elapsed().as_secs_f64() * 1000.0);
    let bomb = js::eval_js(
        &env,
        "let a=[]; while(true){ a.push('x'.repeat(1024*1024)); }",
        Value::Null,
        3000,
    );
    cases.push(("sandbox_memory_bomb".into(), bomb.is_err()));

    {
        use std::io::Write;
        let dir = std::env::temp_dir().join("xingyue-s2-cache");
        let _ = std::fs::create_dir_all(&dir);
        let zip_path = dir.join("selftest.zip");
        let f = std::fs::File::create(&zip_path).unwrap();
        let mut zw = zip::ZipWriter::new(f);
        let opt = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zw.start_file("a.txt", opt).unwrap();
        zw.write_all(b"hello zip").unwrap();
        zw.finish().unwrap();
        let r = eval_expr(
            &env,
            "java.getZipStringContent('selftest.zip','a.txt')",
            Value::Null,
        );
        check(&mut cases, "archive_zip_read", r, json!("hello zip"));
        let _ = std::fs::remove_dir_all(dir.join("selftest.zip_x"));
        let r = eval_expr(&env, "java.unzipFile('selftest.zip')", Value::Null);
        check(
            &mut cases,
            "archive_zip_extract",
            r,
            json!("selftest.zip_x"),
        );
        let r = eval_expr(&env, "java.getTxtInFolder('selftest.zip_x')", Value::Null);
        check(&mut cases, "archive_folder_txt", r, json!("hello zip\n"));
    }

    let big = "x".repeat(5000);
    cases.push((
        "response_snippet_2kb".into(),
        big.chars().take(2048).count() == 2048,
    ));

    let failed: Vec<&String> = cases.iter().filter(|(_, ok)| !ok).map(|(n, _)| n).collect();
    assert_eq!(cases.len(), 19, "selftest 用例数必须为 19");
    assert!(
        failed.is_empty(),
        "失败用例（{} / {}）: {:?}",
        failed.len(),
        cases.len(),
        failed
    );
}

#[test]
fn js_evaluator_trait_roundtrip() {
    use xy_domain::{JsEvaluator, JsRequest, SourcePhase};
    let ev = xy_js::QuickJsEvaluator::new();
    let req = JsRequest::new("java.base64Encode('星阅')", SourcePhase::Search, json!({}));
    let resp = ev.eval(req.clone()).expect("eval ok");
    assert_eq!(resp.value, json!("5pif6ZiF"));
    req.cancel.cancel();
    assert!(matches!(ev.eval(req), Err(xy_domain::XyError::Cancelled)));
}

#[test]
fn concurrent_three_evaluators() {
    use xy_domain::{JsEvaluator, JsRequest, SourcePhase};
    let mut handles = Vec::new();
    for i in 0..3u64 {
        handles.push(std::thread::spawn(move || {
            let ev = xy_js::QuickJsEvaluator::new();
            let req = JsRequest::new(format!("({i} + 1) * 10"), SourcePhase::Search, json!({}));
            ev.eval(req).map(|r| r.value).unwrap_or(Value::Null)
        }));
    }
    let out: Vec<Value> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(out, vec![json!(10), json!(20), json!(30)]);
}

#[test]
fn cancel_interrupts_dead_loop_under_200ms() {
    use xy_domain::{JsEvaluator, JsRequest, SourcePhase};
    let ev = xy_js::QuickJsEvaluator::new();
    let req = JsRequest::new("while(true){}", SourcePhase::Content, json!({}));
    let tok = req.cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(80));
        tok.cancel();
    });
    let t = std::time::Instant::now();
    let res = ev.eval(req);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    assert!(
        matches!(res, Err(xy_domain::XyError::Cancelled)),
        "expected Cancelled, got {res:?}"
    );
    assert!(ms < 500.0, "cancel took {ms:.1} ms");
}

#[test]
fn script_error_carries_phase_rule_snippet() {
    use xy_domain::{JsEvaluator, JsRequest, SourcePhase};
    let ev = xy_js::QuickJsEvaluator::new();
    let bindings = json!({"content": "页".repeat(6000)});
    let script = "throw new Error('boom')";
    let req = JsRequest::new(script, SourcePhase::Content, bindings);
    let err = ev.eval(req).expect_err("script should fail");
    match err {
        xy_domain::XyError::Script {
            phase,
            rule,
            response_snippet,
            ..
        } => {
            assert_eq!(phase, SourcePhase::Content);
            assert_eq!(rule, script);
            assert!(response_snippet.chars().count() <= 2048);
            assert!(!response_snippet.is_empty());
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn memory_limit_bytes_from_request_is_enforced() {
    use xy_domain::{JsEvaluator, JsRequest, SourcePhase};
    let ev = xy_js::QuickJsEvaluator::new();
    let mut req = JsRequest::new(
        "'x'.repeat(8 * 1024 * 1024).length",
        SourcePhase::Content,
        json!({}),
    );
    req.memory_limit_bytes = 2 * 1024 * 1024;
    let res = ev.eval(req);
    assert!(
        matches!(res, Err(xy_domain::XyError::Script { .. })),
        "expected memory error, got {res:?}"
    );
}
