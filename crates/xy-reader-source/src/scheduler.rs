//! 调度器（XY-PLAN-014 E5 / XY-PLAN-013 §5.5）：
//! - 每源作业数与每 host 请求数分离；
//! - 请求许可只包住单次 HTTP fetch（`ScheduledFetcher`），绝不跨等待 JS/子任务持有；
//! - 优先级用现有 `manual_order`/`weight`/`respond_time_ms` 字段，不新造权重体系。

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use xy_reader_model::ports::{HttpFailure, HttpFetcher, JsHttpRequest, JsHttpResponse};
use xy_reader_model::{BookSource, SourceCancel};

use crate::config::EngineConfig;

#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    pub max_inflight_sources: usize,
    pub max_jobs_per_source: usize,
    pub max_requests_per_host: usize,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            max_inflight_sources: 4,
            max_jobs_per_source: 2,
            max_requests_per_host: 8,
        }
    }
}

impl SchedulerConfig {
    pub fn from_engine(config: &EngineConfig) -> Self {
        Self {
            max_inflight_sources: config.max_inflight_sources.max(1),
            max_jobs_per_source: config.max_jobs_per_source.max(1),
            max_requests_per_host: config.max_requests_per_host.max(1),
        }
    }
}

pub async fn wait_cancelled(cancel: &SourceCancel) {
    if cancel.is_cancelled() {
        return;
    }
    let notify = Arc::new(tokio::sync::Notify::new());
    let waiter = notify.clone();
    cancel.on_cancel(Box::new(move || waiter.notify_waiters()));
    if cancel.is_cancelled() {
        return;
    }
    notify.notified().await;
}

pub struct SourceScheduler {
    config: SchedulerConfig,
    inflight: Arc<Semaphore>,
    source_jobs: Mutex<HashMap<String, Arc<Semaphore>>>,
    host_gates: Mutex<HashMap<String, Arc<RequestGate>>>,
    request_events: Mutex<HashMap<String, u64>>,
}

impl SourceScheduler {
    pub fn new(config: SchedulerConfig) -> Arc<Self> {
        let inflight = Arc::new(Semaphore::new(config.max_inflight_sources.max(1)));
        Arc::new(Self {
            config,
            inflight,
            source_jobs: Mutex::new(HashMap::new()),
            host_gates: Mutex::new(HashMap::new()),
            request_events: Mutex::new(HashMap::new()),
        })
    }

    pub fn config(&self) -> &SchedulerConfig {
        &self.config
    }

    /// 全局在途源许可；取消时返回 None。
    pub async fn acquire_inflight(&self, cancel: &SourceCancel) -> Option<OwnedSemaphorePermit> {
        let sem = self.inflight.clone();
        tokio::select! {
            biased;
            _ = wait_cancelled(cancel) => None,
            permit = sem.acquire_owned() => permit.ok(),
        }
    }

    /// 每源作业许可（与请求许可分离）；取消时返回 None。
    pub async fn acquire_job(
        &self,
        source_key: &str,
        cancel: &SourceCancel,
    ) -> Option<OwnedSemaphorePermit> {
        let sem = {
            let mut g = self.source_jobs.lock().unwrap_or_else(|e| e.into_inner());
            g.entry(source_key.to_string())
                .or_insert_with(|| Arc::new(Semaphore::new(self.config.max_jobs_per_source.max(1))))
                .clone()
        };
        tokio::select! {
            biased;
            _ = wait_cancelled(cancel) => None,
            permit = sem.acquire_owned() => permit.ok(),
        }
    }

    pub fn host_gate(&self, host: &str) -> Arc<RequestGate> {
        let mut g = self.host_gates.lock().unwrap_or_else(|e| e.into_inner());
        g.entry(host.to_string())
            .or_insert_with(|| Arc::new(RequestGate::new(self.config.max_requests_per_host.max(1))))
            .clone()
    }

