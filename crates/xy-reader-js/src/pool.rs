//! `JsPool`：固定 worker 线程（默认 4，可配 1–6），每线程 Runtime、每 job 新 Context。
//! 提供 `JsEvaluator` 端口实现、指标与取消；worker 内部在超时/内存/致命错误后重建 Runtime。

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use xy_reader_model::ports::{
    BoxFuture, CookieStore, HttpFetcher, JsEvalRequest, JsEvalResponse, JsEvaluator, RuleBridge,
    WebPageFetcher,
};
use xy_reader_model::{RuleError, RuleErrorCause};

use crate::worker::{run_worker, Counters, Job, Ports};

#[derive(Debug, Clone)]
pub struct JsPoolConfig {
    pub workers: usize,
    pub timeout_ms: u64,
    pub memory_limit_bytes: usize,
}

/// 桌面档 4 / 低配档 2（`XY-ARCH-011 §1.1`，保留 `XY-ADR-0013` 每线程 Runtime/每 job Context）。
pub const JS_POOL_DESKTOP_WORKERS: usize = 4;
pub const JS_POOL_LOW_MEMORY_WORKERS: usize = 2;

impl JsPoolConfig {
    pub fn for_low_memory(low_memory: bool) -> Self {
        Self {
            workers: if low_memory {
                JS_POOL_LOW_MEMORY_WORKERS
            } else {
                JS_POOL_DESKTOP_WORKERS
            },
            ..Self::default()
        }
    }
}

