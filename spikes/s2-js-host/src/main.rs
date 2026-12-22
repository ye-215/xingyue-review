mod host;
mod t2s_data;
mod html_dom;
mod http;
mod jsonpath;
mod js;
mod rule;
mod state;
mod selftest;

use crate::state::Env;
use regex::Regex;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

struct Args {
    unique: String,
    candidates: String,
    out: String,
    only: Vec<String>,
    key: String,
    fallback_keys: Vec<String>,
    timeout: u64,
    bench: bool,
    selftest: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        unique: "corpus/private/unique.json".to_string(),
        candidates: "docs/compat/corpus/20261222-200/s2-candidates.json".to_string(),
        out: "corpus/reports/s2/run.json".to_string(),
        only: Vec::new(),
        key: "剑来".to_string(),
        fallback_keys: vec![
            "剑来".to_string(),
            "诛仙".to_string(),
            "多情剑客无情剑".to_string(),
            "斗破苍穹".to_string(),
            "凡人修仙传".to_string(),
        ],
        timeout: 20,
        bench: false,
        selftest: false,
    };
    if let Ok(keys) = std::env::var("S2_KEYS") {
        let ks: Vec<String> = keys.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
        if !ks.is_empty() {
            a.key = ks[0].clone();
            a.fallback_keys = ks;
        }
    }
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--unique" if i + 1 < argv.len() => {
                a.unique = argv[i + 1].clone();
                i += 2;
            }
            "--candidates" if i + 1 < argv.len() => {
                a.candidates = argv[i + 1].clone();
                i += 2;
            }
            "--out" if i + 1 < argv.len() => {
                a.out = argv[i + 1].clone();
                i += 2;
            }
            "--only" if i + 1 < argv.len() => {
                a.only = argv[i + 1]
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                i += 2;
            }
            "--key" if i + 1 < argv.len() => {
                a.key = argv[i + 1].clone();
                i += 2;
            }
            "--timeout" if i + 1 < argv.len() => {
                a.timeout = argv[i + 1].parse().unwrap_or(20);
                i += 2;
            }
            "--bench" => {
                a.bench = true;
                i += 1;
            }
            "--selftest" => {
                a.selftest = true;
                i += 1;
            }
            _ => i += 1,
        }
    }
    a
}

fn sfield<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("")
}

