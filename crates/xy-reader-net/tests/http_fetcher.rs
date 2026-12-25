mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use support::{header_value, response, TestServer};
use xy_reader_model::ports::{HttpFailureKind, HttpFetcher, JsHttpRequest};
use xy_reader_model::SourceCancel;
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig, NetHttpFetcher};

fn js_req(method: &str, url: String) -> JsHttpRequest {
    JsHttpRequest {
        method: method.to_string(),
        url,
        headers: Vec::new(),
        body: None,
        timeout_ms: 3_000,
        charset_hint: None,
        enabled_cookie_jar: true,
    }
}

fn fetcher(store: Arc<MemoryCookieStore>) -> NetHttpFetcher {
    let client = NetClient::new(NetConfig::default(), store).expect("net client");
    NetHttpFetcher::new(client).expect("fetcher")
}

#[test]
fn net_http_fetcher_maps_challenge_and_rate_limit_without_retry() {
    for (status, expected) in [
        (403u16, HttpFailureKind::Challenge),
        (503u16, HttpFailureKind::Challenge),
        (429u16, HttpFailureKind::RateLimited),
    ] {
        let server = TestServer::spawn(1, move |_, _| {
            (Duration::ZERO, response(status, &[], b"blocked"))
        });
        let fetcher = fetcher(Arc::new(MemoryCookieStore::new()));
        let cancel = SourceCancel::new();
        let failure = fetcher
            .fetch(&js_req("GET", server.url("/x")), &cancel)
            .expect_err("failure");
        assert_eq!(
            failure.kind, expected,
            "status={status} failure={failure:?}"
        );
        assert_eq!(failure.status, Some(status));
        assert_eq!(
            server.requests().len(),
            1,
            "port must issue a single request"
        );
        drop(fetcher);
        drop(server);
    }
}

#[test]
fn net_http_fetcher_cookie_roundtrip_and_enabled_cookie_jar_switch() {
    let server = TestServer::spawn(4, |index, req| match index {
        0 | 2 => (
            Duration::ZERO,
            response(
                200,
                &[
                    ("Content-Type", "text/plain"),
                    ("Set-Cookie", "sid=port; Path=/"),
                ],
                b"set",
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
    let store = Arc::new(MemoryCookieStore::new());
    let fetcher = fetcher(store.clone());
    let cancel = SourceCancel::new();

    fetcher
        .fetch(&js_req("GET", server.url("/set")), &cancel)
        .expect("set");
    let echo = fetcher
        .fetch(&js_req("GET", server.url("/echo")), &cancel)
        .expect("echo");
    assert_eq!(echo.text, "cookie=[sid=port]");
    assert_eq!(echo.status, 200);

    let mut disabled = js_req("GET", server.url("/set"));
    disabled.enabled_cookie_jar = false;
    fetcher.fetch(&disabled, &cancel).expect("disabled set");
    let mut disabled_echo = js_req("GET", server.url("/echo"));
    disabled_echo.enabled_cookie_jar = false;
    let echo = fetcher
        .fetch(&disabled_echo, &cancel)
        .expect("disabled echo");
    assert_eq!(echo.text, "cookie=[]");
    assert_eq!(server.requests().len(), 4);
}

#[test]
fn net_http_fetcher_honours_cancel_promptly() {
    let server = TestServer::spawn(1, |_, _| {
        (Duration::from_millis(450), response(200, &[], b"late"))
    });
    let fetcher = fetcher(Arc::new(MemoryCookieStore::new()));
    let cancel = SourceCancel::new();
    let trigger = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(60));
        trigger.cancel();
    });
    let started = Instant::now();
    let failure = fetcher
        .fetch(&js_req("GET", server.url("/slow")), &cancel)
        .expect_err("cancelled");
    let elapsed = started.elapsed();
    assert_eq!(failure.kind, HttpFailureKind::Cancelled, "{failure:?}");
    assert!(elapsed < Duration::from_millis(380), "elapsed={elapsed:?}");
}

#[tokio::test]
async fn net_http_fetcher_from_tokio_worker_returns_explicit_unsupported() {
    let fetcher = tokio::task::spawn_blocking(|| fetcher(Arc::new(MemoryCookieStore::new())))
        .await
        .expect("create fetcher");
    let cancel = SourceCancel::new();
    let failure = fetcher
        .fetch(&js_req("GET", "http://127.0.0.1:9/".into()), &cancel)
        .expect_err("must not block tokio worker");
    assert_eq!(failure.kind, HttpFailureKind::Unsupported, "{failure:?}");
    assert!(failure.message.contains("tokio"), "{}", failure.message);
}
