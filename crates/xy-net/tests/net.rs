use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use xy_net::{decode_bytes, resolve_url, HttpClient, HttpRequest};

fn one_shot_server(response: &'static [u8]) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let _ = s.write_all(response);
        }
    });
    format!("http://{addr}/")
}

#[test]
fn resolve_relative_url() {
    assert_eq!(
        resolve_url("https://a.invalid/b/c", "d/e"),
        "https://a.invalid/b/d/e"
    );
    assert_eq!(
        resolve_url("https://a.invalid/b/", "/root"),
        "https://a.invalid/root"
    );
}

#[test]
fn decode_utf8_and_gb18030_fallback() {
    assert_eq!(decode_bytes("中文".as_bytes(), None, None).0, "中文");
    let (gbk, _) = (encoding_rs::GB18030.encode("中文"), 0);
    let bytes = gbk.0;
    assert_eq!(decode_bytes(&bytes, Some("gbk"), None).0, "中文");
    // 无声明时非 UTF-8 回退 GB18030
    assert_eq!(decode_bytes(&bytes, None, None).0, "中文");
}

#[test]
fn fetch_ok_and_status_passthrough() {
    let body = "hello 世界";
    let mut raw = format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.as_bytes().len()).into_bytes();
    raw.extend_from_slice(body.as_bytes());
    let url = one_shot_server(Box::leak(raw.into_boxed_slice()));
    let c = HttpClient::new().unwrap();
    let resp = c.fetch(&HttpRequest::get(url).max_attempts(1)).unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, body);
    assert_eq!(resp.charset, "utf-8");

    let raw = b"HTTP/1.1 404 Not Found\r\nContent-Length: 2\r\nConnection: close\r\n\r\nno";
    let url = one_shot_server(raw);
    let resp = c.fetch(&HttpRequest::get(url).max_attempts(1)).unwrap();
    assert_eq!(resp.status, 404);
    assert_eq!(resp.text, "no");
}

#[test]
fn retries_503_then_succeeds() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    thread::spawn(move || {
        for i in 0..2 {
            if let Ok((mut s, _)) = l.accept() {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                let resp: &[u8] = if i == 0 {
                    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                } else {
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
                };
                let _ = s.write_all(resp);
            }
        }
    });
    let c = HttpClient::new().unwrap();
    let resp = c
        .fetch(&HttpRequest::get(format!("http://{addr}/")).max_attempts(2))
        .unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, "ok");
}

#[test]
fn gzip_auto_decompress() {
    let gz: &[u8] = &[
        0x1f, 0x8b, 0x08, 0x00, 0xa2, 0x94, 0x2a, 0x6b, 0x02, 0xff, 0xcb, 0x48, 0xcd, 0xc9, 0xc9,
        0x57, 0x48, 0xaf, 0xca, 0x2c, 0x00, 0x00, 0x19, 0x6a, 0xd2, 0xdf, 0x0a, 0x00, 0x00, 0x00,
    ];
    let mut raw = b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Type: text/plain\r\nContent-Length: 30\r\nConnection: close\r\n\r\n".to_vec();
    raw.extend_from_slice(gz);
    let url = one_shot_server(Box::leak(raw.into_boxed_slice()));
    let c = HttpClient::new().unwrap();
    let resp = c.fetch(&HttpRequest::get(url).max_attempts(1)).unwrap();
    assert_eq!(resp.text, "hello gzip");
}

#[test]
fn follows_redirect_limit_5() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    thread::spawn(move || {
        for i in 0..2 {
            if let Ok((mut s, _)) = l.accept() {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                let resp: Vec<u8> = if i == 0 {
                    b"HTTP/1.1 302 Found\r\nLocation: /final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
                } else {
                    b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nfinal"
                        .to_vec()
                };
                let _ = s.write_all(&resp);
            }
        }
    });
    let c = HttpClient::new().unwrap();
    let resp = c
        .fetch(&HttpRequest::get(format!("http://{addr}/start")).max_attempts(1))
        .unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, "final");
    assert!(resp.final_url.ends_with("/final"));
}

#[test]
fn timeout_returns_network_error() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    thread::spawn(move || {
        if let Ok((_s, _)) = l.accept() {
            thread::sleep(std::time::Duration::from_millis(1500));
        }
    });
    let c = HttpClient::new().unwrap();
    let t = std::time::Instant::now();
    let r = c.fetch(
        &HttpRequest::get(format!("http://{addr}/"))
            .timeout_secs(1)
            .max_attempts(1),
    );
    assert!(r.is_err());
    assert!(t.elapsed().as_secs_f64() < 1.4);
}

#[test]
fn cancelled_request_short_circuits() {
    use xy_domain::CancelToken;
    let tok = CancelToken::new();
    tok.cancel();
    let c = HttpClient::new().unwrap();
    let r = c.fetch(&HttpRequest::get("http://127.0.0.1:9/").cancel_token(tok));
    assert!(matches!(r, Err(xy_domain::XyError::Cancelled)));
}
