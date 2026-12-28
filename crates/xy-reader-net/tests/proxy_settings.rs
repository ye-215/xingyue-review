//! XY-PLAN-023 Wave 4：共享 ProxyHandle 经本地回环代理验证 Manual/Direct/请求级优先与切换。

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use xy_reader_model::SourceCancel;
use xy_reader_net::{NetClient, NetConfig, NetRequest, ProxyHandle, ProxyPolicy};

fn start_http_ok_server() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let counter = counter.clone();
            thread::spawn(move || serve_once(stream, counter));
        }
    });
    (port, hits)
}

fn serve_once(mut stream: TcpStream, counter: Arc<AtomicUsize>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = [0u8; 4096];
    let mut total = Vec::new();
    loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                total.extend_from_slice(&buf[..n]);
                if total.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
        }
    }
    counter.fetch_add(1, Ordering::SeqCst);
    let response = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn proxy_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

async fn fetch_with(
    handle: &ProxyHandle,
    url: &str,
    request_proxy: Option<&str>,
) -> Result<xy_reader_net::NetResponse, xy_reader_net::NetError> {
    let (client, _) =
        NetClient::new_with_cookies_and_proxy(NetConfig::source_compat(), handle.clone())
            .expect("client");
    let mut request = NetRequest::get(url)
        .with_timeout_ms(3_000)
        .with_cookie_jar(false);
    request.max_bytes = 1024;
    request.options.proxy = request_proxy.map(str::to_string);
    client.fetch(&request, &SourceCancel::new()).await
}

#[tokio::test]
async fn manual_proxy_routes_request_and_direct_bypasses_proxy() {
    let (proxy_port, proxy_hits) = start_http_ok_server();
    let (target_port, target_hits) = start_http_ok_server();
    let handle = ProxyHandle::new(ProxyPolicy::Manual(proxy_url(proxy_port)));
    let response = fetch_with(&handle, "http://example.invalid/hello", None)
        .await
        .expect("manual proxy request");
    assert_eq!(response.status, 200);
    assert_eq!(proxy_hits.load(Ordering::SeqCst), 1);
    assert_eq!(target_hits.load(Ordering::SeqCst), 0);

    handle.set(ProxyPolicy::Direct);
    let direct_url = format!("http://127.0.0.1:{target_port}/direct");
    let response = fetch_with(&handle, &direct_url, None)
        .await
        .expect("direct request");
    assert_eq!(response.status, 200);
    assert_eq!(target_hits.load(Ordering::SeqCst), 1);
    assert_eq!(proxy_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn request_proxy_precedes_global_and_socks_falls_back_to_global() {
    let (global_port, global_hits) = start_http_ok_server();
    let (request_port, request_hits) = start_http_ok_server();
    let handle = ProxyHandle::new(ProxyPolicy::Manual(proxy_url(global_port)));

    let request_override = proxy_url(request_port);
    fetch_with(
        &handle,
        "http://example.invalid/override",
        Some(&request_override),
    )
    .await
    .expect("request proxy");
    assert_eq!(request_hits.load(Ordering::SeqCst), 1);
    assert_eq!(global_hits.load(Ordering::SeqCst), 0);

    // 不支持的 socks4 请求级代理必须回退全局代理，而不是静默直连。
    fetch_with(
        &handle,
        "http://example.invalid/socks4",
        Some("socks4://127.0.0.1:1"),
    )
    .await
    .expect("socks4 falls back to global");
    assert_eq!(global_hits.load(Ordering::SeqCst), 1);
    assert_eq!(request_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn handle_switch_takes_effect_on_next_request() {
    let (first_port, first_hits) = start_http_ok_server();
    let (second_port, second_hits) = start_http_ok_server();
    let handle = ProxyHandle::new(ProxyPolicy::Manual(proxy_url(first_port)));
    let before = handle.generation();
    fetch_with(&handle, "http://example.invalid/one", None)
        .await
        .expect("first");
    handle.set(ProxyPolicy::Manual(proxy_url(second_port)));
    assert!(handle.generation() > before);
    fetch_with(&handle, "http://example.invalid/two", None)
        .await
        .expect("second");
    assert_eq!(first_hits.load(Ordering::SeqCst), 1);
    assert_eq!(second_hits.load(Ordering::SeqCst), 1);
}

#[test]
fn invalid_manual_policy_is_sanitized_without_credentials() {
    let handle = ProxyHandle::new(ProxyPolicy::Manual(
        "http://user:secret@127.0.0.1:7890".into(),
    ));
    assert_eq!(handle.snapshot(), ProxyPolicy::System);
    assert!(!format!("{handle:?}").contains("secret"));
}

/// 最小 SOCKS5 服务器：无认证握手 + CONNECT 后双向转发，用于验证 reqwest socks feature。
fn start_socks5_proxy() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind socks5");
    let port = listener.local_addr().unwrap().port();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let counter = counter.clone();
            thread::spawn(move || serve_socks5(stream, counter));
        }
    });
    (port, hits)
}

