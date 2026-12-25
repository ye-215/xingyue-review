//! S-2 Spike：rquickjs 0.13 的 Context 创建成本、每 job 新 Context vs 持久 Context、
//! 多线程吞吐、`put/get` 隔离探针与模拟 `java.ajax` 并发（XY-PLAN-014 E1 / XY-ADR-0013）。
//!
//! 运行：cargo run --release --example s2_ctx_bench --manifest-path spikes/s6-rquickjs013/Cargo.toml

use rquickjs::{Context, Runtime};
use std::sync::mpsc;
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

const AJAX_SLEEP_MS: u64 = 20;
const JOBS_PER_THREAD: usize = 400;

fn now_us(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e6
}

fn bench_runtime_new(n: usize) -> f64 {
    let t = Instant::now();
    for _ in 0..n {
        let rt = Runtime::new().unwrap();
        std::hint::black_box(&rt);
    }
    now_us(t) / n as f64
}

fn bench_context_full(rt: &Runtime, n: usize) -> f64 {
    let t = Instant::now();
    for _ in 0..n {
        let c = Context::full(rt).unwrap();
        std::hint::black_box(&c);
    }
    now_us(t) / n as f64
}

const JOB_JS: &str = r#"(function(){
  let s = 0;
  for (let i = 0; i < 200; i++) { s += i * 3; }
  return s;
})()"#;

fn run_jobs_new_context(rt: &Runtime, n: usize) -> f64 {
    let t = Instant::now();
    for _ in 0..n {
        let ctx = Context::full(rt).unwrap();
        ctx.with(|ctx| {
            let v: i32 = ctx.eval(JOB_JS).unwrap();
            std::hint::black_box(v);
        });
    }
    now_us(t) / n as f64
}

fn run_jobs_persistent_context(rt: &Runtime, n: usize) -> f64 {
    let ctx = Context::full(rt).unwrap();
    let t = Instant::now();
    for _ in 0..n {
        ctx.with(|ctx| {
            let v: i32 = ctx.eval(JOB_JS).unwrap();
            std::hint::black_box(v);
        });
    }
    now_us(t) / n as f64
}

fn isolation_probe() -> (bool, bool) {
    let rt = Runtime::new().unwrap();
    // A) 每 job 新 Context
    let ctx1 = Context::full(&rt).unwrap();
    ctx1.with(|ctx| ctx.eval::<(), _>("globalThis.__leak = 42;").unwrap());
    let ctx2 = Context::full(&rt).unwrap();
    let leaked_new = ctx2.with(|ctx| ctx.eval::<bool, _>("globalThis.__leak === 42").unwrap());
    // B) 持久 Context 复用
    let ctxp = Context::full(&rt).unwrap();
    ctxp.with(|ctx| ctx.eval::<(), _>("globalThis.__leak = 42;").unwrap());
    let leaked_persist = ctxp.with(|ctx| ctx.eval::<bool, _>("globalThis.__leak === 42").unwrap());
    (leaked_new, leaked_persist)
}

/// 更直接的 ajax 模拟：每线程固定 n 个 job，返回最大耗时（墙钟近似）。
fn ajax_sim_clean(threads: usize, total_jobs: usize) -> f64 {
    let jobs_per = total_jobs / threads;
    let rem = total_jobs % threads;
    let barrier = Arc::new(Barrier::new(threads + 1));
    let (res_tx, res_rx) = mpsc::channel::<f64>();
    let mut handles = Vec::new();
    for t in 0..threads {
        let n = jobs_per + if t < rem { 1 } else { 0 };
        let b = barrier.clone();
        let rtx = res_tx.clone();
        handles.push(std::thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            let ctx = Context::full(&rt).unwrap();
            ctx.with(|ctx| {
                let f = rquickjs::Function::new(ctx.clone(), move || {
                    std::thread::sleep(Duration::from_millis(AJAX_SLEEP_MS));
                    7i32
                })
                .unwrap();
                ctx.globals().set("hostAjax", f).unwrap();
                let js = "(function(){ let v = 0; for (let i = 0; i < 1; i++) { v = hostAjax(); } return v; })()";
                b.wait();
                let start = Instant::now();
                for _ in 0..n {
                    let v: i32 = ctx.eval(js).unwrap();
                    std::hint::black_box(v);
                }
                rtx.send(start.elapsed().as_secs_f64() * 1000.0).unwrap();
            });
        }));
    }
    drop(res_tx);
    barrier.wait();
    let mut max_ms = 0.0f64;
    for x in res_rx {
        if x > max_ms {
            max_ms = x;
        }
    }
    for h in handles {
        h.join().unwrap();
    }
    max_ms
}

