//! S-7 子集基准（E5）：20 源并发搜索 P50/P95（含 `java.ajax` 源）、CPU 池饱和、取消响应、内存。
//!
//! 纯本地 `MockFetcher`（固定模拟时延），不访问外网，可在任意机器复现：
//! `cargo run -p xy-reader-source --release --example s7_source_bench -- --out <json>`。
//! 所有时间单位 ms；P50/P95 为 20 个源完成耗时的 nearest-rank 分位（按源在批次中的 elapsed_ms）。

mod support;

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use xy_reader_model::{SourceCancel, SourceErrorKind, SourceRequestContext};
use xy_reader_source::*;

use support::*;

fn scenario_twenty_sources() -> Value {
    let mock = MockFetcher::new(1, 15);
    let config = EngineConfig::default();
    let (engine, sync) = build_engine(config.clone(), mock.clone(), true);
    let sources = make_sources(20, true);
    let (result, wall_ms) = run_search(&engine, &sync, &sources, 5_000);
    let outcome = result.expect("20-source batch should succeed");
    let mut stats = stats_from_runs(&outcome);
    stats["wall_ms_from_clock"] = json!(wall_ms);
    stats["config"] = json!({
        "max_inflight_sources": config.max_inflight_sources,
        "max_jobs_per_source": config.max_jobs_per_source,
        "max_requests_per_host": config.max_requests_per_host,
        "cpu_workers": config.cpu_workers,
        "batch_window_ms": config.batch_window_ms,
        "batch_max_items": config.batch_max_items,
    });
    stats["http_requests"] = json!(mock.requests());
    stats["peak_blocking_fetches"] = json!(mock.peak_active());
    stats["ajax_source_item_name"] = json!(outcome
        .items
        .iter()
        .find(|i| i.source_key.ends_with("/src/19"))
        .map(|i| i.name.clone()));
    stats["ajax_enabled"] = json!(true);
    stats["host_request_count"] = json!(engine.scheduler().request_count("mock.local"));
    stats["health_sources"] = json!(engine.health_all().len());
    stats["health_all_success"] = json!(engine
        .health_all()
        .iter()
        .all(|h| h.successes == 1 && h.failures == 0));
    stats
}

fn scenario_cpu_saturation(workers: usize) -> Value {
    let mock = MockFetcher::new(100, 2);
    let config = EngineConfig {
        cpu_workers: workers,
        max_inflight_sources: 8,
        max_jobs_per_source: 2,
        max_requests_per_host: 8,
        batch_window_ms: 80,
        batch_max_items: 8,
        ..EngineConfig::default()
    };
    let (engine, sync) = build_engine(config.clone(), mock.clone(), false);
    let sources = make_sources(20, false);
    let (result, wall_ms) = run_search(&engine, &sync, &sources, 15_000);
    let outcome = result.expect("cpu saturation batch should succeed");
    let mut stats = stats_from_runs(&outcome);
    stats["wall_ms_from_clock"] = json!(wall_ms);
    stats["books_per_source"] = json!(100);
    stats["field_evaluations"] = json!(20 * 100 * 4);
    stats["cpu_workers"] = json!(workers);
    stats["max_inflight_sources"] = json!(config.max_inflight_sources);
    stats["max_requests_per_host"] = json!(config.max_requests_per_host);
    stats["http_requests"] = json!(mock.requests());
    stats["peak_blocking_fetches"] = json!(mock.peak_active());
    stats["host_request_count"] = json!(engine.scheduler().request_count("mock.local"));
    stats["cpu_pool_workers"] = json!(engine.config().cpu_workers);
    stats["saturated_by_design"] = json!(workers == 1);
    stats
}

fn scenario_cancel_response() -> Value {
    let mock = MockFetcher::new(1, 300);
    let config = EngineConfig::default()
        .with_limits(1, 1)
        .with_max_inflight(1);
    let (_engine, sync) = build_engine(config, mock.clone(), false);
    let mut src = bench_source(0, false);
    src.search_url = "http://mock.local/slow".to_string();
    let sources = vec![src];
    let cancel = SourceCancel::new();
    let cancel_thread = cancel.clone();
    let started = Instant::now();
    let canceller = thread::spawn(move || {
        thread::sleep(Duration::from_millis(30));
        let t = Instant::now();
        cancel_thread.cancel();
        t
    });
    let err = sync
        .search_batch(
            &sources,
            "测试",
            SearchBatchOptions {
                page: 1,
                fallback_keys: Vec::new(),
                explore_fallback: false,
                timeout_ms: Some(5_000),
                overall_timeout_ms: None,
            },
            &SourceRequestContext::with_cancel(cancel, 5_000),
        )
        .expect_err("batch should return cancelled");
    let batch_wall_ms = started.elapsed().as_millis() as u64;
    let cancelled_at = canceller.join().expect("canceller thread");
    let response_after_cancel_ms = cancelled_at.elapsed().as_millis() as u64;
    json!({
        "kind": format!("{:?}", err.kind),
        "is_cancelled": err.kind == SourceErrorKind::Cancelled,
        "batch_wall_ms": batch_wall_ms,
        "response_after_cancel_ms": response_after_cancel_ms,
        "slow_fetch_simulated_ms": 300,
        "http_requests_started": mock.requests(),
        "returned_before_slow_fetch_completed": batch_wall_ms < 300,
    })
}

fn main() {
    let out_path = std::env::args().skip_while(|a| a != "--out").nth(1);
    let rss_before = rss_kb();
    let twenty = scenario_twenty_sources();
    let rss_after_twenty = rss_kb();
    let cpu_one = scenario_cpu_saturation(1);
    let cpu_four = scenario_cpu_saturation(4);
    let rss_after_cpu = rss_kb();
    let cancel = scenario_cancel_response();
    let report = json!({
        "schema": "xingyue.s7.source_bench.v1",
        "generated_date": "2026-12-25",
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "platform": format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        "cpu_cores": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        "percentile_method": "nearest-rank over per-source elapsed_ms (from task spawn to result send), sorted ascending; rank=ceil(p/100*n)",
        "transport": "in-process MockFetcher (simulated latency, no network); java.ajax routed through same ScheduledFetcher host gate",
        "twenty_sources_default": twenty,
        "cpu_pool_saturation": {
            "one_worker": cpu_one,
            "four_workers": cpu_four,
        },
        "cancel_response": cancel,
        "memory_rss_kb": {
            "before": rss_before,
            "after_twenty_sources": rss_after_twenty,
            "after_cpu_saturation": rss_after_cpu,
            "delta_twenty_sources": match (rss_before, rss_after_twenty) { (Some(a), Some(b)) => Some(b as i64 - a as i64), _ => None },
            "note": "Linux /proc/self/status VmRSS（含进程运行期分配与惰性线程）；非严格堆上限，仅作子集回归证据"
        },
        "notes": [
            "E1 基线只覆盖规则评估微基准（无 20 源搜索批量基线）；本基准不宣称与旧引擎 20 源数值直接对比。",
            "同机 Host Native/Legacy 主线程耗时对比见 XY-IMPL-037 与 E5 证据文档（同步测试线程、debug 测试构建）。",
            "本文件由 cargo run -p xy-reader-source --release --example s7_source_bench -- --out ... 生成。"
        ]
    });
    let pretty = serde_json::to_string_pretty(&report).expect("serialize report");
    println!("{pretty}");
    if let Some(path) = out_path {
        if let Some(parent) = std::path::Path::new(&path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&path, format!("{pretty}\n")).expect("write report");
    }
}
