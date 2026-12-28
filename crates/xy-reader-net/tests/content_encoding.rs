//! XY-PLAN-023 Wave 5B Step 0：未启用 zstd 时显式 Unsupported，不把压缩字节当正文。

mod support;

use std::time::Duration;

use support::{response, TestServer};
use xy_reader_model::SourceCancel;
use xy_reader_net::{NetClient, NetConfig, NetErrorKind, NetRequest};

#[tokio::test]
async fn zstd_response_is_reported_as_explicit_unsupported() {
    let body = vec![0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x01];
    let payload = body.clone();
    let server = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(
                200,
                &[
                    ("Content-Type", "text/html; charset=utf-8"),
                    ("Content-Encoding", "zstd"),
                ],
                &payload,
            ),
        )
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let err = net
        .fetch(&NetRequest::get(server.url("/zstd")), &cancel)
        .await
        .expect_err("zstd must be unsupported");
    match &err.kind {
        NetErrorKind::Unsupported(reason) => {
            assert_eq!(reason, "zstd 响应压缩暂不支持");
            assert_eq!(err.to_string(), "unsupported(zstd 响应压缩暂不支持)");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

#[tokio::test]
async fn combined_encoding_with_zstd_is_rejected_but_gzip_served_plain_passes() {
    let server = TestServer::spawn(2, |index, _| {
        let (headers, body): (Vec<(&str, &str)>, Vec<u8>) = if index == 0 {
            (
                vec![("Content-Encoding", "gzip, zstd")],
                b"compressed".to_vec(),
            )
        } else {
            (
                vec![("Content-Type", "text/html; charset=utf-8")],
                "正常正文".as_bytes().to_vec(),
            )
        };
        (Duration::ZERO, response(200, &headers, &body))
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let err = net
        .fetch(&NetRequest::get(server.url("/mixed")), &cancel)
        .await
        .expect_err("mixed zstd must be unsupported");
    assert!(matches!(err.kind, NetErrorKind::Unsupported(_)));
    let ok = net
        .fetch(&NetRequest::get(server.url("/plain")), &cancel)
        .await
        .expect("plain response");
    assert_eq!(ok.text, "正常正文");
}
