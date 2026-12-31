//! E4 Host 装配：`xy-reader-net` 的 `MemoryCookieStore`/`NetClient`/`NetHttpFetcher`
//! 与 JS 宿主（`enabledCookieJar`、`java.getCookie`、`java.ajax`）共用同一 store，且不落盘。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use xy_reader_app::engine_adapters::{NetHttpFetcher, SharedCookieStore};
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::{CookieStore, JsEvalRequest};
use xy_reader_model::{RuleStage, SourceCancel};
use xy_reader_net::{NetClient, NetConfig, NetRequest};

fn response(status: u16, extra_headers: &[&str], body: &str) -> String {
    let mut out = format!(
        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for h in extra_headers {
        out.push_str(&format!("{h}\r\n"));
    }
    out.push_str("\r\n");
    out.push_str(body);
    out
}

fn spawn_server(
    connections: usize,
    handler: impl Fn(usize) -> String + Send + 'static,
) -> (String, Arc<Mutex<Vec<String>>>, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_thread = seen.clone();
    let join = std::thread::spawn(move || {
        for index in 0..connections {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(2))).ok();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            seen_thread.lock().unwrap().push(request);
            let reply = handler(index);
            let _ = stream.write_all(reply.as_bytes());
            let _ = stream.flush();
        }
    });
    (format!("http://{addr}"), seen, join)
}

fn echo_cookie_handler(index: usize) -> String {
    match index {
        0 => response(
            200,
            &["Set-Cookie: sid=async; Path=/", "Content-Type: text/plain"],
            "set",
        ),
        1 => response(200, &["Content-Type: text/plain"], "echo-1"),
        2 => response(
            200,
            &["Set-Cookie: js=1; Path=/", "Content-Type: text/plain"],
            "set2",
        ),
        _ => response(200, &["Content-Type: text/plain"], "echo-3"),
    }
}

fn js_request(addr: &str, script: &str, cookie_jar: bool) -> JsEvalRequest {
    JsEvalRequest::new(
        script,
        RuleStage::Search,
        json!({
            "content": "", "content_kind": "html", "base_url": format!("{addr}/"),
            "source": {"bookSourceUrl": addr, "enabledCookieJar": cookie_jar},
            "variables": {}, "result": null, "page": 1,
        }),
    )
}

fn host_pool(
    addr: &str,
    store: Arc<SharedCookieStore>,
) -> (Arc<JsPool>, Arc<NetHttpFetcher>, NetClient) {
    let client = NetClient::new(NetConfig::default(), store.clone()).unwrap();
    let fetcher = Arc::new(NetHttpFetcher::new(client.clone()).unwrap());
    let pool = JsPool::new(
        JsPoolConfig::default(),
        EnginePorts {
            check_http: None,
            http: Some(fetcher.clone()),
            cookies: Some(store),
            rule: None,
            web_page: None,
        }
        .into_ports(),
    );
    let _ = addr;
    (pool, fetcher, client)
}

#[test]
fn host_js_enabled_cookie_jar_true_vs_false() {
    for enabled in [true, false] {
        let (addr, seen, join) = spawn_server(2, |index| {
            if index == 0 {
                response(
                    200,
                    &["Set-Cookie: sid=js; Path=/", "Content-Type: text/plain"],
                    "set",
                )
            } else {
                response(200, &["Content-Type: text/plain"], "echo")
            }
        });
        let store = Arc::new(SharedCookieStore::new());
        let (pool, _fetcher, _client) = host_pool(&addr, store.clone());
        let script = "java.ajax('__ADDR__/set'); result = java.ajax('__ADDR__/echo');"
            .replace("__ADDR__", &addr);
        let out = pool
            .eval_sync(js_request(&addr, &script, enabled))
            .expect("js eval");
        assert_eq!(out.value, json!("echo"));
        join.join().unwrap();
        let requests = seen.lock().unwrap().clone();
        assert_eq!(requests.len(), 2);
        let second = requests[1].to_lowercase();
        if enabled {
            assert!(
                second.contains("cookie: sid=js"),
                "enabled jar should send cookie; request={}",
                requests[1]
            );
            assert!(store.cookie_for(&format!("{addr}/")).contains("sid=js"));
        } else {
            assert!(
                !second.contains("cookie:"),
                "disabled jar must not send/inject cookie; request={}",
                requests[1]
            );
            assert_eq!(store.cookie_for(&format!("{addr}/")), "");
        }
    }
}

#[test]
fn async_net_client_and_js_host_share_same_memory_cookie_store() {
    let (addr, seen, join) = spawn_server(4, echo_cookie_handler);
    let store = Arc::new(SharedCookieStore::new());
    let (pool, _fetcher, client) = host_pool(&addr, store.clone());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let cancel = SourceCancel::new();

    // 1) 异步 NetClient 写入 Cookie → 2) JS java.ajax / java.getCookie 可见并携带。
    runtime
        .block_on(client.fetch(&NetRequest::get(format!("{addr}/set")), &cancel))
        .expect("async set");
    let js_seen = pool
        .eval_sync(js_request(
            &addr,
            &format!("java.ajax('{addr}/echo'); result = java.getCookie('{addr}/');"),
            true,
        ))
        .expect("js eval");
    assert!(
        js_seen.value.as_str().unwrap_or("").contains("sid=async"),
        "js getCookie={:?}",
        js_seen.value
    );

    // 3) JS java.ajax 写入 Cookie → 4) 异步 NetClient 请求携带。
    let js_set = pool
        .eval_sync(js_request(
            &addr,
            &format!("result = java.ajax('{addr}/set2');"),
            true,
        ))
        .expect("js set");
    assert_eq!(js_set.value, json!("set2"));
    let resp = runtime
        .block_on(client.fetch(&NetRequest::get(format!("{addr}/echo")), &cancel))
        .expect("async echo");
    join.join().unwrap();
    let requests = seen.lock().unwrap().clone();
    assert_eq!(requests.len(), 4);
    let req1 = requests[1].to_lowercase();
    let req3 = requests[3].to_lowercase();
    assert!(
        req1.contains("cookie:") && req1.contains("sid=async"),
        "req1={}",
        requests[1]
    );
    assert!(
        req3.contains("cookie:") && req3.contains("js=1"),
        "req3={}",
        requests[3]
    );
    assert!(resp.status == 200);
    let cookie = store.cookie_for(&format!("{addr}/"));
    assert!(
        cookie.contains("sid=async") && cookie.contains("js=1"),
        "{cookie}"
    );

    // 进程内仅内存：新 store 看不到旧 Cookie（模拟重启不落盘）。
    let restarted = SharedCookieStore::new();
    assert_eq!(restarted.cookie_for(&format!("{addr}/")), "");
}