fn thread_scaling(threads: usize) -> (f64, f64) {
    let barrier = Arc::new(Barrier::new(threads + 1));
    let (res_tx, res_rx) = mpsc::channel::<f64>();
    let mut handles = Vec::new();
    for _ in 0..threads {
        let b = barrier.clone();
        let rtx = res_tx.clone();
        handles.push(std::thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            let ctx_template = Context::full(&rt).unwrap();
            let n = JOBS_PER_THREAD;
            // warmup
            ctx_template.with(|ctx| {
                let _: i32 = ctx.eval(JOB_JS).unwrap();
            });
            drop(ctx_template);
            b.wait();
            let start = Instant::now();
            for _ in 0..n {
                let ctx = Context::full(&rt).unwrap();
                ctx.with(|ctx| {
                    let v: i32 = ctx.eval(JOB_JS).unwrap();
                    std::hint::black_box(v);
                });
            }
            rtx.send(start.elapsed().as_secs_f64() * 1000.0).unwrap();
        }));
    }
    drop(res_tx);
    barrier.wait();
    let mut max_ms = 0.0f64;
    let mut sum = 0.0;
    let mut cnt = 0;
    for x in res_rx {
        sum += x;
        cnt += 1;
        if x > max_ms {
            max_ms = x;
        }
    }
    for h in handles {
        h.join().unwrap();
    }
    let total_jobs = (cnt * JOBS_PER_THREAD) as f64;
    let jobs_per_s = total_jobs / (max_ms / 1000.0);
    let _ = sum;
    (max_ms, jobs_per_s)
}

fn main() {
    let n_rt = 200;
    let n_ctx = 2000;
    let n_jobs = 1000;

    let rt = Runtime::new().unwrap();
    let runtime_new_us = bench_runtime_new(n_rt);
    let context_full_us = bench_context_full(&rt, n_ctx);
    let job_new_ctx_us = run_jobs_new_context(&rt, n_jobs);
    let job_persist_ctx_us = run_jobs_persistent_context(&rt, n_jobs);
    let (leak_new, leak_persist) = isolation_probe();

    let (t1_ms, jobs1) = thread_scaling(1);
    let (t4_ms, jobs4) = thread_scaling(4);
    let (t6_ms, jobs6) = thread_scaling(6);
    let ajax1 = ajax_sim_clean(1, 8);
    let ajax4 = ajax_sim_clean(4, 8);
    let ajax6 = ajax_sim_clean(6, 8);

    println!("{{");
    println!("  \"spike\": \"S-2\",");
    println!("  \"rquickjs\": \"0.13.0\",");
    println!("  \"runtime_new_mean_us\": {runtime_new_us:.1},");
    println!("  \"context_full_mean_us\": {context_full_us:.1},");
    println!("  \"job_new_context_mean_us\": {job_new_ctx_us:.1},");
    println!("  \"job_persistent_context_mean_us\": {job_persist_ctx_us:.1},");
    println!("  \"context_share_of_new_job_pct\": {:.1},", context_full_us / job_new_ctx_us * 100.0);
    println!("  \"persistent_vs_new_ratio\": {:.2},", job_persist_ctx_us / job_new_ctx_us);
    println!("  \"isolation_global_leak_new_context\": {leak_new},");
    println!("  \"isolation_global_leak_persistent_context\": {leak_persist},");
    println!("  \"job_js\": \"for(0..200) sum; single eval\",");
    println!("  \"threads_scaling\": {{ \"1\": {{\"wall_ms\": {t1_ms:.1}, \"jobs_per_s\": {jobs1:.0}}}, \"4\": {{\"wall_ms\": {t4_ms:.1}, \"jobs_per_s\": {jobs4:.0}}}, \"6\": {{\"wall_ms\": {t6_ms:.1}, \"jobs_per_s\": {jobs6:.0}}} }},");
    println!("  \"ajax_sim_8jobs_20ms\": {{ \"1_thread_ms\": {ajax1:.1}, \"4_threads_ms\": {ajax4:.1}, \"6_threads_ms\": {ajax6:.1} }}");
    println!("}}");
}