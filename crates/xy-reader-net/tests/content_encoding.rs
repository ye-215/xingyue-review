//! XY-PLAN-023 Wave 5B：启用 zstd feature 后正常解压响应并解码正文。

mod support;

use std::time::Duration;

use support::{response, TestServer};
use xy_reader_model::SourceCancel;
use xy_reader_net::{NetClient, NetConfig, NetRequest};

/// 预生成 zstd 帧：解压后为“zstd 解压后的正文”（使用系统 libzstd 生成，不新增测试依赖）。
const ZSTD_BODY: &[u8] = &[
    0x28, 0xb5, 0x2f, 0xfd, 0x20, 0x17, 0xb9, 0x00, 0x00, 0x7a, 0x73, 0x74, 0x64, 0x20, 0xe8, 0xa7,
    0xa3, 0xe5, 0x8e, 0x8b, 0xe5, 0x90, 0x8e, 0xe7, 0x9a, 0x84, 0xe6, 0xad, 0xa3, 0xe6, 0x96, 0x87,
];

#[tokio::test]
async fn zstd_response_is_decompressed_and_decoded() {
    let payload = ZSTD_BODY.to_vec();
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
    let resp = net
        .fetch(&NetRequest::get(server.url("/zstd")), &cancel)
        .await
        .expect("zstd decoded");
    assert_eq!(resp.text, "zstd 解压后的正文");
    assert!(resp
        .headers
        .iter()
        .all(|(k, _)| !k.eq_ignore_ascii_case("content-encoding")));
    assert_eq!(resp.raw_bytes, "zstd 解压后的正文".as_bytes());
}

#[tokio::test]
async fn oversized_zstd_body_is_still_capped_after_decompression() {
    let payload = ZSTD_BODY.to_vec();
    let server = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(
                200,
                &[
                    ("Content-Type", "text/plain; charset=utf-8"),
                    ("Content-Encoding", "zstd"),
                ],
                &payload,
            ),
        )
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let mut req = NetRequest::get(server.url("/zstd-big"));
    req.max_bytes = 4;
    let resp = net.fetch(&req, &cancel).await.expect("capped response");
    assert!(resp.truncated);
    assert!(resp.raw_bytes.len() <= 4);
}