fn encode_search_key(key: &str, charset: &str) -> String {
    let bytes: Vec<u8> = match encoding_rs::Encoding::for_label(charset.as_bytes()) {
        Some(enc) if enc != encoding_rs::UTF_8 => {
            let (cow, _, _) = enc.encode(key);
            cow.into_owned()
        }
        _ => key.as_bytes().to_vec(),
    };
    let mut out = String::new();
    for b in bytes {
        let c = b as char;
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '*' {
            out.push(c);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// 解析 `url,{options}`；返回 (url, options JSON 或 Null)。
fn sanitize_json_ws(t: &str) -> String {
    let mut out = String::with_capacity(t.len() + 8);
    let mut in_str = false;
    let mut esc = false;
    for ch in t.chars() {
        if in_str {
            if esc {
                esc = false;
                out.push(ch);
            } else if ch == '\\' {
                esc = true;
                out.push(ch);
            } else if ch == '"' {
                in_str = false;
                out.push(ch);
            } else if ch == '\n' {
                out.push_str("\\n");
            } else if ch == '\r' {
                // drop
            } else if ch == '\t' {
                out.push_str("\\t");
            } else {
                out.push(ch);
            }
        } else {
            if ch == '"' {
                in_str = true;
            }
            out.push(ch);
        }
    }
    out
}

fn split_url_options(raw: &str) -> (String, Value) {
    let s = raw.trim();
    if let Some(pos) = s.rfind(",{") {
        let tail = &s[pos + 1..];
        if let Ok(v) = serde_json::from_str::<Value>(tail) {
            return (s[..pos].trim().to_string(), v);
        }
        let fixed = sanitize_json_ws(tail);
        if let Ok(v) = serde_json::from_str::<Value>(&fixed) {
            return (s[..pos].trim().to_string(), v);
        }
        let fixed2 = fixed.replace('\'', "\"");
        if let Ok(v) = serde_json::from_str::<Value>(&fixed2) {
            return (s[..pos].trim().to_string(), v);
        }
    }
    (s.to_string(), Value::Null)
}

/// 与 Legado 对齐：搜索 URL 里的 `{{key}}` 会做 URL 编码。
fn render_search_template(
    env: &Rc<RefCell<Env>>,
    tpl: &str,
    key_encoded: &str,
    key_raw: &str,
    page: i64,
) -> String {
    let re = Regex::new(r"\{\{([^{}]+)\}\}").unwrap();
    let mut out = String::new();
    let mut last = 0usize;
    for cap in re.captures_iter(tpl) {
        let m = cap.get(0).unwrap();
        out.push_str(&tpl[last..m.start()]);
        let expr = cap.get(1).unwrap().as_str().trim();
        let val = match expr {
            "key" | "searchKey" => key_encoded.to_string(),
            "page" | "searchPage" => page.to_string(),
            other => {
                let expr_js = other
                    .replace("key", &json!(key_raw).to_string())
                    .replace("searchKey", &json!(key_raw).to_string())
                    .replace("page", &page.to_string())
                    .replace("searchPage", &page.to_string());
                let script = format!("(function(){{var v=({expr_js});return (v==null)?'':String(v);}})()");
                match js::eval_js(env, &script, Value::Null, 1000) {
                    Ok(Value::String(s)) => s,
                    Ok(other) => state::value_to_string(&other),
                    Err(_) => String::new(),
                }
            }
        };
        out.push_str(&val);
        last = m.end();
    }
    out.push_str(&tpl[last..]);
    out
}

struct ReqPlan {
    method: String,
    url: String,
    headers: Option<Value>,
    body: Option<Vec<u8>>,
    charset: Option<String>,
    webview: bool,
}

fn plan_url_rule(env: &Rc<RefCell<Env>>, rule: &str, key: &str, page: i64) -> Result<ReqPlan, String> {
    let rule = rule.trim();
    if rule.is_empty() {
        return Err("empty_url_rule".to_string());
    }
    let mut charset_pre: Option<String> = None;
    if let Some(pos) = rule.rfind(",{") {
        if let Ok(v) = serde_json::from_str::<Value>(&rule[pos + 1..]) {
            if let Some(cs) = v.get("charset").and_then(|x| x.as_str()) {
                charset_pre = Some(cs.to_string());
            }
        }
    }
    let key_encoded = encode_search_key(key, charset_pre.as_deref().unwrap_or("utf-8"));
    let raw = if let Some(code) = rule.strip_prefix("@js:") {
        env.borrow_mut().page = page;
        let v = js::eval_js(env, code, Value::String(String::new()), js::DEFAULT_TIMEOUT_MS)?;
        match v {
            Value::String(s) => s,
            Value::Null => String::new(),
            other => state::value_to_string(&other),
        }
    } else if rule.starts_with("<js>") {
        if let Some(end) = rule.find("</js>") {
            let code = &rule[4..end];
            env.borrow_mut().page = page;
            let v = js::eval_js(env, code, Value::String(String::new()), js::DEFAULT_TIMEOUT_MS)?;
            match v {
                Value::String(s) => s,
                Value::Null => String::new(),
                other => state::value_to_string(&other),
            }
        } else {
            rule.to_string()
        }
    } else {
        rule.to_string()
    };
    let raw = if raw.contains("{{") {
        render_search_template(env, &raw, &key_encoded, key, page)
    } else {
        raw
    };
    let (url_raw, options) = split_url_options(&raw);
    if url_raw.trim().is_empty() {
        return Err(format!("url_rule_empty_result: {rule}"));
    }
    let base = env.borrow().base_url.clone();
    let url = http::resolve_url(&base, &url_raw);
    let method = options
        .get("method")
        .and_then(|x| x.as_str())
        .unwrap_or(if options.get("body").is_some() { "POST" } else { "GET" })
        .to_uppercase();
    let charset = options
        .get("charset")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let headers = options.get("headers").cloned();
    let webview = options
        .get("webView")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let body = match options.get("body") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => {
            let rendered = render_search_template(env, s, &key_encoded, key, page);
            let cs = charset.as_deref().unwrap_or("utf-8");
            let bytes = match encoding_rs::Encoding::for_label(cs.as_bytes()) {
                Some(enc) if enc != encoding_rs::UTF_8 => {
                    let (cow, _, _) = enc.encode(&rendered);
                    cow.into_owned()
                }
                _ => rendered.into_bytes(),
            };
            Some(bytes)
        }
        Some(other) => {
            let mut v = other.clone();
            if let Value::Object(map) = &mut v {
                for (_, val) in map.iter_mut() {
                    if let Value::String(s) = val {
                        *s = render_search_template(env, s, &key_encoded, key, page);
                    }
                }
            }
            Some(v.to_string().into_bytes())
        }
    };
    Ok(ReqPlan {
        method,
        url,
        headers,
        body,
        charset,
        webview,
    })
}

fn fetch_plan(
    env: &Rc<RefCell<Env>>,
    plan: &ReqPlan,
    timeout: u64,
) -> Result<http::HttpResponse, String> {
    let mut hdrs = env.borrow().headers.clone();
    if let Some(ref hv) = plan.headers {
        for (k, val) in state::parse_header(Some(hv)) {
            hdrs.retain(|(ek, _)| !ek.eq_ignore_ascii_case(&k));
            hdrs.push((k, val));
        }
    }
    if let Some(ref b) = plan.body {
        let has_ct = hdrs.iter().any(|(k, _)| k.eq_ignore_ascii_case("content-type"));
        if !has_ct {
            if b.first() == Some(&b'{') {
                hdrs.push(("Content-Type".to_string(), "application/json".to_string()));
            } else {
                hdrs.push((
                    "Content-Type".to_string(),
                    "application/x-www-form-urlencoded".to_string(),
                ));
            }
        }
    }
    let spec = http::FetchSpec {
        method: &plan.method,
        url: &plan.url,
        headers: &hdrs,
        body: plan.body.as_deref(),
        charset_hint: plan.charset.as_deref(),
        timeout_secs: timeout,
    };
    http::fetch(&spec)
}

fn set_page_env(env: &Rc<RefCell<Env>>, text: &str, base_url: &str) {
    let mut e = env.borrow_mut();
    e.content = text.to_string();
    e.content_kind = state::detect_kind(text);
    e.base_url = base_url.to_string();
}

fn clean_marker(s: &str) -> String {
    let (u, _) = split_url_options(s);
    u.trim().to_string()
}

fn strip_html(text: &str) -> String {
    let lower = text.to_lowercase();
    if !(lower.contains('<') && lower.contains('>')) {
        return text.trim().to_string();
    }
    let mut s = text.to_string();
    let repls = [
        ("<br>", "\n"),
        ("<br/>", "\n"),
        ("<br />", "\n"),
        ("</p>", "\n"),
        ("</div>", "\n"),
        ("</li>", "\n"),
        ("</h1>", "\n"),
        ("</h2>", "\n"),
        ("</h3>", "\n"),
    ];
    for (a, b) in repls {
        s = s.replace(a, b);
    }
    let re = Regex::new(r"(?s)<script[^>]*>.*?</script>|<style[^>]*>.*?</style>|<[^>]+>").unwrap();
    s = re.replace_all(&s, "").to_string();
    let ents = [
        ("&nbsp;", " "),
        ("&amp;", "&"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&apos;", "'"),
    ];
    for (a, b) in ents {
        s = s.replace(a, b);
    }
    let mut lines: Vec<String> = Vec::new();
    for line in s.lines() {
        let l = line.trim();
        if !l.is_empty() {
            lines.push(l.to_string());
        }
    }
    lines.join("\n")
}

fn maybe_save(id: &str, stage: &str, text: &str) {
    if let Ok(dir) = std::env::var("S2_SAVE_DIR") {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(format!("{dir}/{id}_{stage}.txt"), text);
    }
}

fn eval_field_safe(
    env: &Rc<RefCell<Env>>,
    rule_str: &str,
    item: &rule::Item,
    base: &str,
    warnings: &mut Vec<String>,
) -> String {
    if rule_str.trim().is_empty() {
        return String::new();
    }
    match rule::eval_field(env, rule_str, item, base) {
        Ok(v) => v,
        Err(e) => {
            warnings.push(format!("field_rule_error: {e}"));
            String::new()
        }
    }
}

fn status_bad(s: u16) -> bool {
    s >= 400
}

fn run_source(
    id: &str,
    candidate: &Value,
    source: &Value,
    key: &str,
    keys: &[String],
    timeout: u64,
) -> Value {
    let stratum = sfield(candidate, "stratum").to_string();
    let name = sfield(candidate, "name").to_string();
    let url = sfield(candidate, "url").to_string();
    let mut key_list: Vec<String> = vec![key.to_string()];
    for k in keys {
        if !key_list.contains(k) {
            key_list.push(k.clone());
        }
    }
    let keys: &[String] = &key_list;
    let mut env0 = Env::new(source);
    env0.search_key = keys.first().cloned().unwrap_or_default();
    env0.page = 1;
    env0.js_lib = source.get("jsLib").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let env = Rc::new(RefCell::new(env0));

    let mut warnings: Vec<String> = Vec::new();
    let mut search_snippet = String::new();
    let mut info_snippet = String::new();
    let mut toc_snippet = String::new();
    let mut content_snippet = String::new();

    let t_all = Instant::now();
    let rule_search = source.get("ruleSearch").cloned().unwrap_or(Value::Null);
    let rule_info = source.get("ruleBookInfo").cloned().unwrap_or(Value::Null);
    let rule_toc = source.get("ruleToc").cloned().unwrap_or(Value::Null);
    let rule_content = source.get("ruleContent").cloned().unwrap_or(Value::Null);

    // ---------- 1. 搜索 ----------
    let mut search_res = json!({"ok": false, "error": "not_run"});
    let mut chosen_book: Option<Value> = None;
    let mut found_books: Vec<Value> = Vec::new();
    let mut used_key = keys.first().cloned().unwrap_or_default();
    let t0 = Instant::now();
    let search_url_rule = sfield(source, "searchUrl");
    if search_url_rule.trim().is_empty() {
        search_res = json!({"ok": false, "error": "no_search_url", "elapsed_ms": t0.elapsed().as_millis() as u64});
    } else {
        let mut last_res = json!({"ok": false, "error": "not_run"});
        let mut attempts: Vec<Value> = Vec::new();
        for (ki, key) in keys.iter().enumerate() {
            env.borrow_mut().search_key = key.clone();
            env.borrow_mut().page = 1;
            let ta = Instant::now();
            let mut attempt_res: Value;
            match plan_url_rule(&env, search_url_rule, key, 1) {
                Err(e) => {
                    attempt_res = json!({"ok": false, "error": e, "key": key, "elapsed_ms": ta.elapsed().as_millis() as u64});
                }
                Ok(plan) => {
                    if plan.webview {
                        warnings.push("searchUrl 声明 webView:true（Legado 会走 WebView；本 harness 仅尝试普通 HTTP）".to_string());
                    }
                    match fetch_plan(&env, &plan, timeout) {
                        Err(e) => {
                            attempt_res = json!({"ok": false, "error": e, "url": plan.url, "key": key, "elapsed_ms": ta.elapsed().as_millis() as u64});
                            // 网络错误：不再尝试其它关键词
                            attempts.push(attempt_res.clone());
                            last_res = attempt_res;
                            break;
                        }
                        Ok(resp) => {
                            let status = resp.status;
                            maybe_save(id, &format!("search_{}", ki), &resp.text);
                            search_snippet = response_snippet(&resp.text);
                            set_page_env(&env, &resp.text, &resp.final_url);
                            let book_list_rule = sfield(&rule_search, "bookList");
                            let mut books: Vec<Value> = Vec::new();
                            let mut err_msg: Option<String> = None;
                            if status >= 400 {
                                err_msg = Some(format!("http_status_{status}"));
                            }
                            let list_res = if book_list_rule.trim().is_empty() {
                                Err("no_bookList_rule".to_string())
                            } else {
                                let kind = env.borrow().content_kind;
                                let content = env.borrow().content.clone();
                                rule::eval_list(&env, book_list_rule, &content, kind, &resp.final_url)
                            };
                            match list_res {
                                Err(e) => {
                                    err_msg = Some(err_msg.map(|m| format!("{m}; {e}")).unwrap_or(e));
                                }
                                Ok(items) => {
                                    for it in items.iter().take(12) {
                                        let bname = eval_field_safe(&env, sfield(&rule_search, "name"), it, &resp.final_url, &mut warnings);
                                        let bauthor = eval_field_safe(&env, sfield(&rule_search, "author"), it, &resp.final_url, &mut warnings);
                                        let burl_raw = eval_field_safe(&env, sfield(&rule_search, "bookUrl"), it, &resp.final_url, &mut warnings);
                                        let bkind = eval_field_safe(&env, sfield(&rule_search, "kind"), it, &resp.final_url, &mut warnings);
                                        let blast = eval_field_safe(&env, sfield(&rule_search, "lastChapter"), it, &resp.final_url, &mut warnings);
                                        let burl_base = clean_marker(&burl_raw);
                                        if burl_base.is_empty() {
                                            continue;
                                        }
                                        let burl = http::resolve_url(&resp.final_url, &burl_base);
                                        books.push(json!({
                                            "name": bname.trim(),
                                            "author": bauthor.trim(),
                                            "bookUrl": burl,
                                            "kind": bkind.trim(),
                                            "lastChapter": blast.trim(),
                                        }));
                                    }
                                    if books.is_empty() && err_msg.is_none() {
                                        err_msg = Some(format!(
                                            "no_books_parsed (status={status}, bytes={}, kind={:?}, bookList={})",
                                            resp.bytes,
                                            env.borrow().content_kind,
                                            book_list_rule
                                        ));
                                    }
                                }
                            }
                            let ok = !books.is_empty()
                                && books[0]
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .map(|s| !s.is_empty())
                                    .unwrap_or(false);
                            if ok {
                                chosen_book = Some(books[0].clone());
                                found_books = books.clone();
                            }
                            attempt_res = json!({
                                "ok": ok,
                                "key": key,
                                "elapsed_ms": ta.elapsed().as_millis() as u64,
                                "status": status,
                                "bytes": resp.bytes,
                                "final_url": resp.final_url,
                                "charset": resp.charset,
                                "books_count": books.len(),
                                "books_sample": books.iter().take(5).cloned().collect::<Vec<_>>(),
                                "error": if ok { Value::Null } else { json!(err_msg.unwrap_or_else(|| "no_books_parsed".into())) },
                            });
                            if ok {
                                used_key = key.clone();
                                attempts.push(attempt_res.clone());
                                last_res = attempt_res;
                                break;
                            }
                        }
                    }
                }
            }
            // 关键词未命中：记录并尝试下一个候选词（最多 keys.len() 次）
            let err_s = attempt_res.get("error").and_then(|v| v.as_str()).unwrap_or("").to_string();
            attempts.push(attempt_res.clone());
            last_res = attempt_res;
            // 站点限流/拒绝/明确 404：不再换词重试，避免加剧封禁
            if err_s.contains("http_status_429")
                || err_s.contains("http_status_403")
                || err_s.contains("http_status_404")
            {
                break;
            }
            let _ = ki;
            if std::env::var("S2_FAST").map(|v| v == "1").unwrap_or(false) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        // 关键词均未命中且书源有 exploreUrl：用发现页首条回退（记录 via=explore_fallback）
        let mut explore_via = false;
        if chosen_book.is_none() {
            let explore_rule = sfield(source, "exploreUrl");
            if !explore_rule.trim().is_empty() {
                let url_part = if explore_rule.trim().starts_with('[') {
                    // JSON 数组格式：取首个有 url 的条目
                    serde_json::from_str::<Value>(explore_rule.trim())
                        .ok()
                        .and_then(|v| {
                            v.as_array().and_then(|arr| {
                                arr.iter()
                                    .filter_map(|x| x.get("url").and_then(|u| u.as_str()))
                                    .find(|u| !u.trim().is_empty())
                                    .map(|s| s.to_string())
                            })
                        })
                        .unwrap_or_default()
                } else {
                    let first_line = explore_rule
                        .lines()
                        .map(|l| l.trim())
                        .find(|l| !l.is_empty())
                        .unwrap_or("");
                    first_line.rsplit("::").next().unwrap_or("").trim().to_string()
                };
                if !url_part.is_empty() {
                    let tu = url_part.replace("{{page}}", "1");
                    let base_src = env.borrow().source_url.clone();
                    let ex_url = http::resolve_url(&base_src, &tu);
                    let ex_plan = ReqPlan {
                        method: "GET".into(),
                        url: ex_url.clone(),
                        headers: None,
                        body: None,
                        charset: None,
                        webview: false,
                    };
                    match fetch_plan(&env, &ex_plan, timeout) {
                        Ok(resp) => {
                            maybe_save(id, "explore", &resp.text);
                            set_page_env(&env, &resp.text, &resp.final_url);
                            let book_list_rule = sfield(&rule_search, "bookList");
                            let kind = env.borrow().content_kind;
                            let content = env.borrow().content.clone();
                            match rule::eval_list(&env, book_list_rule, &content, kind, &resp.final_url) {
                                Ok(items) => {
                                    let mut books: Vec<Value> = Vec::new();
                                    for it in items.iter().take(12) {
                                        let bname = eval_field_safe(&env, sfield(&rule_search, "name"), it, &resp.final_url, &mut warnings);
                                        let bauthor = eval_field_safe(&env, sfield(&rule_search, "author"), it, &resp.final_url, &mut warnings);
                                        let burl_raw = eval_field_safe(&env, sfield(&rule_search, "bookUrl"), it, &resp.final_url, &mut warnings);
                                        let bkind = eval_field_safe(&env, sfield(&rule_search, "kind"), it, &resp.final_url, &mut warnings);
                                        let blast = eval_field_safe(&env, sfield(&rule_search, "lastChapter"), it, &resp.final_url, &mut warnings);
                                        let burl_base = clean_marker(&burl_raw);
                                        if burl_base.is_empty() {
                                            continue;
                                        }
                                        let burl = http::resolve_url(&resp.final_url, &burl_base);
                                        books.push(json!({
                                            "name": bname.trim(),
                                            "author": bauthor.trim(),
                                            "bookUrl": burl,
                                            "kind": bkind.trim(),
                                            "lastChapter": blast.trim(),
                                        }));
                                    }
                                    let ok = !books.is_empty()
                                        && books[0].get("name").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
                                    if ok {
                                        chosen_book = Some(books[0].clone());
                                        found_books = books.clone();
                                        explore_via = true;
                                        search_res = json!({
                                            "ok": true,
                                            "via": "explore_fallback",
                                            "key": Value::Null,
                                            "elapsed_ms": t0.elapsed().as_millis() as u64,
                                            "status": resp.status,
                                            "bytes": resp.bytes,
                                            "final_url": resp.final_url,
                                            "charset": resp.charset,
                                            "books_count": books.len(),
                                            "books_sample": books.iter().take(5).cloned().collect::<Vec<_>>(),
                                            "error": Value::Null,
                                            "note": "搜索接口被站点拦截/改版，按 exploreUrl 首条回退取得书籍",
                                        });
                                    } else {
                                        warnings.push(format!("explore_fallback_no_books: url={} status={}", resp.final_url, resp.status));
                                    }
                                }
                                Err(e) => warnings.push(format!("explore_fallback_list_error: {e}")),
                            }
                        }
                        Err(e) => warnings.push(format!("explore_fallback_http_error: {e}")),
                    }
                }
            }
        }
        // 汇总：首个成功结果或最后一次尝试 + attempts 记录
        let mut sr = last_res;
        if let Some(obj) = sr.as_object_mut() {
            obj.insert("attempts".to_string(), json!(attempts.iter().map(|a| json!({
                "key": a.get("key"), "ok": a.get("ok"), "status": a.get("status"),
                "books_count": a.get("books_count"), "error": a.get("error"),
            })).collect::<Vec<_>>()));
            obj.insert("elapsed_ms".to_string(), json!(t0.elapsed().as_millis() as u64));
        }
        sr.as_object_mut().map(|o| o.remove("books_sample"));
        // 若成功结果在较早 attempt，books_sample 取成功那次
        for a in attempts.iter().rev() {
            if a.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                let sample = a.get("books_sample").cloned().unwrap_or(Value::Null);
                if let Some(o) = sr.as_object_mut() {
                    o.insert("books_sample".to_string(), sample);
                }
                break;
            }
        }
        if !explore_via {
            // 若成功结果在较早 attempt，books_sample 取成功那次
            let mut sample_ok: Option<Value> = None;
            for a in attempts.iter().rev() {
                if a.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                    sample_ok = a.get("books_sample").cloned();
                    if let Some(k) = a.get("key") {
                        used_key = k.as_str().unwrap_or_default().to_string();
                    }
                    break;
                }
            }
            if let Some(o) = sr.as_object_mut() {
                o.insert("books_sample".to_string(), sample_ok.unwrap_or(Value::Null));
            }
            search_res = sr;
        }
    }
    env.borrow_mut().search_key = used_key.clone();

    // ---------- 2. 详情 ----------
    let mut info_res = json!({"ok": false, "error": "skipped_search_failed"});
    let mut toc_res = json!({"ok": false, "error": "skipped_info_failed"});
    let mut toc_url: Option<String> = None;
    let mut book_name = String::new();
    let mut cached_page: Option<(String, String)> = None;
    let mut chapters: Vec<Value> = Vec::new();
    let mut book_used: Option<Value> = None;
    let mut book_errors: Vec<Value> = Vec::new();
    for book_try in found_books.iter().take(3) {
        info_res = json!({"ok": false, "error": "not_run"});
        toc_res = json!({"ok": false, "error": "skipped_info_failed"});
        toc_url = None;
        chapters.clear();
        cached_page = None;
        book_name = book_try.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        {
            let mut e = env.borrow_mut();
            e.book = book_try.clone();
        }
    {
        let book = book_try.clone();
        let t0 = Instant::now();
        book_name = book.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let burl = book.get("bookUrl").and_then(|v| v.as_str()).unwrap_or("").to_string();
        {
            let mut e = env.borrow_mut();
            e.book = book.clone();
        }
        let hdrs = env.borrow().headers.clone();
        let spec = http::FetchSpec {
            method: "GET",
            url: &burl,
            headers: &hdrs,
            body: None,
            charset_hint: None,
            timeout_secs: timeout,
        };
        match http::fetch(&spec) {
            Err(e) => {
                info_res = json!({"ok": false, "error": e, "url": burl, "elapsed_ms": t0.elapsed().as_millis() as u64});
            }
            Ok(resp) => {
                maybe_save(id, "info", &resp.text);
                info_snippet = response_snippet(&resp.text);
                set_page_env(&env, &resp.text, &resp.final_url);
                cached_page = Some((resp.final_url.clone(), resp.text.clone()));
                let init_rule = sfield(&rule_info, "init");
                if !init_rule.trim().is_empty() {
                    let kind = env.borrow().content_kind;
                    let content = env.borrow().content.clone();
                    match rule::eval_string(&env, init_rule, &content, kind, &resp.final_url) {
                        Ok(v) if !v.trim().is_empty() => {
                            set_page_env(&env, &v, &resp.final_url);
                        }
                        Ok(_) => {}
                        Err(e) => warnings.push(format!("info_init_error: {e}")),
                    }
                }
                let (content, kind, base) = {
                    let g = env.borrow();
                    (g.content.clone(), g.content_kind, g.base_url.clone())
                };
                let iname = {
                    let r = sfield(&rule_info, "name");
                    if r.trim().is_empty() {
                        String::new()
                    } else {
                        rule::eval_string(&env, r, &content, kind, &base).unwrap_or_default()
                    }
                };
                let iauthor = {
                    let r = sfield(&rule_info, "author");
                    if r.trim().is_empty() {
                        String::new()
                    } else {
                        rule::eval_string(&env, r, &content, kind, &base).unwrap_or_default()
                    }
                };
                let toc_rule = sfield(&rule_info, "tocUrl");
                let mut toc_raw = if toc_rule.trim().is_empty() {
                    String::new()
                } else {
                    match rule::eval_string(&env, toc_rule, &content, kind, &base) {
                        Ok(v) => v,
                        Err(e) => {
                            warnings.push(format!("info_tocUrl_error: {e}"));
                            String::new()
                        }
                    }
                };
                if iname.trim().is_empty() && iauthor.trim().is_empty() && toc_raw.trim().is_empty() && status_bad(resp.status) {
                    info_res = json!({"ok": false, "error": format!("http_status_{}", resp.status), "url": resp.final_url, "elapsed_ms": t0.elapsed().as_millis() as u64});
                } else {
                    let final_name = if iname.trim().is_empty() { book_name.clone() } else { iname.trim().to_string() };
                    if !final_name.is_empty() {
                        book_name = final_name.clone();
                    }
                    toc_raw = clean_marker(&toc_raw);
                    // URL 字段只取首个非空行（多元素命中时 getString 会用换行拼接）
                    if toc_raw.contains('\n') {
                        toc_raw = toc_raw
                            .lines()
                            .map(|l| l.trim())
                            .find(|l| !l.is_empty())
                            .unwrap_or("")
                            .to_string();
                    }
                    let tu = if toc_raw.is_empty() {
                        resp.final_url.clone()
                    } else {
                        http::resolve_url(&resp.final_url, &toc_raw)
                    };
                    toc_url = Some(tu.clone());
                    info_res = json!({
                        "ok": true,
                        "elapsed_ms": t0.elapsed().as_millis() as u64,
                        "status": resp.status,
                        "name": final_name,
                        "author": iauthor.trim(),
                        "tocUrl": tu,
                        "init_applied": !init_rule.trim().is_empty(),
                    });
                }
            }
        }
    }

    // ---------- 3. 目录 ----------
    if let Some(ref tu) = toc_url {
        let t0 = Instant::now();
        let (page_text, page_url, status) = if let Some((cu, ct)) = cached_page.clone() {
            if &cu == tu {
                (Ok(ct), cu, 200u16)
            } else {
                let hdrs = env.borrow().headers.clone();
                let spec = http::FetchSpec {
                    method: "GET",
                    url: tu,
                    headers: &hdrs,
                    body: None,
                    charset_hint: None,
                    timeout_secs: timeout,
                };
                match http::fetch(&spec) {
                    Ok(r) => (Ok(r.text.clone()), r.final_url.clone(), r.status),
                    Err(e) => (Err(e), tu.clone(), 0),
                }
            }
        } else {
            (Err("no_cached_page".to_string()), tu.clone(), 0)
        };
        match page_text {
            Err(e) => {
                toc_res = json!({"ok": false, "error": e, "url": tu, "elapsed_ms": t0.elapsed().as_millis() as u64});
            }
            Ok(text) => {
                maybe_save(id, "toc", &text);
                toc_snippet = response_snippet(&text);
                set_page_env(&env, &text, &page_url);
                let list_rule = sfield(&rule_toc, "chapterList");
                let kind = env.borrow().content_kind;
                let list_res = if list_rule.trim().is_empty() {
                    Err("no_chapterList_rule".to_string())
                } else {
                    rule::eval_list(&env, list_rule, &text, kind, &page_url)
                };
                match list_res {
                    Err(e) => {
                        toc_res = json!({"ok": false, "error": e, "url": tu, "status": status, "elapsed_ms": t0.elapsed().as_millis() as u64});
                    }
                    Ok(items) => {
                        let total = items.len();
                        for (idx, it) in items.iter().take(40).enumerate() {
                            let cname = eval_field_safe(&env, sfield(&rule_toc, "chapterName"), it, &page_url, &mut warnings);
                            let curl_raw = eval_field_safe(&env, sfield(&rule_toc, "chapterUrl"), it, &page_url, &mut warnings);
                            let (curl_base, curl_opts) = split_url_options(&curl_raw);
                            let curl_base = curl_base.trim().to_string();
                            if curl_base.is_empty() {
                                continue;
                            }
                            let curl = http::resolve_url(&page_url, &curl_base);
                            chapters.push(json!({"index": idx, "name": cname.trim(), "url": curl, "options": curl_opts}));
                        }
                        let ok = !chapters.is_empty();
                        toc_res = json!({
                            "ok": ok,
                            "elapsed_ms": t0.elapsed().as_millis() as u64,
                            "status": status,
                            "url": tu,
                            "chapters_total": total,
                            "chapters_count": chapters.len(),
                            "chapters_first": chapters.iter().take(3).cloned().collect::<Vec<_>>(),
                            "error": if ok { Value::Null } else { json!(format!("no_chapters_parsed (total_items={total}, status={status})")) },
                        });
                    }
                }
            }
        }
    }

        if toc_res.get("ok").and_then(|v| v.as_bool()) == Some(true) && !chapters.is_empty() {
            book_used = Some(book_try.clone());
            break;
        }
        book_errors.push(json!({
            "bookUrl": book_try.get("bookUrl"),
            "info_error": info_res.get("error"),
            "toc_error": toc_res.get("error"),
            "toc_status": toc_res.get("status"),
        }));
    }
    if !book_errors.is_empty() {
        if let Some(o) = info_res.as_object_mut() {
            o.insert("book_attempts".to_string(), json!(book_errors));
        }
    }
    let _ = &book_used;

    // ---------- 4. 正文 ----------
    let mut content_res = json!({"ok": false, "error": "skipped_toc_failed"});
    if let Some(ch) = chapters.first().cloned() {
        let t0 = Instant::now();
        let curl = ch.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        {
            let mut e = env.borrow_mut();
            e.chapter = ch.clone();
        }
        let copts = ch.get("options").cloned().unwrap_or(Value::Null);
        let cmethod = copts
            .get("method")
            .and_then(|x| x.as_str())
            .unwrap_or(if copts.get("body").is_some() { "POST" } else { "GET" })
            .to_uppercase();
        let cbody: Option<Vec<u8>> = match copts.get("body") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.as_bytes().to_vec()),
            Some(other) => Some(other.to_string().into_bytes()),
        };
        let ccharset = copts.get("charset").and_then(|x| x.as_str()).map(|s| s.to_string());
        if copts.get("webView").and_then(|x| x.as_bool()).unwrap_or(false) {
            warnings.push(format!("chapterUrl 声明 webView:true（{}），本 harness 仅尝试普通 HTTP", curl));
        }
        let cplan = ReqPlan {
            method: cmethod,
            url: curl.clone(),
            headers: copts.get("headers").cloned().filter(|v| !v.is_null()),
            body: cbody,
            charset: ccharset,
            webview: false,
        };
        match fetch_plan(&env, &cplan, timeout) {
            Err(e) => {
                content_res = json!({"ok": false, "error": e, "url": curl, "elapsed_ms": t0.elapsed().as_millis() as u64});
            }
            Ok(resp) => {
                maybe_save(id, "content", &resp.text);
                content_snippet = response_snippet(&resp.text);
                set_page_env(&env, &resp.text, &resp.final_url);
                let rule_str = sfield(&rule_content, "content");
                let kind = env.borrow().content_kind;
                let eval_res = if rule_str.trim().is_empty() {
                    Err("no_content_rule".to_string())
                } else {
                    rule::eval_string(&env, rule_str, &resp.text, kind, &resp.final_url)
                };
                match eval_res {
                    Err(e) => {
                        content_res = json!({"ok": false, "error": e, "url": resp.final_url, "status": resp.status, "elapsed_ms": t0.elapsed().as_millis() as u64});
                    }
                    Ok(raw) => {
                        let text = strip_html(&raw);
                        let total_chars = text.chars().filter(|c| !c.is_whitespace()).count();
                        let paras: Vec<String> = text
                            .lines()
                            .map(|l| l.trim().to_string())
                            .filter(|l| !l.is_empty())
                            .collect();
                        let ok = total_chars >= 50;
                        content_res = json!({
                            "ok": ok,
                            "elapsed_ms": t0.elapsed().as_millis() as u64,
                            "status": resp.status,
                            "url": resp.final_url,
                            "chars": total_chars,
                            "paragraphs": paras.len(),
                            "first3": paras.iter().take(3).map(|p| p.chars().take(160).collect::<String>()).collect::<Vec<_>>(),
                            "error": if ok { Value::Null } else { json!(format!("content_too_short (chars={total_chars}, status={}, raw_len={})", resp.status, raw.chars().count())) },
                        });
                    }
                }
            }
        }
    }

    // S2-E：失败阶段附带原始响应前 2KB 摘要（无响应则不加）
    for (stage, snippet) in [
        (&mut search_res, &search_snippet),
        (&mut info_res, &info_snippet),
        (&mut toc_res, &toc_snippet),
        (&mut content_res, &content_snippet),
    ] {
        if stage.get("ok").and_then(|v| v.as_bool()) != Some(true) && !snippet.is_empty() {
            if let Some(o) = stage.as_object_mut() {
                o.insert("response_snippet".to_string(), json!(snippet));
            }
        }
    }

    let ok_count = [&search_res, &info_res, &toc_res, &content_res]
        .iter()
        .filter(|s| s.get("ok").and_then(|v| v.as_bool()).unwrap_or(false))
        .count();
    let outcome = if ok_count == 4 {
        "PASS"
    } else if ok_count >= 2 {
        "PARTIAL"
    } else {
        "FAIL"
    };
    let (missing, logs, webview_calls) = {
        let g = env.borrow();
        let mut m = g.missing.clone();
        m.sort();
        (m, g.logs.iter().take(20).cloned().collect::<Vec<_>>(), g.webview_calls.clone())
    };
    let mut w2: Vec<String> = Vec::new();
    for w in warnings {
        if !w2.contains(&w) {
            w2.push(w);
        }
    }
    json!({
        "id": id,
        "name": name,
        "stratum": stratum,
        "url": url,
        "outcome": outcome,
        "stages_ok": ok_count,
        "search_key_used": used_key,
        "elapsed_ms": t_all.elapsed().as_millis() as u64,
        "search": search_res,
        "info": info_res,
        "toc": toc_res,
        "content": content_res,
        "missing_apis": missing,
        "webview_calls": webview_calls,
        "logs": logs,
        "warnings": w2,
    })
}

