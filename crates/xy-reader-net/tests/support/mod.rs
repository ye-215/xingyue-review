#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// 仅本机回环的 HTTP/1.1 测试服务器：按连接顺序处理固定次数请求，记录完整请求文本。
pub struct TestServer {
    pub port: u16,
    pub requests: Arc<Mutex<Vec<String>>>,
    join: Option<JoinHandle<()>>,
}

impl TestServer {
    pub fn spawn<F>(connections: usize, handler: F) -> Self
    where
        F: Fn(usize, &str) -> (Duration, Vec<u8>) + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let port = listener.local_addr().expect("local addr").port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = requests.clone();
        let join = std::thread::spawn(move || {
            let handler = Arc::new(handler);
            for index in 0..connections {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                stream.set_read_timeout(Some(Duration::from_secs(3))).ok();
                let mut buf = vec![0u8; 16 * 1024];
                let mut text = String::new();
                loop {
                    let n = stream.read(&mut buf).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    text.push_str(&String::from_utf8_lossy(&buf[..n]));
                    if text.contains("\r\n\r\n") {
                        break;
                    }
                }
                recorded
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(text.clone());
                let (delay, response) = handler(index, &text);
                if !delay.is_zero() {
                    std::thread::sleep(delay);
                }
                let _ = stream.write_all(&response);
                let _ = stream.flush();
            }
        });
        Self {
            port,
            requests,
            join: Some(join),
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{}", self.port, path)
    }

    pub fn requests(&self) -> Vec<String> {
        self.requests
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

pub fn response(status: u16, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        403 => "Forbidden",
        429 => "Too Many Requests",
        503 => "Service Unavailable",
        _ => "Status",
    };
    let mut out = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    out.push_str("\r\n");
    let mut bytes = out.into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

pub fn header_value(request: &str, name: &str) -> Option<String> {
    let prefix = format!("{}:", name.to_ascii_lowercase());
    request.lines().find_map(|line| {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with(&prefix) {
            Some(line[name.len() + 1..].trim().to_string())
        } else {
            None
        }
    })
}

pub fn header_count(request: &str, name: &str) -> usize {
    let prefix = format!("{}:", name.to_ascii_lowercase());
    request
        .lines()
        .filter(|line| line.to_ascii_lowercase().starts_with(&prefix))
        .count()
}

pub fn request_line(request: &str) -> &str {
    request.lines().next().unwrap_or("")
}
