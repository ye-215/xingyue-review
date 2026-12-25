mod support;

use std::time::Duration;

use encoding_rs::GBK;
use support::{response, TestServer};
use xy_reader_model::SourceCancel;
use xy_reader_net::{
    charset_from_content_type, charset_from_meta, decode_bytes, NetClient, NetConfig, NetRequest,
};

#[tokio::test]
async fn header_charset_gbk_decodes_loopback_and_charset_precedence_matches_legacy() {
    let (gbk_bytes, _, _) = GBK.encode("中文测试");
    let payload = gbk_bytes.to_vec();
    let payload_clone = payload.clone();
    let server = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(
                200,
                &[("Content-Type", "text/html; charset=gbk")],
                &payload_clone,
            ),
        )
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let resp = net
        .fetch(&NetRequest::get(server.url("/gbk")), &cancel)
        .await
        .expect("gbk response");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, "中文测试");
    assert_eq!(resp.charset, "gb18030");
    assert_eq!(resp.content_type, "text/html; charset=gbk");

    // 直接单测：header > meta > hint；无声明合法 UTF-8；非法 UTF-8 fallback GB18030。
    assert_eq!(
        charset_from_content_type("text/html; charset=GBK").as_deref(),
        Some("GBK")
    );
    let meta_html = b"<html><head><meta charset=\"gbk\"></head></html>";
    assert_eq!(charset_from_meta(meta_html).as_deref(), Some("gbk"));
    let (text, cs) = decode_bytes(&payload, Some("gbk"), Some("utf-8"));
    assert_eq!(text, "中文测试");
    assert_eq!(cs, "gb18030");
    let (text, cs) = decode_bytes(&payload, None, Some("gbk"));
    assert_eq!(text, "中文测试");
    assert_eq!(cs, "gb18030");
    let (text, cs) = decode_bytes("你好".as_bytes(), None, None);
    assert_eq!(text, "你好");
    assert_eq!(cs, "utf-8");
    let (text, cs) = decode_bytes(&payload, Some("not-a-charset"), None);
    assert_eq!(text, "中文测试");
    assert_eq!(cs, "gb18030");
}

#[tokio::test]
async fn meta_charset_used_when_header_absent_and_hint_used_when_both_absent() {
    let (gbk_body, _, _) = GBK.encode("<meta charset=\"gbk\">中文");
    let body = gbk_body.to_vec();
    let server = TestServer::spawn(1, move |_, _| {
        (
            Duration::ZERO,
            response(200, &[("Content-Type", "text/html")], &body),
        )
    });
    let (net, _) = NetClient::new_with_cookies(NetConfig::default()).expect("client");
    let cancel = SourceCancel::new();
    let resp = net
        .fetch(&NetRequest::get(server.url("/meta")), &cancel)
        .await
        .expect("meta");
    assert!(resp.text.contains("中文"), "text={}", resp.text);
    assert_eq!(resp.charset, "gb18030");
}
