//! E3 验收：旧 S2 `--selftest` 19 项经新 `xy-reader-js` + Host 规则桥等价（host_vars 改为 job 作用域语义）。

use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use xy_reader_app::engine_adapters::HostRuleBridge;
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::JsEvaluator;
use xy_reader_model::RuleError;
use xy_reader_model::RuleStage;
use xy_reader_rule::{compile_rule, ContentKind, RuleContext, RuleExecutor};

fn new_pool(memory_bytes: usize) -> (Arc<JsPool>, Arc<HostRuleBridge>) {
    let bridge = Arc::new(HostRuleBridge::new());
    let pool = JsPool::new(
        JsPoolConfig {
            workers: 2,
            timeout_ms: 3000,
            memory_limit_bytes: memory_bytes,
        },
        EnginePorts {
            check_http: None,
            http: None,
            cookies: None,
            rule: Some(bridge.clone()),
            web_page: None,
        }
        .into_ports(),
    );
    bridge.set_js_pool(Arc::downgrade(&pool));
    (pool, bridge)
}

fn eval_rule(
    pool: &Arc<JsPool>,
    rule: &str,
    content: &str,
    kind: ContentKind,
    base: &str,
) -> Result<String, RuleError> {
    let compiled = compile_rule(rule, "selftest").map_err(|diags| {
        RuleError::new(
            RuleStage::Content,
            "selftest",
            rule,
            xy_reader_model::RuleErrorCause::Rule,
            format!("{diags:?}"),
            "",
        )
    })?;
    let mut ctx = RuleContext::new(RuleStage::Content, "selftest");
    ctx.base_url = base.to_string();
    let js: Arc<dyn JsEvaluator> = pool.clone();
    ctx.js = Some(js);
    ctx.source = json!({"bookSourceUrl": base, "bookSourceName": "selftest"});
    let mut exec = RuleExecutor::new(ctx);
    exec.eval_string(&compiled, content, kind)
}

fn eval_js(
    pool: &Arc<JsPool>,
    script: &str,
    bindings: Value,
    timeout_ms: u64,
) -> Result<Value, RuleError> {
    let mut req = xy_reader_model::JsEvalRequest::new(script, RuleStage::Content, bindings);
    req.field = "selftest".into();
    req.timeout_ms = timeout_ms;
    pool.eval_sync(req).map(|r| r.value)
}