fn response_snippet(s: &str) -> String {
    s.chars().take(2048).collect()
}

fn rss_kb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if line.starts_with("VmRSS:") {
            return line.split_whitespace().nth(1).and_then(|v| v.parse().ok());
        }
    }
    None
}

fn pct(v: &mut Vec<f64>, q: f64) -> f64 {
    if v.is_empty() { return 0.0; }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((v.len() as f64 - 1.0) * q).round() as usize;
    v[idx.min(v.len() - 1)]
}

fn spawn_local_http(n: usize) -> (String, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind local stub");
    let addr = listener.local_addr().expect("local addr");
    let handle = std::thread::spawn(move || {
        for _ in 0..n {
            if let Ok((mut stream, _)) = listener.accept() {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(500)));
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
                let _ = stream.flush();
            }
        }
    });
    (format!("http://{addr}/"), handle)
}

fn run_ajax_bench(env: &Rc<RefCell<Env>>, n: usize) -> Value {
    // JS 侧 java.ajax + 本机 stub HTTP（不含外网波动）
    let (url, handle) = spawn_local_http(n);
    let mut js_ms = Vec::new();
    for _ in 0..n {
        let script = format!("java.ajax('{url}')");
        let t = Instant::now();
        let r = js::eval_js(env, &script, Value::Null, js::DEFAULT_TIMEOUT_MS);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if r.is_ok() { js_ms.push(ms); }
    }
    let _ = handle.join();

    // Rust/ureq 直连同一类本机 stub，作为网络与 TLS 之外的基线
    let (url2, handle2) = spawn_local_http(n);
    let mut raw_ms = Vec::new();
    for _ in 0..n {
        let t = Instant::now();
        if ureq::get(&url2).call().is_ok() {
            raw_ms.push(t.elapsed().as_secs_f64() * 1000.0);
        }
    }
    let _ = handle2.join();
    let js_p50 = pct(&mut js_ms, 0.50);
    let js_p90 = pct(&mut js_ms, 0.90);
    let raw_p50 = pct(&mut raw_ms, 0.50);
    let raw_p90 = pct(&mut raw_ms, 0.90);
    json!({
        "n": n,
        "stub_total_ms": {"p50": js_p50, "p90": js_p90, "ok": js_ms.len()},
        "rust_http_baseline_ms": {"p50": raw_p50, "p90": raw_p90, "ok": raw_ms.len()},
        "host_overhead_ms": {"p50": (js_p50 - raw_p50).max(0.0), "p90": (js_p90 - raw_p90).max(0.0)},
        "threshold_ms": 10.0,
        "pass": !js_ms.is_empty() && (js_p90 - raw_p90).max(0.0) <= 10.0,
    })
}

