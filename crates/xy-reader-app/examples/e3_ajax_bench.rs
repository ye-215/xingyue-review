//! E3 压测（E4 已切到 `xy-reader-net`）：含 `java.ajax` 的 JS 源经 `NetHttpFetcher` 走本地回环 HTTP。
//! 4/6 worker 各 1000 次；输出一行 JSON（含吞吐、延迟分位与进程 VmRSS 近似）。

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use xy_reader_app::engine_adapters::{NetHttpFetcher, SharedCookieStore};
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::JsEvalRequest;
use xy_reader_model::RuleStage;
use xy_reader_net::{NetClient, NetConfig};

const SCRIPT: &str = "var s = java.ajax('__ADDR__/api?i=' + page); result = s.length;";
const JOBS: usize = 1000;
const WARMUP: usize = 20;

fn serve_loopback(total: usize) -> String {
    let listener = Arc::new(TcpListener::bind("127.0.0.1:0").unwrap());
    let addr = listener.local_addr().unwrap();
    let served = Arc::new(AtomicUsize::new(0));
    for _ in 0..4 {
        let l = listener.clone();
        let s = served.clone();
        std::thread::spawn(move || loop {
            let Ok((stream, _)) = l.accept() else { break };
            if s.fetch_add(1, Ordering::SeqCst) >= total {
                break;
            }
            std::thread::spawn(move || handle(stream));
        });
    }
    format!("http://{addr}")
}

fn handle(mut stream: TcpStream) {
    let mut buf = [0u8; 4096];
    let _ = stream.read(&mut buf);
    let body = b"{\"ok\":true,\"items\":[1,2,3]}";
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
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

fn pct(sorted: &[Duration], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)].as_secs_f64() * 1000.0
}

fn req(addr: &str, i: u64) -> JsEvalRequest {
    let script = SCRIPT.replace("__ADDR__", addr);
    JsEvalRequest::new(
        script,
        RuleStage::Content,
        json!({
            "content": "", "content_kind": "html", "base_url": format!("{addr}/"),
            "source": {"bookSourceUrl": addr}, "variables": {}, "result": null, "page": i,
        }),
    )
}

fn run(workers: usize, addr: &str) -> serde_json::Value {
    let rss_before = rss_mb();
    let store = Arc::new(SharedCookieStore::new());
    let net = NetClient::new(NetConfig::default(), store.clone()).unwrap();
    let fetcher = Arc::new(NetHttpFetcher::new(net).unwrap());
    let pool: Arc<JsPool> = JsPool::new(
        JsPoolConfig {
            workers,
            timeout_ms: 3000,
            memory_limit_bytes: 64 * 1024 * 1024,
        },
        EnginePorts {
            check_http: None,
            http: Some(fetcher),
            cookies: Some(store),
            rule: None,
            web_page: None,
        }
        .into_ports(),
    );
    let rss_after_create = rss_mb();
    for i in 0..WARMUP as u64 {
        let v = pool.eval_sync(req(addr, i)).unwrap();
        assert!(
            v.value.as_i64().unwrap_or(0) > 0,
            "warmup value={:?}",
            v.value
        );
    }
    let callers = workers;
    let base = JOBS / callers;
    let rem = JOBS % callers;
    let t = Instant::now();
    let mut handles = Vec::new();
    for tid in 0..callers {
        let p = pool.clone();
        let a = addr.to_string();
        let count = base + usize::from(tid < rem);
        let start = tid * base + tid.min(rem);
        handles.push(std::thread::spawn(move || {
            let mut ds = Vec::with_capacity(count);
            for i in 0..count {
                let j0 = Instant::now();
                let v = p.eval_sync(req(&a, (start + i) as u64)).unwrap();
                assert!(v.value.as_i64().unwrap_or(0) > 0, "value={:?}", v.value);
                ds.push(j0.elapsed());
            }
            ds
        }));
    }
    let mut durs = Vec::with_capacity(JOBS);
    for h in handles {
        durs.extend(h.join().unwrap());
    }
    let wall = t.elapsed();
    let rss_after_run = rss_mb();
    let metrics = pool.metrics().jobs;
    drop(pool);
    let rss_after_drop = rss_mb();
    durs.sort();
    json!({
        "workers": workers, "callers": callers, "jobs": durs.len(), "pool_jobs_metric": metrics,
        "wall_ms": wall.as_secs_f64() * 1000.0, "ops_per_sec": durs.len() as f64 / wall.as_secs_f64(),
        "avg_ms": durs.iter().map(|d| d.as_secs_f64() * 1000.0).sum::<f64>() / durs.len() as f64,
        "p50_ms": pct(&durs, 0.50), "p95_ms": pct(&durs, 0.95), "p99_ms": pct(&durs, 0.99), "max_ms": pct(&durs, 1.0),
        "rss_mb": {"before": rss_before, "after_create": rss_after_create, "after_run": rss_after_run, "after_drop": rss_after_drop}
    })
}

fn main() {
    let total = 2 * (WARMUP + JOBS) + 8;
    let addr = serve_loopback(total);
    // 让监听线程先就绪（accept 已阻塞）。
    std::thread::sleep(Duration::from_millis(50));
    let runs = vec![run(4, &addr), run(6, &addr)];
    println!(
        "{}",
        json!({"scene": "js_ajax_loopback_1000_jobs_each", "runs": runs})
    );
}