impl Default for JsPoolConfig {
    fn default() -> Self {
        Self {
            workers: 4,
            timeout_ms: 3000,
            memory_limit_bytes: 64 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JsPoolMetrics {
    pub jobs: u64,
    pub timeouts: u64,
    pub memory_errors: u64,
    pub rebuilt_runtimes: u64,
    pub cancelled: u64,
}

struct PoolInner {
    config: JsPoolConfig,
    senders: Mutex<Vec<std::sync::mpsc::Sender<Job>>>,
    handles: Mutex<Vec<JoinHandle<()>>>,
    next: AtomicUsize,
    counters: Arc<Counters>,
}

impl Drop for PoolInner {
    fn drop(&mut self) {
        if let Ok(mut s) = self.senders.lock() {
            s.clear();
        }
        if let Ok(mut h) = self.handles.lock() {
            for handle in h.drain(..) {
                let _ = handle.join();
            }
        }
    }
}

#[derive(Clone)]
pub struct JsPool {
    inner: Arc<PoolInner>,
}

impl JsPool {
    /// 创建线程池。默认 4 worker（可配 1–6）；端口均可选，缺失时对应 host API 返回明确错误。
    pub fn new(mut config: JsPoolConfig, ports: Ports) -> Arc<Self> {
        config.workers = config.workers.clamp(1, 6);
        if config.timeout_ms == 0 {
            config.timeout_ms = 3000;
        }
        if config.memory_limit_bytes < 256 * 1024 {
            config.memory_limit_bytes = 64 * 1024 * 1024;
        }
        let counters = Arc::new(Counters {
            jobs: AtomicU64::new(0),
            timeouts: AtomicU64::new(0),
            memory_errors: AtomicU64::new(0),
            rebuilt: AtomicU64::new(0),
            cancelled: AtomicU64::new(0),
        });
        let mut senders = Vec::with_capacity(config.workers);
        let mut handles = Vec::with_capacity(config.workers);
        for i in 0..config.workers {
            let (tx, rx) = std::sync::mpsc::channel::<Job>();
            senders.push(tx);
            let cfg = config.clone();
            let ports = ports.clone();
            let counters = counters.clone();
            let name = format!("xy-reader-js-{i}");
            let handle = std::thread::Builder::new()
                .name(name)
                .spawn(move || run_worker(rx, cfg, ports, counters))
                .expect("spawn xy-reader-js worker");
            handles.push(handle);
        }
        Arc::new(Self {
            inner: Arc::new(PoolInner {
                config,
                senders: Mutex::new(senders),
                handles: Mutex::new(handles),
                next: AtomicUsize::new(0),
                counters,
            }),
        })
    }

    pub fn metrics(&self) -> JsPoolMetrics {
        let c = &self.inner.counters;
        JsPoolMetrics {
            jobs: c.jobs.load(Ordering::Relaxed),
            timeouts: c.timeouts.load(Ordering::Relaxed),
            memory_errors: c.memory_errors.load(Ordering::Relaxed),
            rebuilt_runtimes: c.rebuilt.load(Ordering::Relaxed),
            cancelled: c.cancelled.load(Ordering::Relaxed),
        }
    }

    pub fn worker_count(&self) -> usize {
        self.inner.config.workers
    }

    /// 同步求值（供 `JsEvaluator` 与测试直接调用）：提交到轮询 worker 并等待结果。
    pub fn eval_sync(&self, request: JsEvalRequest) -> Result<JsEvalResponse, RuleError> {
        let timeout_ms = if request.timeout_ms == 0 {
            self.inner.config.timeout_ms
        } else {
            request.timeout_ms
        };
        let (tx, rx) = sync_channel(1);
        let idx = {
            let n = self.inner.config.workers;
            self.inner.next.fetch_add(1, Ordering::Relaxed) % n
        };
        let sender = {
            let guard = self.inner.senders.lock().expect("js pool senders lock");
            guard.get(idx).cloned()
        };
        let Some(sender) = sender else {
            return Err(unavailable(&request, "js_pool_closed: no worker sender"));
        };
        if sender
            .send(Job {
                request: request.clone(),
                reply: tx,
            })
            .is_err()
        {
            return Err(unavailable(&request, "js_pool_closed: worker exited"));
        }
        match rx.recv_timeout(Duration::from_millis(timeout_ms.saturating_add(2000))) {
            Ok(result) => result,
            Err(_) => Err(RuleError::new(
                request.stage,
                &request.field,
                script_fragment(&request),
                RuleErrorCause::Timeout,
                format!("js_timeout: worker reply timed out after {timeout_ms}ms"),
                &snippet(&request),
            )),
        }
    }
}

impl JsEvaluator for JsPool {
    fn eval<'a>(
        &'a self,
        request: JsEvalRequest,
    ) -> BoxFuture<'a, Result<JsEvalResponse, RuleError>> {
        let result = self.eval_sync(request);
        Box::pin(async move { result })
    }
}

fn unavailable(request: &JsEvalRequest, message: &str) -> RuleError {
    RuleError::new(
        request.stage,
        &request.field,
        script_fragment(request),
        RuleErrorCause::JsUnavailable,
        message,
        &snippet(request),
    )
}

fn script_fragment(request: &JsEvalRequest) -> String {
    request.script.chars().take(512).collect()
}

fn snippet(request: &JsEvalRequest) -> String {
    request
        .bindings
        .get("content")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .take(2048)
        .collect()
}

/// 组合端口（Host 过渡适配与测试用）。
#[derive(Clone)]
pub struct EnginePorts {
    pub http: Option<Arc<dyn HttpFetcher>>,
    /// 校验专用 HTTP 端口（P6-05）：`JsRequestClass::Check` 的 `java.ajax` 必须走 Check host gate 2；
    /// 未提供时回退 `http`（仅兼容旧测试/装配，生产装配必须注入）。
    pub check_http: Option<Arc<dyn HttpFetcher>>,
    pub cookies: Option<Arc<dyn CookieStore>>,
    pub rule: Option<Arc<dyn RuleBridge>>,
    /// WebView 页面执行端口（`XY-ADR-0021`）：None 时 `java.webView*` 显式 unavailable。
    pub web_page: Option<Arc<dyn WebPageFetcher>>,
}

impl EnginePorts {
    pub fn none() -> Self {
        Self {
            http: None,
            check_http: None,
            cookies: None,
            rule: None,
            web_page: None,
        }
    }

    pub fn into_ports(self) -> Ports {
        Ports {
            http: self.http,
            check_http: self.check_http,
            cookies: self.cookies,
            rule: self.rule,
            web_page: self.web_page,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_pool_tier_workers_are_4_desktop_and_2_low_memory() {
        assert_eq!(JsPoolConfig::for_low_memory(false).workers, 4);
        assert_eq!(JsPoolConfig::for_low_memory(true).workers, 2);
        assert_eq!(JsPoolConfig::default().workers, 4);
        assert_eq!(JsPoolConfig::default().timeout_ms, 3000);
        assert_eq!(JsPoolConfig::default().memory_limit_bytes, 64 * 1024 * 1024);
    }
}
