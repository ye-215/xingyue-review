//! S-5a 基准：本地回环 HTTP/2（h2c，prior knowledge）+ Brotli 响应 vs HTTP/1.1 明文基线。
//! 使用真实 `NetClient::fetch`（reqwest 0.12 + tokio + brotli 解码）；输出一行 JSON 供证据归档。
//! 说明：回环用 h2c 隔离 TLS 证书变量，HTTP/2 帧与 Brotli 解码路径与 HTTPS ALPN h2 相同。

use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use xy_reader_model::SourceCancel;
use xy_reader_net::{NetClient, NetConfig, NetRequest, RetryPolicy};

const WARMUP: usize = 50;
const REQUESTS: usize = 1000;
const CONCURRENCY: usize = 8;

fn plain_body() -> Vec<u8> {
    let item = "<li class=\"b\"><a href=\"/book/12345\">星阅测试书籍标题一二三四五六七八九十</a><span>作者：测试</span></li>";
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>bench</title></head><body><ul>{}</ul></body></html>",
        item.repeat(20)
    )
    .into_bytes()
}

fn brotli_compress(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut writer = brotli::CompressorWriter::new(&mut out, 4096, 4, 22);
        writer.write_all(input).expect("brotli compress");
    }
    out
}

async fn run_h2_server(compressed: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind h2");
    let addr = listener.local_addr().expect("addr");
    let payload = Bytes::from(compressed);
    tokio::spawn(async move {
        loop {
            let Ok((socket, _)) = listener.accept().await else {
                break;
            };
            let payload = payload.clone();
            tokio::spawn(async move {
                let Ok(mut conn) = h2::server::handshake(socket).await else {
                    return;
                };
                while let Some(Ok((_req, mut respond))) = conn.accept().await {
                    let response = http::Response::builder()
                        .status(200)
                        .header("content-type", "text/html; charset=utf-8")
                        .header("content-encoding", "br")
                        .header("content-length", payload.len())
                        .body(())
                        .expect("h2 response");
                    if let Ok(mut send) = respond.send_response(response, false) {
                        let _ = send.send_data(payload.clone(), true);
                    }
                }
            });
        }
    });
    format!("http://{addr}")
}

async fn handle_h1(mut stream: TcpStream, body: Arc<Vec<u8>>) {
    let mut buf = [0u8; 4096];
    let _ = stream.read(&mut buf).await;
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body.as_slice()).await;
    let _ = stream.flush().await;
}

async fn run_h1_server(body: Arc<Vec<u8>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind h1");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                break;
            };
            let body = body.clone();
            tokio::spawn(handle_h1(stream, body));
        }
    });
    format!("http://{addr}")
}

fn rss_mb() -> f64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb: f64 = rest
                .split_whitespace()
                .next()
                .unwrap_or("0")
                .parse()
                .unwrap_or(0.0);
            return kb / 1024.0;
        }
    }
    0.0
}

fn percentile(sorted: &[Duration], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (((sorted.len() - 1) as f64) * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)].as_secs_f64() * 1000.0
}

async fn run_scene(
    label: &str,
    addr: &str,
    expected_len: usize,
    config: NetConfig,
) -> serde_json::Value {
    let (client, _store) = NetClient::new_with_cookies(config).expect("client");
    let cancel = SourceCancel::new();
    let mut request = NetRequest::get(format!("{addr}/bench"));
    request.options.retry = Some(RetryPolicy::single());

    for i in 0..WARMUP {
        request.url = format!("{addr}/bench?w={i}");
        let resp = client.fetch(&request, &cancel).await.expect("warmup");
        assert_eq!(resp.text.len(), expected_len);
    }
    let rss_before = rss_mb();
    let started = Instant::now();
    let mut tasks = Vec::new();
    for worker in 0..CONCURRENCY {
        let client = client.clone();
        let cancel = cancel.clone();
        let base = addr.to_string();
        let count = REQUESTS / CONCURRENCY;
        tasks.push(tokio::spawn(async move {
            let mut latencies = Vec::with_capacity(count);
            for i in 0..count {
                let req = NetRequest::get(format!("{base}/bench?c={worker}&i={i}"))
                    .with_header("Accept-Encoding", "br, gzip");
                let t0 = Instant::now();
                let resp = client.fetch(&req, &cancel).await.expect("bench request");
                latencies.push(t0.elapsed());
                assert_eq!(resp.status, 200);
                assert_eq!(resp.text.len(), expected_len);
            }
            latencies
        }));
    }
    let mut latencies = Vec::with_capacity(REQUESTS);
    for task in tasks {
        latencies.extend(task.await.expect("worker join"));
    }
    let wall = started.elapsed();
    let rss_after = rss_mb();
    latencies.sort();
    json!({
        "scene": label,
        "requests": latencies.len(),
        "warmup": WARMUP,
        "concurrency": CONCURRENCY,
        "wall_ms": wall.as_secs_f64() * 1000.0,
        "ops_per_sec": latencies.len() as f64 / wall.as_secs_f64(),
        "avg_ms": latencies.iter().map(|d| d.as_secs_f64() * 1000.0).sum::<f64>() / latencies.len() as f64,
        "p50_ms": percentile(&latencies, 0.50),
        "p95_ms": percentile(&latencies, 0.95),
        "p99_ms": percentile(&latencies, 0.99),
        "max_ms": percentile(&latencies, 1.0),
        "rss_mb": {"before": rss_before, "after": rss_after},
    })
}

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(async {
        let plain = plain_body();
        let compressed = brotli_compress(&plain);
        let expected_len = plain.len();
        let h2_addr = run_h2_server(compressed.clone()).await;
        let h1_addr = run_h1_server(Arc::new(plain.clone())).await;
        tokio::time::sleep(Duration::from_millis(30)).await;

        let h2_config = NetConfig {
            http2_prior_knowledge: true,
            ..NetConfig::default()
        };
        let h2 = run_scene("h2c_br", &h2_addr, expected_len, h2_config).await;
        let h1 = run_scene("h1_identity", &h1_addr, expected_len, NetConfig::default()).await;

        println!(
            "{}",
            json!({
                "scene": "s5a_loopback_h2_br_vs_h1",
                "note": "h2c prior-knowledge over loopback isolates HTTP/2 + Brotli decode (TLS ALPN path shares same h2/br stack); h1 identity is baseline",
                "payload_plain_bytes": plain.len(),
                "payload_brotli_bytes": compressed.len(),
                "runs": [h2, h1],
            })
        );
    });
}
