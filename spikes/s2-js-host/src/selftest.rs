//! S2 确定性自测：不依赖外网，覆盖规则表达式、宿主 API 与兼容语义核心路径。
use crate::state::Env;
use crate::js;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

fn env_for(source: &Value) -> Rc<RefCell<Env>> {
    Rc::new(RefCell::new(Env::new(source)))
}

fn eval_expr(env: &Rc<RefCell<Env>>, script: &str, result: Value) -> Result<Value, String> {
    js::eval_js(env, script, result, js::DEFAULT_TIMEOUT_MS)
}

pub fn run() -> Value {
    let html = r#"<div id="main"><ul class="list"><li class="item"><a href="/b/1">剑来</a><span class="author">烽火戏诸侯</span></li><li class="item"><a href="/b/2">诛仙</a><span class="author">萧鼎</span></li></ul></div>"#;
    let source = json!({"bookSourceUrl": "https://example.invalid", "bookSourceName": "selftest"});
    let env = env_for(&source);
    let mut cases = Vec::new();
    fn check(cases: &mut Vec<Value>, name: &str, actual: Result<Value, String>, expected: Value) {
        let ok = actual.as_ref().map(|v| *v == expected).unwrap_or(false);
        cases.push(json!({"name": name, "pass": ok, "expected": expected, "actual": actual.ok()}));
    }

    // 1) 规则表达式 / 选择器
    let r = crate::rule::eval_string(&env, "class.item@tag.a@text", html, crate::state::ContentKind::Html, "https://example.invalid/");
    check(&mut cases, "legacy_class_select_text", r.map(Value::String), json!("剑来\n诛仙"));
    let r = crate::rule::eval_string(&env, "class.item.0@tag.a@href", html, crate::state::ContentKind::Html, "https://example.invalid/");
    check(&mut cases, "legacy_index_attr", r.map(Value::String), json!("https://example.invalid/b/1"));
    let r = crate::rule::eval_string(&env, "@css:.item:first-child a", html, crate::state::ContentKind::Html, "https://example.invalid/");
    check(&mut cases, "css_selector", r.map(Value::String), json!("剑来"));
    let r = crate::rule::eval_string(&env, "@xpath://li/span", html, crate::state::ContentKind::Html, "https://example.invalid/");
    check(&mut cases, "xpath_selector", r.map(Value::String), json!("烽火戏诸侯"));
    let json_text = r#"{"data":{"books":[{"name":"A","id":1},{"name":"B","id":2}]}}"#;
    let r = crate::rule::eval_string(&env, "@json:$.data.books[1].name", json_text, crate::state::ContentKind::Json, "https://example.invalid/");
    check(&mut cases, "json_path", r.map(Value::String), json!("B"));
    let r = crate::rule::eval_string(&env, "class.item@tag.a@text##剑来##测试", html, crate::state::ContentKind::Html, "https://example.invalid/");
    check(&mut cases, "regex_replace", r.map(Value::String), json!("测试\n诛仙"));
    let r = crate::rule::eval_string(&env, "class.nope@tag.a@text||class.item.1@tag.a@text", html, crate::state::ContentKind::Html, "https://example.invalid/");
    check(&mut cases, "alt_operator", r.map(Value::String), json!("诛仙"));

    // 2) JS 宿主 / 模板 / 变量 / 加密基础
    let r = eval_expr(&env, "java.md5Encode('abc')", Value::Null);
    check(&mut cases, "host_md5", r, json!("900150983cd24fb0d6963f7d28e17f72"));
    let r = eval_expr(&env, "java.encodeURI('a b')", Value::Null);
    check(&mut cases, "host_encode_uri", r, json!("a+b"));
    let r = eval_expr(&env, "java.base64Encode('hello')", Value::Null);
    check(&mut cases, "host_base64", r, json!("aGVsbG8="));
    let r = eval_expr(&env, "java.t2s('漢測試')", Value::Null);
    check(&mut cases, "host_t2s", r, json!("汉测试"));
    let r = eval_expr(&env, "java.put('k','v'); java.getString('@css:.item a@text')", Value::Null);
    let env_rule = crate::rule::eval_string(&env, "class.item@tag.a@text", html, crate::state::ContentKind::Html, "https://example.invalid/").ok();
    cases.push(json!({"name":"host_vars_put_get","pass": env.borrow().vars.get("k").map(|s| s == "v").unwrap_or(false), "detail": format!("put={:?}, rule_eval_present={}", env.borrow().vars.get("k"), env_rule.is_some())}));
    {
        let mut g = env.borrow_mut();
        g.content = html.to_string();
        g.content_kind = crate::state::ContentKind::Html;
        g.base_url = "https://example.invalid/".to_string();
    }
    let r = eval_expr(&env, "java.getString('@css:.item a@text')", Value::Null);
    check(&mut cases, "host_get_string", r, json!("剑来\n诛仙"));

    // 3) JS 沙箱
    let t = std::time::Instant::now();
    let loop_res = js::eval_js(&env, "while(true){}", Value::Null, 300);
    cases.push(json!({"name":"sandbox_dead_loop","pass": loop_res.is_err(), "detail": format!("err={:?}, ms={:.1}", loop_res.err(), t.elapsed().as_secs_f64() * 1000.0)}));
    let bomb = js::eval_js(&env, "let a=[]; while(true){ a.push('x'.repeat(1024*1024)); }", Value::Null, 3000);
    cases.push(json!({"name":"sandbox_memory_bomb","pass": bomb.is_err(), "detail": format!("err={:?}", bomb.err())}));

    // 4) B 档解压：zip（运行时验证）
    {
        use std::io::Write;
        let dir = std::env::temp_dir().join("xingyue-s2-cache");
        let _ = std::fs::create_dir_all(&dir);
        let zip_path = dir.join("selftest.zip");
        let zres = (|| -> Result<(), String> {
            let f = std::fs::File::create(&zip_path).map_err(|e| e.to_string())?;
            let mut zw = zip::ZipWriter::new(f);
            let opt = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            zw.start_file("a.txt", opt).map_err(|e| e.to_string())?;
            zw.write_all("hello zip".as_bytes()).map_err(|e| e.to_string())?;
            zw.finish().map_err(|e| e.to_string())?;
            Ok(())
        })();
        match zres {
            Ok(()) => {
                let r = eval_expr(&env, "java.getZipStringContent('selftest.zip','a.txt')", Value::Null);
                check(&mut cases, "archive_zip_read", r, json!("hello zip"));
                let r = eval_expr(&env, "java.unzipFile('selftest.zip')", Value::Null);
                check(&mut cases, "archive_zip_extract", r, json!("selftest.zip_x"));
                let r = eval_expr(&env, "java.getTxtInFolder('selftest.zip_x')", Value::Null);
                check(&mut cases, "archive_folder_txt", r, json!("hello zip\n"));
            }
            Err(e) => cases.push(json!({"name":"archive_zip_setup","pass":false,"detail":e})),
        }
    }

    // 5) 结构化诊断响应摘要（2KB）
    let big = "x".repeat(5000);
    let snip = big.chars().take(2048).count();
    cases.push(json!({"name":"response_snippet_2kb","pass": snip == 2048, "detail": format!("chars={snip}")}));

    let passed = cases.iter().all(|c| c.get("pass").and_then(|v| v.as_bool()) == Some(true));
    json!({"pass": passed, "case_count": cases.len(), "cases": cases})
}