fn serve_socks5(mut stream: TcpStream, counter: Arc<AtomicUsize>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut greeting = [0u8; 2];
    if stream.read_exact(&mut greeting).is_err() || greeting[0] != 5 {
        return;
    }
    let mut methods = vec![0u8; greeting[1] as usize];
    if stream.read_exact(&mut methods).is_err() {
        return;
    }
    let _ = stream.write_all(&[5, 0]);
    let mut head = [0u8; 4];
    if stream.read_exact(&mut head).is_err() || head[1] != 1 {
        return;
    }
    let addr = match head[3] {
        1 => {
            let mut ip = [0u8; 4];
            if stream.read_exact(&mut ip).is_err() {
                return;
            }
            std::net::IpAddr::from(ip).to_string()
        }
        3 => {
            let mut len = [0u8; 1];
            if stream.read_exact(&mut len).is_err() {
                return;
            }
            let mut host = vec![0u8; len[0] as usize];
            if stream.read_exact(&mut host).is_err() {
                return;
            }
            String::from_utf8_lossy(&host).into_owned()
        }
        _ => return,
    };
    let mut port_bytes = [0u8; 2];
    if stream.read_exact(&mut port_bytes).is_err() {
        return;
    }
    let target_port = u16::from_be_bytes(port_bytes);
    let Ok(mut upstream) = TcpStream::connect((addr.as_str(), target_port)) else {
        let _ = stream.write_all(&[5, 1, 0, 1, 0, 0, 0, 0, 0, 0]);
        return;
    };
    counter.fetch_add(1, Ordering::SeqCst);
    let _ = stream.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    let mut client_clone = stream.try_clone().expect("clone client");
    let mut upstream_clone = upstream.try_clone().expect("clone upstream");
    let forward = thread::spawn(move || {
        let _ = std::io::copy(&mut client_clone, &mut upstream_clone);
        let _ = upstream_clone.shutdown(std::net::Shutdown::Both);
    });
    let _ = std::io::copy(&mut upstream, &mut stream);
    let _ = stream.shutdown(std::net::Shutdown::Both);
    let _ = forward.join();
}

#[tokio::test]
async fn socks5_manual_and_request_proxy_route_through_socks() {
    let (target_port, target_hits) = start_http_ok_server();
    let (socks_port, socks_hits) = start_socks5_proxy();
    let socks_url = format!("socks5://127.0.0.1:{socks_port}");
    let handle = ProxyHandle::new(ProxyPolicy::Manual(socks_url.clone()));
    let target = format!("http://127.0.0.1:{target_port}/via-socks");
    let response = fetch_with(&handle, &target, None)
        .await
        .expect("manual socks5");
    assert_eq!(response.status, 200);
    assert_eq!(socks_hits.load(Ordering::SeqCst), 1);
    assert_eq!(target_hits.load(Ordering::SeqCst), 1);

    // 请求级 socks5 优先于全局 Direct。
    handle.set(ProxyPolicy::Direct);
    let response = fetch_with(&handle, &target, Some(&socks_url))
        .await
        .expect("request socks5");
    assert_eq!(response.status, 200);
    assert_eq!(socks_hits.load(Ordering::SeqCst), 2);
    assert_eq!(target_hits.load(Ordering::SeqCst), 2);
}