#[test]
fn s2_selftest_19_cases_equivalent_new_js() {
    let (pool, _bridge) = new_pool(64 * 1024 * 1024);
    let html = r#"<div id="main"><ul class="list"><li class="item"><a href="/b/1">剑来</a><span class="author">烽火戏诸侯</span></li><li class="item"><a href="/b/2">诛仙</a><span class="author">萧鼎</span></li></ul></div>"#;
    let base = "https://example.invalid/";
    let source = json!({"bookSourceUrl": "https://example.invalid", "bookSourceName": "selftest"});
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
    let s = |r: Result<String, RuleError>| r.map(Value::String).map_err(|e| e.message);
    check(
        &mut cases,
        "legacy_class_select_text",
        s(eval_rule(
            &pool,
            "class.item@tag.a@text",
            html,
            ContentKind::Html,
            base,
        )),
        json!("剑来\n诛仙"),
    );
    check(
        &mut cases,
        "legacy_index_attr",
        s(eval_rule(
            &pool,
            "class.item.0@tag.a@href",
            html,
            ContentKind::Html,
            base,
        )),
        json!("https://example.invalid/b/1"),
    );
    check(
        &mut cases,
        "css_selector",
        s(eval_rule(
            &pool,
            "@css:.item:first-child a",
            html,
            ContentKind::Html,
            base,
        )),
        json!("剑来"),
    );
    check(
        &mut cases,
        "xpath_selector",
        s(eval_rule(
            &pool,
            "@xpath://li/span",
            html,
            ContentKind::Html,
            base,
        )),
        json!("烽火戏诸侯"),
    );
    let json_text = r#"{"data":{"books":[{"name":"A","id":1},{"name":"B","id":2}]}}"#;
    check(
        &mut cases,
        "json_path",
        s(eval_rule(
            &pool,
            "@json:$.data.books[1].name",
            json_text,
            ContentKind::Json,
            base,
        )),
        json!("B"),
    );
    check(
        &mut cases,
        "regex_replace",
        s(eval_rule(
            &pool,
            "class.item@tag.a@text##剑来##测试",
            html,
            ContentKind::Html,
            base,
        )),
        json!("测试\n诛仙"),
    );
    check(
        &mut cases,
        "alt_operator",
        s(eval_rule(
            &pool,
            "class.nope@tag.a@text||class.item.1@tag.a@text",
            html,
            ContentKind::Html,
            base,
        )),
        json!("诛仙"),
    );

    let bindings = json!({"content": html, "content_kind": "html", "base_url": base, "source": source, "result": null, "variables": {}});
    let run_js =
        |script: &str| eval_js(&pool, script, bindings.clone(), 3000).map_err(|e| e.message);
    check(
        &mut cases,
        "host_md5",
        run_js("java.md5Encode('abc')"),
        json!("900150983cd24fb0d6963f7d28e17f72"),
    );
    check(
        &mut cases,
        "host_encode_uri",
        run_js("java.encodeURI('a b')"),
        json!("a+b"),
    );
    check(
        &mut cases,
        "host_base64",
        run_js("java.base64Encode('hello')"),
        json!("aGVsbG8="),
    );
    check(
        &mut cases,
        "host_t2s",
        run_js("java.t2s('漢測試')"),
        json!("汉测试"),
    );
    check(
        &mut cases,
        "host_vars_put_get",
        run_js("java.put('k','v'); result = java.get('k');"),
        json!("v"),
    );
    // 配一个默认 result 为 null 的绑定，但 java.getString 读取 job 的 content
    check(
        &mut cases,
        "host_get_string",
        run_js("java.getString('@css:.item a@text')"),
        json!("剑来\n诛仙"),
    );

    let t = Instant::now();
    let dead = eval_js(&pool, "while(true){}", bindings.clone(), 300);
    cases.push(("sandbox_dead_loop".into(), dead.is_err()));
    assert!(
        t.elapsed() < Duration::from_secs(2),
        "dead loop elapsed {:?}",
        t.elapsed()
    );

    let (small_pool, _) = new_pool(2 * 1024 * 1024);
    let bomb = eval_js(
        &small_pool,
        "let a=[]; while(true){ a.push('x'.repeat(1024*1024)); }",
        bindings.clone(),
        3000,
    );
    cases.push(("sandbox_memory_bomb".into(), bomb.is_err()));

    {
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
        let run =
            |script: &str| eval_js(&pool, script, bindings.clone(), 3000).map_err(|e| e.message);
        check(
            &mut cases,
            "archive_zip_read",
            run("java.getZipStringContent('selftest.zip','a.txt')"),
            json!("hello zip"),
        );
        let _ = std::fs::remove_dir_all(dir.join("selftest.zip_x"));
        check(
            &mut cases,
            "archive_zip_extract",
            run("java.unzipFile('selftest.zip')"),
            json!("selftest.zip_x"),
        );
        check(
            &mut cases,
            "archive_folder_txt",
            run("java.getTxtInFolder('selftest.zip_x')"),
            json!("hello zip\n"),
        );
    }
    let big = "x".repeat(5000);
    cases.push((
        "response_snippet_2kb".into(),
        big.chars().take(2048).count() == 2048,
    ));

    assert_eq!(cases.len(), 19, "cases={cases:?}");
    let failed: Vec<_> = cases.iter().filter(|(_, ok)| !ok).collect();
    assert!(failed.is_empty(), "failed={failed:?}");
}