    /// 累计进入 host gate 的请求次数（用于并发/许可测试的轻量观测）。
    pub fn request_count(&self, host: &str) -> u64 {
        self.request_events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(host)
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn note_request(&self, host: &str) {
        let mut g = self
            .request_events
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *g.entry(host.to_string()).or_insert(0) += 1;
    }

    /// 为任意 `HttpFetcher` 套上每 host 请求许可；同步 JS 线程 `java.ajax` 也走同一门。
    pub fn scheduled_fetcher(
        self: &Arc<Self>,
        inner: Arc<dyn HttpFetcher>,
    ) -> Arc<dyn HttpFetcher> {
        Arc::new(ScheduledFetcher {
            inner,
            scheduler: self.clone(),
        })
    }
}

struct GateState {
    active: usize,
}

/// 可阻塞等待的每 host 请求门（std Condvar）：同步 JS 线程与 CPU 线程均可使用。
/// permit 只在单次 HTTP 请求期间存在，返回/取消时立即 Drop。
pub struct RequestGate {
    limit: usize,
    state: Mutex<GateState>,
    cv: Condvar,
}

pub struct GatePermit {
    gate: Arc<RequestGate>,
}

impl RequestGate {
    pub fn new(limit: usize) -> Self {
        Self {
            limit: limit.max(1),
            state: Mutex::new(GateState { active: 0 }),
            cv: Condvar::new(),
        }
    }

    pub fn enter(self: &Arc<Self>, cancel: Option<&SourceCancel>) -> Result<GatePermit, ()> {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(());
            }
            if g.active < self.limit {
                g.active += 1;
                return Ok(GatePermit { gate: self.clone() });
            }
            let (next, _) = self
                .cv
                .wait_timeout(g, Duration::from_millis(5))
                .unwrap_or_else(|e| e.into_inner());
            g = next;
        }
    }

    pub fn active(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).active
    }
}

impl Drop for GatePermit {
    fn drop(&mut self) {
        let mut g = self.gate.state.lock().unwrap_or_else(|e| e.into_inner());
        g.active = g.active.saturating_sub(1);
        self.gate.cv.notify_one();
    }
}

pub struct ScheduledFetcher {
    inner: Arc<dyn HttpFetcher>,
    scheduler: Arc<SourceScheduler>,
}

impl HttpFetcher for ScheduledFetcher {
    fn fetch(
        &self,
        request: &JsHttpRequest,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        let host = host_of(&request.url);
        let gate = self.scheduler.host_gate(&host);
        let _permit = gate.enter(Some(cancel)).map_err(|_| {
            HttpFailure::new(
                xy_reader_model::ports::HttpFailureKind::Cancelled,
                "cancelled",
            )
        })?;
        self.scheduler.note_request(&host);
        self.inner.fetch(request, cancel)
    }
}

/// 轻量 host 提取：scheme://authority/...；解析失败用原始串（仍能限流）。
pub fn host_of(url: &str) -> String {
    let trimmed = url.trim();
    let rest = trimmed
        .split_once("://")
        .map(|(_, tail)| tail)
        .unwrap_or(trimmed);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = authority.rsplit('@').next().unwrap_or(authority);
    host.to_ascii_lowercase()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Content,
    Search,
    Explore,
    Detail,
    Toc,
    Warm,
}

impl JobKind {
    pub fn rank(self) -> u8 {
        match self {
            Self::Content => 0,
            Self::Search | Self::Explore | Self::Detail | Self::Toc => 1,
            Self::Warm => 2,
        }
    }
}

/// 按优先级返回书源下标：阶段（正文>搜索/详情/目录/发现>预热）→ `manual_order` 升序
/// → `weight` 降序 → `respond_time_ms` 升序（0 视为未知排后）→ 名称/URL 字典序。
pub fn priority_order(sources: &[BookSource], kind: JobKind) -> Vec<usize> {
    let mut order: Vec<usize> = (0..sources.len()).collect();
    order.sort_by(|&a, &b| {
        let sa = &sources[a];
        let sb = &sources[b];
        let ra = sa.respond_time_ms.max(1).max(if sa.respond_time_ms <= 0 {
            i64::MAX
        } else {
            sa.respond_time_ms
        });
        let rb = sb.respond_time_ms.max(1).max(if sb.respond_time_ms <= 0 {
            i64::MAX
        } else {
            sb.respond_time_ms
        });
        (
            kind.rank(),
            sa.manual_order,
            std::cmp::Reverse(sa.weight),
            ra,
            &sa.name,
            &sa.source_url,
        )
            .cmp(&(
                kind.rank(),
                sb.manual_order,
                std::cmp::Reverse(sb.weight),
                rb,
                &sb.name,
                &sb.source_url,
            ))
    });
    order
}

/// 记录瞬时等待时长，仅测试/诊断使用。
#[derive(Debug, Clone, Copy)]
pub struct WaitSample {
    pub started: Instant,
    pub waited_ms: u64,
}

impl WaitSample {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            waited_ms: 0,
        }
    }
    pub fn finish(&mut self) {
        self.waited_ms = self.started.elapsed().as_millis() as u64;
    }
}