fn run_bench() -> Value {
    let dummy_source = json!({"bookSourceUrl": "https://example.invalid", "bookSourceName": "bench"});
    let env = Rc::new(RefCell::new(Env::new(&dummy_source)));

    let n = 30;
    let mut times: Vec<f64> = Vec::new();
    for _ in 0..n {
        let t = Instant::now();
        let r = js::eval_js(&env, "1 + 1", Value::Null, js::DEFAULT_TIMEOUT_MS);
        if r.is_ok() {
            times.push(t.elapsed().as_secs_f64() * 1000.0);
        }
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p50 = times.get(times.len() / 2).copied().unwrap_or(0.0);
    let p90 = times
        .get(((times.len() as f64) * 0.9) as usize)
        .copied()
        .unwrap_or(0.0);
    let max = times.last().copied().unwrap_or(0.0);

    let t = Instant::now();
    let loop_res = js::eval_js(&env, "while(true){}", Value::Null, 3000);
    let loop_ms = t.elapsed().as_secs_f64() * 1000.0;
    let loop_interrupted = loop_res.is_err();

    let t = Instant::now();
    let bomb_res = js::eval_js(
        &env,
        "let a = []; while(true) { a.push('x'.repeat(1024 * 1024)); }",
        Value::Null,
        3000,
    );
    let bomb_ms = t.elapsed().as_secs_f64() * 1000.0;
    let bomb_rejected = bomb_res.is_err();
    let alive = js::eval_js(&env, "1 + 1", Value::Null, js::DEFAULT_TIMEOUT_MS)
        .map(|v| v == json!(2))
        .unwrap_or(false);

    let cancel = match js::cancel_probe(100, 3000) {
        Ok((msg, ms)) => json!({"measured": true, "interrupted": true, "latency_ms": ms, "error": msg, "threshold_ms": 200.0, "pass": ms <= 200.0}),
        Err(e) => json!({"measured": false, "pass": false, "error": e}),
    };

    // RSS：预热后测 20 次空脚本执行的前后 VmRSS
    for _ in 0..3 { let _ = js::eval_js(&env, "1 + 1", Value::Null, js::DEFAULT_TIMEOUT_MS); }
    let before = rss_kb();
    let mut rss_series = Vec::new();
    for i in 0..20 {
        let _ = js::eval_js(&env, "1 + 1", Value::Null, js::DEFAULT_TIMEOUT_MS);
        if i == 9 || i == 19 {
            if let Some(v) = rss_kb() { rss_series.push(v); }
        }
    }
    let after = rss_kb();
    let growth_kb = match (before, after) { (Some(b), Some(a)) => Some(a as i64 - b as i64), _ => None };
    let growth_pct = match (before, after) {
        (Some(b), Some(a)) if b > 0 => Some(((a as f64 - b as f64) / b as f64 * 100.0 * 100.0).round() / 100.0),
        _ => None,
    };
    let rss_pass = growth_pct.map(|p| p <= 10.0).unwrap_or(false);

    let ajax = run_ajax_bench(&env, 30);

    json!({
        "empty_script_ms": {"n": times.len(), "p50": p50, "p90": p90, "max": max},
        "dead_loop": {"interrupted": loop_interrupted, "elapsed_ms": loop_ms, "error": loop_res.err(), "pass": loop_interrupted && loop_ms <= 5000.0},
        "memory_bomb": {"rejected": bomb_rejected, "elapsed_ms": bomb_ms, "error": bomb_res.err(), "host_alive_after": alive, "pass": bomb_rejected && alive},
        "cancel_200ms": cancel,
        "rss_20_runs": {
            "measured": before.is_some() && after.is_some(),
            "before_kb": before, "after_kb": after, "series_kb": rss_series,
            "growth_kb": growth_kb, "growth_pct": growth_pct,
            "threshold_pct": 10.0, "pass": rss_pass,
            "note": "Linux VmRSS 采样（≈进程驻留内存）；真机 PSS 由 Android 验收包另行采集"
        },
        "ajax_host": ajax,
    })
}

fn main() {
    let args = parse_args();
    if args.selftest {
        let r = selftest::run();
        println!("{}", serde_json::to_string_pretty(&r).unwrap());
        if r.get("pass").and_then(|v| v.as_bool()) != Some(true) { std::process::exit(1); }
        return;
    }
    let unique_text = match std::fs::read_to_string(&args.unique) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("fatal: cannot read unique.json {}: {e}", args.unique);
            std::process::exit(2);
        }
    };
    let unique: Vec<Value> = match serde_json::from_str(&unique_text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("fatal: parse unique.json: {e}");
            std::process::exit(2);
        }
    };
    let mut by_url: HashMap<String, Value> = HashMap::new();
    for s in unique {
        if let Some(u) = s.get("bookSourceUrl").and_then(|v| v.as_str()) {
            by_url.entry(u.trim().to_string()).or_insert(s);
        }
    }
    let cand_text = std::fs::read_to_string(&args.candidates).expect("read candidates");
    let cand: Value = serde_json::from_str(&cand_text).expect("parse candidates");
    let primary = cand
        .get("primary")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let selected: Vec<Value> = primary
        .into_iter()
        .filter(|c| {
            let id = sfield(c, "id");
            args.only.is_empty() || args.only.iter().any(|x| x == id)
        })
        .collect();

    eprintln!("[s2] sources to run: {}", selected.len());
    let mut results: Vec<Value> = Vec::new();
    for (i, c) in selected.iter().enumerate() {
        let id = sfield(c, "id").to_string();
        let url = sfield(c, "url").trim().to_string();
        let name = sfield(c, "name");
        match by_url.get(&url) {
            None => {
                eprintln!("[{}/{}] {} {} MISSING_RAW_SOURCE", i + 1, selected.len(), id, name);
                results.push(json!({
                    "id": id, "name": name, "stratum": sfield(c, "stratum"), "url": url,
                    "outcome": "FAIL", "stages_ok": 0,
                    "search": {"ok": false, "error": "source_not_found_in_unique_json"},
                    "info": {"ok": false, "error": "skipped"},
                    "toc": {"ok": false, "error": "skipped"},
                    "content": {"ok": false, "error": "skipped"},
                    "missing_apis": [], "warnings": [], "logs": []
                }));
            }
            Some(src) => {
                let r = run_source(&id, c, src, &args.key, &args.fallback_keys, args.timeout);
                eprintln!(
                    "[{}/{}] {} {} [{}] -> {} ({}/4, {}ms) missing={:?}",
                    i + 1,
                    selected.len(),
                    id,
                    name,
                    sfield(c, "stratum"),
                    r.get("outcome").and_then(|v| v.as_str()).unwrap_or("?"),
                    r.get("stages_ok").and_then(|v| v.as_u64()).unwrap_or(0),
                    r.get("elapsed_ms").and_then(|v| v.as_u64()).unwrap_or(0),
                    r.get("missing_apis")
                );
                results.push(r);
            }
        }
    }

    let bench = if args.bench { Some(run_bench()) } else { None };
    let pass = results
        .iter()
        .filter(|r| r.get("outcome").and_then(|v| v.as_str()) == Some("PASS"))
        .count();
    let partial = results
        .iter()
        .filter(|r| r.get("outcome").and_then(|v| v.as_str()) == Some("PARTIAL"))
        .count();
    let fail = results
        .iter()
        .filter(|r| r.get("outcome").and_then(|v| v.as_str()) == Some("FAIL"))
        .count();
    let out = json!({
        "meta": {
            "generated_at": chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            "tool": "xingyue s2-js-host",
            "search_key": args.key,
            "fallback_keys": args.fallback_keys,
            "timeout_secs": args.timeout,
            "js_engine": "rquickjs 0.9 (QuickJS)",
            "js_memory_limit_bytes": js::MEMORY_LIMIT_BYTES,
            "js_timeout_ms": js::DEFAULT_TIMEOUT_MS,
            "note": "本工具为 XingYue S2 最小 JS 宿主，不是原版 Legado 运行时；PASS/失败归因均基于本 harness 实际结果。",
            "summary": {"total": results.len(), "pass": pass, "partial": partial, "fail": fail},
            "bench": bench,
        },
        "results": results,
    });
    if let Some(parent) = std::path::Path::new(&args.out).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&args.out, serde_json::to_string_pretty(&out).unwrap()).expect("write out");
    eprintln!("[s2] wrote {} ({} results)", args.out, results.len());
}