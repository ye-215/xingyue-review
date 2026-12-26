mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use support::{header_count, header_value, request_line, response, TestServer};
use xy_reader_model::ports::CookieStore;
use xy_reader_model::SourceCancel;
use xy_reader_net::{NetClient, NetConfig, NetErrorKind, NetRequest, RetryPolicy, DEFAULT_UA};

fn client() -> (NetClient, Arc<xy_reader_net::MemoryCookieStore>) {
    NetClient::new_with_cookies(NetConfig::default()).expect("client")
}

#[tokio::test]
async fn headers_default_injection_merge_and_explicit_override() {
    let server = TestServer::spawn(2, |_, _| {
        (
            Duration::ZERO,
            response(200, &[("Content-Type", "text/plain")], b"ok"),
        )
    });
    let (net, _) = client();
    let cancel = SourceCancel::new();

    let first = NetRequest::get(server.url("/default"));
    let resp = net.fetch(&first, &cancel).await.expect("default ok");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, "ok");

    let second = NetRequest::get(server.url("/custom"))
        .with_header("X-Test", "v1")
        .with_header("User-Agent", "custom-ua")
        .with_header("Accept", "text/html");
    net.fetch(&second, &cancel).await.expect("custom ok");

    let reqs = server.requests();
    assert!(request_line(&reqs[0]).starts_with("GET /default HTTP/1.1"));
    assert_eq!(
        header_value(&reqs[0], "user-agent").as_deref(),
        Some(DEFAULT_UA)
    );
    assert_eq!(header_value(&reqs[0], "accept").as_deref(), Some("*/*"));
    assert_eq!(header_count(&reqs[0], "user-agent"), 1);

    assert_eq!(header_value(&reqs[1], "x-test").as_deref(), Some("v1"));
    assert_eq!(
        header_value(&reqs[1], "user-agent").as_deref(),
        Some("custom-ua")
    );
    assert_eq!(
        header_value(&reqs[1], "accept").as_deref(),
        Some("text/html")
    );
    assert_eq!(header_count(&reqs[1], "user-agent"), 1);
    assert_eq!(header_count(&reqs[1], "accept"), 1);
}

#[tokio::test]
async fn redirect_302_updates_final_url_and_303_post_becomes_get_without_body() {
    let server = TestServer::spawn(4, |index, _| match index {
        0 => (
            Duration::ZERO,
            response(302, &[("Location", "/final")], b""),
        ),
        1 => (
            Duration::ZERO,
            response(200, &[("Content-Type", "text/plain")], b"final-body"),
        ),
        2 => (Duration::ZERO, response(303, &[("Location", "/done")], b"")),
        _ => (
            Duration::ZERO,
            response(200, &[("Content-Type", "text/plain")], b"done-body"),
        ),
    });
    let (net, _) = client();
    let cancel = SourceCancel::new();

    let resp = net
        .fetch(&NetRequest::get(server.url("/start")), &cancel)
        .await
        .expect("redirect ok");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, "final-body");
    assert!(
        resp.final_url.ends_with("/final"),
        "final_url={}",
        resp.final_url
    );

    let post = NetRequest::post(server.url("/post"), b"abc".to_vec());
    let resp = net.fetch(&post, &cancel).await.expect("303 ok");
    assert_eq!(resp.text, "done-body");
    assert!(resp.final_url.ends_with("/done"));

    let reqs = server.requests();
    assert!(request_line(&reqs[0]).starts_with("GET /start"));
    assert!(request_line(&reqs[1]).starts_with("GET /final"));
    assert!(request_line(&reqs[2]).starts_with("POST /post"));
    assert!(reqs[2].contains("abc"));
    assert!(request_line(&reqs[3]).starts_with("GET /done"));
    assert!(!reqs[3].contains("abc"));
    assert_eq!(header_count(&reqs[3], "content-length"), 0);
}

#[tokio::test]
async fn redirect_loop_exceeding_limit_is_network_error() {
    let server = TestServer::spawn(3, |_, _| {
        (Duration::ZERO, response(302, &[("Location", "/loop")], b""))
    });
    let config = NetConfig {
        max_redirects: 2,
        ..NetConfig::default()
    };
    let (net, _) = NetClient::new_with_cookies(config).expect("client");
    let cancel = SourceCancel::new();
    let err = net
        .fetch(&NetRequest::get(server.url("/loop")), &cancel)
        .await
        .expect_err("too many redirects");
    assert_eq!(err.kind, NetErrorKind::Network);
    assert!(
        err.message.contains("too_many_redirects"),
        "{}",
        err.message
    );
    drop(server);
}

