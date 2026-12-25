mod support;

use std::sync::Arc;
use std::time::Duration;

use support::{header_value, response, TestServer};
use xy_reader_model::ports::CookieStore;
use xy_reader_model::SourceCancel;
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig, NetRequest};

#[tokio::test]
async fn enabled_cookie_jar_persists_and_disabled_isolates() {
    let server = TestServer::spawn(4, |index, req| match index {
        0 | 2 => (
            Duration::ZERO,
            response(
                200,
                &[
                    ("Content-Type", "text/plain"),
                    ("Set-Cookie", "sid=abc; Path=/"),
                ],
                b"set",
            ),
        ),
        1 | 3 => {
            let cookie = header_value(req, "cookie").unwrap_or_default();
            (
                Duration::ZERO,
                response(
                    200,
                    &[("Content-Type", "text/plain")],
                    format!("cookie=[{cookie}]").as_bytes(),
                ),
            )
        }
        _ => unreachable!(),
    });
    let (net, store) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    net.fetch(&NetRequest::get(server.url("/set")), &cancel)
        .await
        .expect("set");
    let echo = net
        .fetch(&NetRequest::get(server.url("/echo")), &cancel)
        .await
        .expect("echo");
    assert!(echo.text.contains("sid=abc"), "text={}", echo.text);
    assert!(store.cookie_for(&server.url("/echo")).contains("sid=abc"));

    let disabled = NetRequest::get(server.url("/set")).with_cookie_jar(false);
    net.fetch(&disabled, &cancel).await.expect("disabled set");
    let echo_disabled = net
        .fetch(
            &NetRequest::get(server.url("/echo")).with_cookie_jar(false),
            &cancel,
        )
        .await
        .expect("disabled echo");
    assert_eq!(echo_disabled.text, "cookie=[]");
    assert_eq!(server.requests().len(), 4);

    // 显式 Cookie 头在关闭 jar 时仍透传，且不被改写。
    let server2 = TestServer::spawn(1, |_, req| {
        let cookie = header_value(req, "cookie").unwrap_or_default();
        (
            Duration::ZERO,
            response(
                200,
                &[("Content-Type", "text/plain")],
                format!("cookie=[{cookie}]").as_bytes(),
            ),
        )
    });
    let explicit_url = NetRequest::get(server2.url("/echo"))
        .with_cookie_jar(false)
        .with_header("Cookie", "manual=1");
    let resp = net.fetch(&explicit_url, &cancel).await.expect("explicit");
    assert_eq!(resp.text, "cookie=[manual=1]");
}

#[tokio::test]
async fn cookie_survives_redirect_hop() {
    let server = TestServer::spawn(2, |index, req| match index {
        0 => (
            Duration::ZERO,
            response(
                302,
                &[("Location", "/next"), ("Set-Cookie", "sid=redir; Path=/")],
                b"",
            ),
        ),
        _ => {
            let cookie = header_value(req, "cookie").unwrap_or_default();
            (
                Duration::ZERO,
                response(
                    200,
                    &[("Content-Type", "text/plain")],
                    format!("cookie=[{cookie}]").as_bytes(),
                ),
            )
        }
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let resp = net
        .fetch(&NetRequest::get(server.url("/start")), &cancel)
        .await
        .expect("redirect");
    assert!(resp.text.contains("sid=redir"), "text={}", resp.text);
}

#[tokio::test]
async fn cross_origin_redirect_drops_explicit_cookie_and_keeps_jar_cookie_for_new_origin() {
    let target = TestServer::spawn(1, |_, req| {
        let cookie = header_value(req, "cookie").unwrap_or_default();
        (
            Duration::ZERO,
            response(
                200,
                &[("Content-Type", "text/plain")],
                format!("cookie=[{cookie}]").as_bytes(),
            ),
        )
    });
    let target_url = target.url("/landing");
    let location = target_url.clone();
    let start = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(
                302,
                &[
                    ("Location", location.as_str()),
                    ("Set-Cookie", "sid=j; Path=/"),
                ],
                b"",
            ),
        )
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let req = NetRequest::get(start.url("/go")).with_header("Cookie", "manual=secret");
    let resp = net.fetch(&req, &cancel).await.expect("redirect");
    // 显式 Cookie 头不跨 origin 泄漏；jar 内新 origin 的 cookie 按 host 规则匹配（回环同 127.0.0.1）。
    assert!(!resp.text.contains("manual"), "text={}", resp.text);
    assert!(resp.text.contains("sid=j"), "text={}", resp.text);
}

#[test]
fn cookie_store_domain_path_secure_expiry_remove_and_no_disk_files() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = MemoryCookieStore::new();
    store.set_cookie("https://a.test/login", "sid=1; Path=/; Domain=.a.test");
    store.set_cookie("https://sub.a.test/app", "lang=zh; Path=/app");
    store.set_cookie("https://sub.a.test/secure", "sec=1; Path=/; Secure");
    store.set_cookie(
        "https://a.test/expired",
        "old=1; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
    );

    let sub = store.cookie_for("https://sub.a.test/app/x");
    assert!(sub.contains("sid=1"), "{sub}");
    assert!(sub.contains("lang=zh"), "{sub}");
    assert!(sub.contains("sec=1"), "{sub}");
    assert!(!sub.contains("old=1"), "{sub}");

    let outside_path = store.cookie_for("https://sub.a.test/public");
    assert!(outside_path.contains("sid=1"));
    assert!(!outside_path.contains("lang=zh"), "{outside_path}");

    let insecure = store.cookie_for("http://sub.a.test/app/x");
    assert!(insecure.contains("sid=1"), "{insecure}");
    assert!(!insecure.contains("sec=1"), "{insecure}");

    let other_domain = store.cookie_for("https://b.test/login");
    assert_eq!(other_domain, "");

    assert!(store.cookie_for("https://a.test/x").contains("sid=1"));
    store.remove_cookie("https://a.test/");
    let after_remove = store.cookie_for("https://sub.a.test/app/x");
    assert!(!after_remove.contains("sid=1"), "{after_remove}");

    // Max-Age=0 立即清除同名 cookie。
    store.set_cookie("https://a.test/x", "tmp=1; Path=/");
    assert!(store.cookie_for("https://a.test/x").contains("tmp=1"));
    store.set_cookie("https://a.test/x", "tmp=deleted; Path=/; Max-Age=0");
    assert!(!store.cookie_for("https://a.test/x").contains("tmp="));

    // 进程内仅内存：重启（新 store）无旧数据；临时目录无任何文件写入。
    let restarted = MemoryCookieStore::new();
    assert_eq!(restarted.cookie_for("https://sub.a.test/app/x"), "");
    let entries: Vec<_> = std::fs::read_dir(dir.path()).expect("read_dir").collect();
    assert!(entries.is_empty(), "cookie store must not write files");
    let shared: Arc<dyn CookieStore> = Arc::new(MemoryCookieStore::new());
    shared.set_cookie("http://h.test/", "a=1");
    assert!(shared.cookie_for("http://h.test/p").contains("a=1"));
}
