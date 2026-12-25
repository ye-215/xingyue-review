//! E3 线程池/资源上限/隔离/取消测试。

mod support;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::JsEvaluator;
use xy_reader_model::{RuleErrorCause, SourceCancel};

use support::simple;

fn pool(workers: usize, timeout_ms: u64, memory: usize) -> Arc<JsPool> {
    JsPool::new(
        JsPoolConfig {
            workers,
            timeout_ms,
            memory_limit_bytes: memory,
        },
        EnginePorts::none().into_ports(),
    )
}

#[test]
fn runtime_per_worker_context_per_job() {
    let p = pool(4, 3000, 64 * 1024 * 1024);
    assert_eq!(p.worker_count(), 4);
    let r = p
        .eval_sync(simple(
            "globalThis.__leak = (globalThis.__leak || 0) + 1; result = __leak;",
        ))
        .unwrap();
    assert_eq!(r.value, serde_json::json!(1));
    // 每 job 新建 Context：同一 worker/不同 worker 都不会看到上一次的全局变量。
    let r2 = p
        .eval_sync(simple(
            "result = (typeof globalThis.__leak === 'undefined') ? 0 : __leak;",
        ))
        .unwrap();
    assert_eq!(r2.value, serde_json::json!(0));
    // put/get 不跨 job 泄漏。
    let r3 = p
        .eval_sync(simple("java.put('k','secret'); result = java.get('k');"))
        .unwrap();
    assert_eq!(r3.value, serde_json::json!("secret"));
    let r4 = p.eval_sync(simple("result = java.get('k');")).unwrap();
    assert_eq!(r4.value, serde_json::json!(""));
    // 轮询 4 个 worker 连续执行
    for i in 0..12 {
        let r = p.eval_sync(simple(&format!("result = {i};"))).unwrap();
        assert_eq!(r.value, serde_json::json!(i));
    }
}

#[test]
fn default_config_is_4_workers_and_clamped_1_to_6() {
    let d = JsPoolConfig::default();
    assert_eq!(d.workers, 4);
    assert_eq!(d.timeout_ms, 3000);
    let p0 = pool(0, 3000, 64 * 1024 * 1024);
    assert_eq!(p0.worker_count(), 1);
    let p99 = pool(99, 3000, 64 * 1024 * 1024);
    assert_eq!(p99.worker_count(), 6);
}

#[test]
fn timeout_3s_interrupts_dead_loop_and_rebuilds() {
    let p = pool(2, 3000, 64 * 1024 * 1024);
    let t0 = Instant::now();
    let mut req = simple("while(true){}");
    req.timeout_ms = 0; // 使用默认 3000ms
    let err = p.eval_sync(req).unwrap_err();
    let elapsed = t0.elapsed();
    assert_eq!(
        err.cause,
        RuleErrorCause::Timeout,
        "message={}",
        err.message
    );
    assert!(
        err.message.contains("js_timeout"),
        "message={}",
        err.message
    );
    assert!(
        elapsed >= Duration::from_millis(2800),
        "elapsed={elapsed:?}"
    );
    assert!(elapsed < Duration::from_secs(5), "elapsed={elapsed:?}");
    let m = p.metrics();
    assert_eq!(m.timeouts, 1);
    assert!(m.rebuilt_runtimes >= 1, "metrics={m:?}");
    // 超限 worker 后继续可用（Runtime 已重建）
    for _ in 0..6 {
        let r = p.eval_sync(simple("result = 40 + 2;")).unwrap();
        assert_eq!(r.value, serde_json::json!(42));
    }
}

#[test]
fn memory_limit_error_then_rebuild() {
    let p = pool(1, 3000, 2 * 1024 * 1024);
    let err = p
        .eval_sync(simple(
            "let a = []; while(true){ a.push('x'.repeat(1024 * 1024)); }",
        ))
        .unwrap_err();
    let msg = format!("{} | {:?}", err.message, err.cause);
    assert!(
        msg.contains("js_memory_limit") || msg.contains("out of memory") || msg.contains("Script"),
        "{msg}"
    );
    let m = p.metrics();
    assert!(
        m.memory_errors >= 1 || m.rebuilt_runtimes >= 1,
        "metrics={m:?}"
    );
    let r = p.eval_sync(simple("result = 'alive';")).unwrap();
    assert_eq!(r.value, serde_json::json!("alive"));
}

#[test]
fn cancel_interrupts_dead_loop_and_returns_cancelled() {
    let p = pool(1, 3000, 64 * 1024 * 1024);
    let cancel = SourceCancel::new();
    let c2 = cancel.clone();
    let flag = Arc::new(AtomicBool::new(false));
    let f2 = flag.clone();
    let trigger = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(150));
        c2.cancel();
        f2.store(true, Ordering::SeqCst);
    });
    let mut req = simple("while(true){}");
    req.timeout_ms = 5000;
    req.cancel = Some(cancel);
    let t0 = Instant::now();
    let err = p.eval_sync(req).unwrap_err();
    trigger.join().unwrap();
    assert!(flag.load(Ordering::SeqCst));
    assert_eq!(
        err.cause,
        RuleErrorCause::Cancelled,
        "message={}",
        err.message
    );
    assert!(
        t0.elapsed() < Duration::from_secs(2),
        "elapsed={:?}",
        t0.elapsed()
    );
    assert_eq!(p.metrics().cancelled, 1);
    let r = p.eval_sync(simple("result = 'ok';")).unwrap();
    assert_eq!(r.value, serde_json::json!("ok"));
}

#[test]
fn port_future_eval_blocks_until_ready() {
    let p = pool(2, 3000, 64 * 1024 * 1024);
    let req = simple("result = (result && result.x) || 7;");
    let resp = futures_lite_block_on(p.eval(req)).unwrap();
    assert_eq!(resp.value, serde_json::json!(7));
}

fn futures_lite_block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Wake, Waker};
    struct ThreadWaker(std::thread::Thread);
    impl Wake for ThreadWaker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let mut fut = Box::pin(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}

#[test]
fn packages_and_import_class_use_minimal_bridge() {
    let p = pool(1, 3000, 64 * 1024 * 1024);
    let r = p
        .eval_sync(simple(
            "importClass(Packages.java.lang.String); \
             importPackage(Packages.java.util); \
             var L = new Packages.java.util.ArrayList(); L.add('a'); L.add('b'); \
             var M = new Packages.java.util.HashMap(); M.put('k','v'); \
             var im = new JavaImporter(); im.importPackage(Packages.java.util); \
             result = typeof importClass + '|' + typeof importPackage + '|' + L.size() + '|' + M.get('k') + '|' + im.packages.length;",
        ))
        .unwrap();
    assert_eq!(
        r.value,
        serde_json::json!("function|function|2|v|1"),
        "value={:?}",
        r.value
    );
}
