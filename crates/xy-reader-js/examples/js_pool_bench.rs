//! E3 压测：1/4/6 worker、每组 1000 次典型 JS job（host md5 + 字符串/正则 + result 回传）。
//! 输出一行 JSON；RSS 取自 `/proc/self/status` 的 VmRSS（进程级近似，非精确分摊）。

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::JsEvalRequest;
use xy_reader_model::RuleStage;

const SCRIPT: &str = "var s = String(src); var r = s.replace(/a/g,'b'); var h = java.md5Encode(r + page); result = h.length + r.length;";
const JOBS: usize = 1000;

fn make_req(i: u64) -> JsEvalRequest {
    let content = format!("<html><body>{}</body></html>", "a".repeat(2048));
    let bindings = json!({
        "content": content, "content_kind": "html", "base_url": "https://bench.test/",
        "source": {"bookSourceUrl": "https://bench.test", "bookSourceName": "bench"},
        "variables": {}, "result": null, "page": i,
    });
    JsEvalRequest::new(SCRIPT, RuleStage::Content, bindings)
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

fn run_pool(workers: usize, callers: usize) -> serde_json::Value {
    let rss_before = rss_mb();
    let p: Arc<JsPool> = JsPool::new(
        JsPoolConfig {
            workers,
            timeout_ms: 3000,
            memory_limit_bytes: 64 * 1024 * 1024,
        },
        EnginePorts::none().into_ports(),
    );
    let rss_after_create = rss_mb();
    for i in 0..50 {
        let _ = p.eval_sync(make_req(i)).unwrap();
    }
    let base = JOBS / callers;
    let rem = JOBS % callers;
    let t = Instant::now();
    let mut handles = Vec::new();
    for tid in 0..callers {
        let pool = p.clone();
        let count = base + usize::from(tid < rem);
        let start = tid * base + tid.min(rem);
        handles.push(std::thread::spawn(move || {
            let mut ds = Vec::with_capacity(count);
            for i in 0..count {
                let j0 = Instant::now();
                let r = pool.eval_sync(make_req((start + i) as u64)).unwrap();
                assert!(r.value.as_i64().unwrap_or(0) > 0);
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
    let jobs_metric = p.metrics().jobs;
    drop(p);
    let rss_after_drop = rss_mb();
    durs.sort();
    let total_ms = wall.as_secs_f64() * 1000.0;
    json!({
        "workers": workers, "callers": callers, "jobs": durs.len(), "pool_jobs_metric": jobs_metric,
        "wall_ms": total_ms, "ops_per_sec": durs.len() as f64 / wall.as_secs_f64(),
        "avg_ms": durs.iter().map(|d| d.as_secs_f64() * 1000.0).sum::<f64>() / durs.len() as f64,
        "p50_ms": pct(&durs, 0.50), "p95_ms": pct(&durs, 0.95), "p99_ms": pct(&durs, 0.99), "max_ms": pct(&durs, 1.0),
        "rss_mb": {"before": rss_before, "after_create": rss_after_create, "after_run": rss_after_run, "after_drop": rss_after_drop}
    })
}

fn main() {
    let runs = vec![run_pool(1, 1), run_pool(4, 4), run_pool(6, 6)];
    println!(
        "{}",
        json!({"scene": "js_pure_1000_jobs_each", "runs": runs})
    );
}
