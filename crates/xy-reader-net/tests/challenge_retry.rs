mod support;

use std::time::{Duration, Instant};

use support::{response, TestServer};
use xy_reader_model::SourceCancel;
use xy_reader_net::{
    classify_status, classify_transport, ChallengeKind, NetClient, NetConfig, NetErrorKind,
    NetRequest, RetryPolicy, TransportFailure,
};

fn retry_policy(max_attempts: u8, base_delay_ms: u64, max_delay_ms: u64) -> RetryPolicy {
    RetryPolicy {
        max_attempts,
        base_delay_ms,
        max_delay_ms,
    }
}

#[tokio::test]
async fn status_403_and_503_are_challenge_single_attempt_no_retry() {
    for status in [403u16, 503u16] {
        let server = TestServer::spawn(1, move |_, _| {
            (Duration::ZERO, response(status, &[], b"blocked"))
        });
        let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
        let cancel = SourceCancel::new();
        let err = net
            .fetch(&NetRequest::get(server.url("/x")), &cancel)
            .await
            .expect_err("challenge");
        assert_eq!(
            err.kind,
            NetErrorKind::Challenge(ChallengeKind::HttpStatus(status)),
            "{err:?}"
        );
        assert_eq!(err.status, Some(status));
        assert_eq!(server.requests().len(), 1, "status {status} must not retry");
        drop(server);
    }
}

#[tokio::test]
async fn rate_limited_backs_off_then_succeeds_without_retry_after() {
    let server = TestServer::spawn(2, |index, _| {
        if index == 0 {
            (Duration::ZERO, response(429, &[], b"slow down"))
        } else {
            (
                Duration::ZERO,
                response(200, &[("Content-Type", "text/plain")], b"ok"),
            )
        }
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let mut request = NetRequest::get(server.url("/limited"));
    request.options.retry = Some(retry_policy(2, 40, 200));
    let started = Instant::now();
    let resp = net.fetch(&request, &cancel).await.expect("eventually ok");
    let elapsed = started.elapsed();
    assert_eq!(resp.text, "ok");
    assert_eq!(server.requests().len(), 2);
    assert!(
        elapsed >= Duration::from_millis(35),
        "backoff not applied: {elapsed:?}"
    );
}

#[tokio::test]
async fn rate_limited_exhausts_attempts_and_reports_retry_after() {
    let server = TestServer::spawn(3, |_, _| {
        (
            Duration::ZERO,
            response(429, &[("Retry-After", "0")], b"limited"),
        )
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let mut request = NetRequest::get(server.url("/limited"));
    request.options.retry = Some(retry_policy(3, 10, 30));
    let err = net
        .fetch(&request, &cancel)
        .await
        .expect_err("rate limited");
    assert_eq!(
        err.kind,
        NetErrorKind::RateLimited {
            retry_after_ms: Some(0)
        },
        "{err:?}"
    );
    assert_eq!(err.status, Some(429));
    assert_eq!(server.requests().len(), 3);
}

#[tokio::test]
async fn html_challenge_marker_is_detected_and_never_retried() {
    let body = b"<html><title>Just a moment...</title><body>cf-chl-</body></html>";
    let server = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(200, &[("Content-Type", "text/html; charset=utf-8")], body),
        )
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let err = net
        .fetch(&NetRequest::get(server.url("/page")), &cancel)
        .await
        .expect_err("html challenge");
    assert_eq!(err.kind, NetErrorKind::Challenge(ChallengeKind::HtmlMarker));
    assert_eq!(err.status, Some(200));
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn tls_handshake_reset_loopback_is_challenge_tls_reset() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let killer = std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            // accept 后立即关闭（不读 ClientHello）：客户端在 TLS 握手阶段收到 EOF/RST。
            drop(stream);
        }
    });
    let config = NetConfig::source_compat();
    let (net, _) = NetClient::new_with_cookies(config).expect("client");
    let cancel = SourceCancel::new();
    let mut request = NetRequest::get(format!("https://127.0.0.1:{port}/")).with_timeout_ms(3_000);
    request.options.retry = Some(RetryPolicy::single());
    let err = net.fetch(&request, &cancel).await.expect_err("tls reset");
    killer.join().expect("accept thread");
    assert_eq!(
        err.kind,
        NetErrorKind::Challenge(ChallengeKind::TlsHandshakeReset),
        "{err:?}"
    );
    assert_eq!(err.status, None);
}

#[test]
fn status_and_transport_classification_pure_rules() {
    assert_eq!(classify_status(403), Some(ChallengeKind::HttpStatus(403)));
    assert_eq!(classify_status(429), Some(ChallengeKind::HttpStatus(429)));
    assert_eq!(classify_status(503), Some(ChallengeKind::HttpStatus(503)));
    assert_eq!(classify_status(401), None);
    assert_eq!(classify_status(200), None);

    let timeout = classify_transport(true, true, false, &["operation timed out".into()]);
    assert_eq!(timeout, TransportFailure::Timeout);
    let tls = classify_transport(
        true,
        false,
        true,
        &["error sending request".into(), "tls handshake eof".into()],
    );
    assert_eq!(tls, TransportFailure::TlsHandshakeReset);
    let http_reset = classify_transport(false, false, true, &["connection reset by peer".into()]);
    assert_eq!(http_reset, TransportFailure::Network);
    let plain = classify_transport(true, false, false, &["connection refused".into()]);
    assert_eq!(plain, TransportFailure::Network);

    let connect_timeout = classify_transport(
        true,
        true,
        true,
        &[
            "error sending request".into(),
            "connection timed out".into(),
        ],
    );
    assert_eq!(connect_timeout, TransportFailure::ConnectTimeout);
    let dns = classify_transport(
        true,
        false,
        true,
        &["failed to lookup address information: Name or service not known".into()],
    );
    assert_eq!(dns, TransportFailure::Dns);
    let tls = classify_transport(true, false, true, &["certificate verify failed".into()]);
    assert_eq!(tls, TransportFailure::Tls);
    let proxy = classify_transport(false, false, true, &["proxy CONNECT failed".into()]);
    assert_eq!(proxy, TransportFailure::Proxy);
}
