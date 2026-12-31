//! E3 Host 适配回归（E4 已切到 `xy-reader-net`）：RuleBridge、共享内存 Cookie、NetHttpFetcher 的 Challenge/单次请求/取消映射。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use xy_reader_app::engine_adapters::{HostRuleBridge, NetHttpFetcher, SharedCookieStore};
use xy_reader_model::ports::{
    CookieStore, HttpFailureKind, HttpFetcher, JsHttpRequest, RuleBridge, RuleContentKind,
    RuleEvalRequest,
};
use xy_reader_model::{RuleStage, SourceCancel};
use xy_reader_net::{NetClient, NetConfig};

fn req(rule: &str) -> RuleEvalRequest {
    RuleEvalRequest {
        rule: rule.to_string(),
        content: "<div class='x'><a href='/a'>A</a><a href='/b'>B</a></div>".into(),
        kind: RuleContentKind::Html,
        base_url: "https://example.test/list/".into(),
        stage: RuleStage::Toc,
        field: "list".into(),
        source: serde_json::json!({"bookSourceUrl": "https://example.test"}),
        source_url: "https://example.test".into(),
        source_name: "t".into(),
        headers: serde_json::json!({}),
        book: serde_json::json!({}),
        chapter: serde_json::json!({}),
        search_key: String::new(),
        page: 1,
        js_lib: String::new(),
        vars: Default::default(),
    }
}

#[test]
fn host_rule_bridge_eval_string_and_list() {
    let bridge = HostRuleBridge::new();
    let s = bridge.eval_string(req("@css:.x@tag.a@href")).unwrap();
    assert_eq!(s, "https://example.test/a\nhttps://example.test/b");
    let items = bridge.eval_list(req("tag.a")).unwrap();
    assert_eq!(items.len(), 2);
}

#[test]
fn shared_cookie_store_domain_and_remove() {
    let store = SharedCookieStore::new();
    store.set_cookie("https://a.test/login", "sid=1; Path=/; Domain=.a.test");
    store.set_cookie("https://sub.a.test/", "lang=zh; Path=/");
    let got = store.cookie_for("https://sub.a.test/page");
    assert!(got.contains("sid=1"), "{got}");
    assert!(got.contains("lang=zh"), "{got}");
    assert_eq!(store.cookie_for("https://b.test/page"), "");
    store.set_cookie("https://a.test/", "sid=gone; Max-Age=0");
    assert!(!store.cookie_for("https://sub.a.test/page").contains("sid="));
    store.remove_cookie("https://sub.a.test/page");
    assert_eq!(store.cookie_for("https://sub.a.test/page"), "");
}

fn serve_once(response: &'static str) -> (String, Arc<Mutex<String>>, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(String::new()));
    let seen2 = seen.clone();
    let h = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        *seen2.lock().unwrap() = String::from_utf8_lossy(&buf[..n]).to_string();
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    });
    (format!("http://{addr}"), seen, h)
}

fn net_fetcher(store: Arc<SharedCookieStore>) -> NetHttpFetcher {
    let client = NetClient::new(NetConfig::source_compat(), store).unwrap();
    NetHttpFetcher::new(client).unwrap()
}

fn js_req(url: &str) -> JsHttpRequest {
    JsHttpRequest {
        method: "GET".into(),
        url: url.into(),
        headers: vec![],
        body: None,
        timeout_ms: 2000,
        charset_hint: None,
        enabled_cookie_jar: true,
    }
}

#[test]
fn legacy_http_adapter_challenge_single_attempt_no_retry() {
    let (url, seen, h) =
        serve_once("HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let store = Arc::new(SharedCookieStore::new());
    let fetcher = net_fetcher(store);
    let cancel = SourceCancel::new();
    let err = fetcher.fetch(&js_req(&url), &cancel).unwrap_err();
    h.join().unwrap();
    assert_eq!(err.kind, HttpFailureKind::Challenge);
    assert_eq!(err.status, Some(403));
    // 单次请求：server 只接受一次连接即退出，没有第二次重试
    assert!(
        seen.lock().unwrap().starts_with("GET /"),
        "seen={}",
        seen.lock().unwrap()
    );
}

#[test]
fn legacy_http_adapter_cookie_roundtrip_shared_with_js_store() {
    let store = Arc::new(SharedCookieStore::new());
    let (url, _seen, h) = serve_once(
        "HTTP/1.1 200 OK\r\nSet-Cookie: sid=42; Path=/\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
    );
    let fetcher = net_fetcher(store.clone());
    let cancel = SourceCancel::new();
    let resp = fetcher.fetch(&js_req(&url), &cancel).unwrap();
    h.join().unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, "ok");
    assert!(store.cookie_for(&url).contains("sid=42"));

    let (url2, seen2, h2) =
        serve_once("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi");
    let host = url2.trim_start_matches("http://");
    store.set_cookie(&format!("http://{host}/"), "sid=42; Path=/");
    let resp2 = fetcher.fetch(&js_req(&url2), &cancel).unwrap();
    h2.join().unwrap();
    assert_eq!(resp2.text, "hi");
    assert!(
        seen2
            .lock()
            .unwrap()
            .to_lowercase()
            .contains("cookie: sid=42"),
        "seen={}",
        seen2.lock().unwrap()
    );
}

#[test]
fn legacy_http_adapter_maps_cancel_timeout() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let h = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    });
    let cancel = SourceCancel::new();
    let c2 = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        c2.cancel();
    });
    let store = Arc::new(SharedCookieStore::new());
    let fetcher = net_fetcher(store);
    let mut r = js_req(&format!("http://{addr}/"));
    r.timeout_ms = 5000;
    let err = fetcher.fetch(&r, &cancel).unwrap_err();
    let _ = h.join();
    assert_eq!(err.kind, HttpFailureKind::Cancelled, "err={err:?}");
}

#[test]
fn legacy_http_401_keeps_legacy_js_semantics_loopback() {
    use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
    use xy_reader_model::ports::JsEvalRequest;

    // 旧 xy-js 的 do_http 对 401 直接返回 status/body（不抛错、不当作 Challenge、不重试）。
    let response =
        "HTTP/1.1 401 Unauthorized\r\nContent-Length: 10\r\nConnection: close\r\n\r\nunauth-401";
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let h = std::thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });
    let store = Arc::new(SharedCookieStore::new());
    let fetcher = Arc::new(net_fetcher(store.clone()));
    let pool = JsPool::new(
        JsPoolConfig::default(),
        EnginePorts {
            check_http: None,
            http: Some(fetcher),
            cookies: Some(store),
            rule: None,
            web_page: None,
        }
        .into_ports(),
    );
    let script = format!(
        "var url = 'http://{addr}/private'; var c = java.connect(url); result = c.code() + '|' + c.body() + '|' + java.ajax(url);"
    );
    let req = JsEvalRequest::new(script, RuleStage::Content, serde_json::json!({}));
    let out = pool.eval_sync(req).unwrap();
    h.join().unwrap();
    assert_eq!(
        out.value,
        serde_json::json!("401|unauth-401|unauth-401"),
        "value={:?}",
        out.value
    );
}
