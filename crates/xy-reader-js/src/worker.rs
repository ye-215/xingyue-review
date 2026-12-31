//! JS worker：每线程一个长期 `Runtime`，每个 job 新建 `Context`；超时/内存/致命错误后丢弃并重建 Runtime。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use serde_json::Value;
use xy_reader_model::ports::{
    CookieStore, HttpFetcher, JsEvalRequest, JsEvalResponse, RuleBridge, WebPageFetcher,
};
use xy_reader_model::{RuleError, RuleErrorCause};

use crate::job::deadline_after;
use crate::pool::JsPoolConfig;
use crate::runtime_eval;

pub struct Job {
    pub request: JsEvalRequest,
    pub reply: std::sync::mpsc::SyncSender<Result<JsEvalResponse, RuleError>>,
}

#[derive(Clone)]
pub struct Ports {
    pub http: Option<Arc<dyn HttpFetcher>>,
    pub web_page: Option<Arc<dyn WebPageFetcher>>,
    pub check_http: Option<Arc<dyn HttpFetcher>>,
    pub cookies: Option<Arc<dyn CookieStore>>,
    pub rule: Option<Arc<dyn RuleBridge>>,
}

pub struct Counters {
    pub jobs: AtomicU64,
    pub timeouts: AtomicU64,
    pub memory_errors: AtomicU64,
    pub rebuilt: AtomicU64,
    pub cancelled: AtomicU64,
}

pub fn run_worker(
    rx: std::sync::mpsc::Receiver<Job>,
    config: JsPoolConfig,
    ports: Ports,
    counters: Arc<Counters>,
) {
    let mut runtime = new_runtime(config.memory_limit_bytes);
    while let Ok(job) = rx.recv() {
        let started = Instant::now();
        let timeout_ms = match job.request.timeout_ms {
            0 => config.timeout_ms,
            n => n,
        };
        let deadline = deadline_after(timeout_ms);
        let cancel = job.request.cancel.clone();
        let result = run_job(
            &runtime,
            &job.request,
            &ports,
            deadline,
            timeout_ms,
            config.memory_limit_bytes,
        );
        let (mapped, rebuild) = normalize_result(
            result,
            &job.request,
            started,
            deadline,
            timeout_ms,
            cancel.as_ref().map(|c| c.is_cancelled()).unwrap_or(false),
            &counters,
        );
        if rebuild {
            drop(runtime);
            runtime = new_runtime(config.memory_limit_bytes);
            counters.rebuilt.fetch_add(1, Ordering::Relaxed);
        }
        counters.jobs.fetch_add(1, Ordering::Relaxed);
        let _ = job.reply.send(mapped);
    }
}

fn new_runtime(memory_limit_bytes: usize) -> rquickjs::Runtime {
    let rt = rquickjs::Runtime::new().expect("quickjs runtime init");
    let _ = rt.set_memory_limit(memory_limit_bytes.max(256 * 1024));
    let _ = rt.set_max_stack_size(1024 * 1024);
    rt
}

#[allow(clippy::too_many_arguments)]
fn run_job(
    runtime: &rquickjs::Runtime,
    request: &JsEvalRequest,
    ports: &Ports,
    deadline: Instant,
    timeout_ms: u64,
    memory_limit_bytes: usize,
) -> Result<(Value, Vec<String>), String> {
    let _ = memory_limit_bytes;
    runtime_eval::execute(runtime, request, ports, deadline, timeout_ms)
}

fn snapshot(request: &JsEvalRequest) -> String {
    let s = request
        .bindings
        .get("content")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    s.chars().take(2048).collect()
}

fn normalize_result(
    result: Result<(Value, Vec<String>), String>,
    request: &JsEvalRequest,
    started: Instant,
    deadline: Instant,
    timeout_ms: u64,
    user_cancelled: bool,
    counters: &Counters,
) -> (Result<JsEvalResponse, RuleError>, bool) {
    match result {
        Ok((value, logs)) => (Ok(JsEvalResponse { value, logs }), false),
        Err(msg) => {
            let low = msg.to_lowercase();
            let is_cancel = user_cancelled || low.contains("cancelled");
            let is_timeout = !is_cancel
                && (low.contains("interrupt")
                    || low.contains("js_timeout")
                    || Instant::now() >= deadline);
            let is_memory = low.contains("out of memory")
                || low.contains("oom")
                || low.contains("allocation failed")
                || low.contains("memory limit");
            let snippet = snapshot(request);
            if is_cancel {
                counters.cancelled.fetch_add(1, Ordering::Relaxed);
                let e = RuleError::new(
                    request.stage,
                    &request.field,
                    script_snippet(request),
                    RuleErrorCause::Cancelled,
                    format!("js_cancelled: {msg}"),
                    &snippet,
                );
                (Err(e), true)
            } else if is_timeout {
                counters.timeouts.fetch_add(1, Ordering::Relaxed);
                let elapsed = started.elapsed().as_millis();
                let e = RuleError::new(
                    request.stage,
                    &request.field,
                    script_snippet(request),
                    RuleErrorCause::Timeout,
                    format!("js_timeout: exceeded {timeout_ms}ms (elapsed {elapsed}ms)"),
                    &snippet,
                );
                (Err(e), true)
            } else if is_memory {
                counters.memory_errors.fetch_add(1, Ordering::Relaxed);
                let e = RuleError::script(
                    request.stage,
                    &request.field,
                    script_snippet(request),
                    format!("js_memory_limit: {msg}"),
                    &snippet,
                );
                (Err(e), true)
            } else {
                let cause = if low.contains("runtime_new") || low.contains("context_new") {
                    RuleErrorCause::JsUnavailable
                } else {
                    RuleErrorCause::Script
                };
                let e = RuleError::new(
                    request.stage,
                    &request.field,
                    script_snippet(request),
                    cause,
                    msg,
                    &snippet,
                );
                let rebuild = matches!(cause, RuleErrorCause::JsUnavailable);
                (Err(e), rebuild)
            }
        }
    }
}

fn script_snippet(request: &JsEvalRequest) -> String {
    request.script.chars().take(512).collect()
}
