//! 调度器（XY-PLAN-014 E5 / XY-PLAN-013 §5.5）：
//! - 每源作业数与每 host 请求数分离；
//! - 请求许可只包住单次 HTTP fetch（`ScheduledFetcher`），绝不跨等待 JS/子任务持有；
//! - 优先级用现有 `manual_order`/`weight`/`respond_time_ms` 字段，不新造权重体系。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use xy_reader_model::ports::HttpFetcher;
use xy_reader_model::{BookSource, SourceCancel};

use crate::config::EngineConfig;
use crate::policy;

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
            // 旧字段保留兼容：搜索 host gate 映射到 ADR-0020 的 5（显式更小值如测试 limit=1 保持）。
            max_requests_per_host: config.max_requests_per_host.max(1),
        }
    }

    pub fn search_host_gate(&self) -> usize {
        self.max_requests_per_host
            .max(1)
            .min(policy::SEARCH_HOST_GATE)
    }
}

/// 请求类别配额（`XY-ADR-0020 §3.9`）：搜索/换源共用 host 5，校验独立 host 2，下载 host 1。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestClass {
    Search,
    Check,
    Download,
    Interactive,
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
    host_gates: Mutex<HashMap<(RequestClass, String), Arc<RequestGate>>>,
    request_events: Mutex<HashMap<String, u64>>,
    /// 非交互请求全局门：48 = 64 - 16，为交互类保留 16 个总在途配额。
    background_requests: Arc<RequestGate>,
    /// 交互请求全局门：64 硬上限。
    interactive_requests: Arc<RequestGate>,
}

impl SourceScheduler {
    pub fn new(config: SchedulerConfig) -> Arc<Self> {
        let inflight = Arc::new(Semaphore::new(config.max_inflight_sources.max(1)));
        let background_limit = policy::GLOBAL_NETWORK_MAX_IN_FLIGHT
            .saturating_sub(policy::INTERACTIVE_NETWORK_RESERVED)
            .max(1);
        Arc::new(Self {
            config,
            inflight,
            source_jobs: Mutex::new(HashMap::new()),
            host_gates: Mutex::new(HashMap::new()),
            request_events: Mutex::new(HashMap::new()),
            background_requests: Arc::new(RequestGate::new(background_limit)),
            interactive_requests: Arc::new(RequestGate::new(
                policy::GLOBAL_NETWORK_MAX_IN_FLIGHT.max(1),
            )),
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
        self.host_gate_for(RequestClass::Search, host)
    }

    pub fn host_gate_for(&self, class: RequestClass, host: &str) -> Arc<RequestGate> {
        let limit = match class {
            RequestClass::Search => self.config.search_host_gate(),
            RequestClass::Check => policy::CHECK_HOST_GATE,
            RequestClass::Download => policy::DOWNLOAD_HOST_GATE,
            RequestClass::Interactive => self.config.max_requests_per_host.max(1),
        };
        let mut g = self.host_gates.lock().unwrap_or_else(|e| e.into_inner());
        g.entry((class, host.to_string()))
            .or_insert_with(|| Arc::new(RequestGate::new(limit)))
            .clone()
    }

    pub(crate) fn global_request_gate(&self, class: RequestClass) -> &Arc<RequestGate> {
        match class {
            RequestClass::Interactive => &self.interactive_requests,
            _ => &self.background_requests,
        }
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

    /// 为任意 `HttpFetcher` 套上全局/每 host 请求许可；同步 JS 线程 `java.ajax` 也走同一门。
    pub fn scheduled_fetcher(
        self: &Arc<Self>,
        inner: Arc<dyn HttpFetcher>,
    ) -> Arc<dyn HttpFetcher> {
        self.scheduled_fetcher_for(RequestClass::Search, inner)
    }

    pub fn scheduled_fetcher_for(
        self: &Arc<Self>,
        class: RequestClass,
        inner: Arc<dyn HttpFetcher>,
    ) -> Arc<dyn HttpFetcher> {
        Arc::new(ScheduledFetcher::new(inner, self.clone(), class))
    }
}

mod gate;
pub use gate::{host_of, GatePermit, RequestGate, ScheduledFetcher};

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