#[tokio::test]
async fn timeout_and_cancel_abort_inflight_request_promptly() {
    let timeout_server = TestServer::spawn(1, |_, _| {
        (Duration::from_millis(300), response(200, &[], b"late"))
    });
    let (net, _) = client();
    let cancel = SourceCancel::new();
    let request = NetRequest::get(timeout_server.url("/slow")).with_timeout_ms(80);
    let started = Instant::now();
    let err = net.fetch(&request, &cancel).await.expect_err("timeout");
    let elapsed = started.elapsed();
    assert_eq!(err.kind, NetErrorKind::Timeout, "{err:?}");
    assert!(elapsed < Duration::from_millis(260), "elapsed={elapsed:?}");

    let cancel_server = TestServer::spawn(1, |_, _| {
        (Duration::from_millis(500), response(200, &[], b"late"))
    });
    let cancel = SourceCancel::new();
    let trigger = cancel.clone();
    let task = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(70)).await;
        trigger.cancel();
    });
    let request = NetRequest::get(cancel_server.url("/slow")).with_timeout_ms(5_000);
    let started = Instant::now();
    let err = net.fetch(&request, &cancel).await.expect_err("cancelled");
    let elapsed = started.elapsed();
    task.await.expect("join cancel trigger");
    assert_eq!(err.kind, NetErrorKind::Cancelled, "{err:?}");
    assert!(elapsed < Duration::from_millis(400), "elapsed={elapsed:?}");
}

#[tokio::test]
async fn body_truncates_at_max_bytes_and_reports_flag() {
    let big = vec![b'a'; 64];
    let server = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(200, &[("Content-Type", "text/plain")], &big),
        )
    });
    let (net, _) = client();
    let cancel = SourceCancel::new();
    let mut request = NetRequest::get(server.url("/big"));
    request.max_bytes = 10;
    let resp = net.fetch(&request, &cancel).await.expect("ok");
    assert_eq!(resp.bytes, 10);
    assert_eq!(resp.text.len(), 10);
    assert_eq!(resp.raw_bytes.len(), 10);
    assert!(resp.truncated);
}

#[tokio::test]
async fn binary_response_preserves_raw_bytes_for_font_download() {
    let body = vec![0x00, 0x9f, 0x92, 0x96, 0xff, 0x80, 0x01];
    let expected = body.clone();
    let server = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(200, &[("Content-Type", "font/otf")], &body),
        )
    });
    let (net, _) = client();
    let request = NetRequest::get(server.url("/font.otf"));
    let resp = net
        .fetch(&request, &SourceCancel::new())
        .await
        .expect("binary response");
    assert_eq!(resp.raw_bytes, expected);
    assert_eq!(resp.bytes, expected.len());
    assert!(resp.text.chars().any(|ch| ch == '\u{FFFD}'));
}

#[tokio::test]
async fn retry_policy_override_to_single_attempt() {
    let server = TestServer::spawn(1, |_, _| (Duration::ZERO, response(503, &[], b"busy")));
    let (net, _) = client();
    let cancel = SourceCancel::new();
    let mut request = NetRequest::get(server.url("/x"));
    request.options.retry = Some(RetryPolicy::single());
    let err = net
        .fetch(&request, &cancel)
        .await
        .expect_err("503 challenge");
    assert_eq!(server.requests().len(), 1);
    assert!(err.is_challenge());
    drop(server);
}

#[tokio::test]
async fn unsupported_scheme_is_rejected_without_network() {
    let (net, _) = client();
    let cancel = SourceCancel::new();
    let err = net
        .fetch(&NetRequest::get("file:///etc/passwd"), &cancel)
        .await
        .expect_err("scheme");
    assert!(matches!(err.kind, NetErrorKind::Unsupported(_)), "{err:?}");
    // 显式 Cookie 头不被漏用：直接确认 store 类型可共享。
    let (_, store) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    assert!(store.cookie_for("http://127.0.0.1/").is_empty());
}
