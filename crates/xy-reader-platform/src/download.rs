//! 下载/更新协调（`XY-ARCH-011 §1.1`）：专用协调线程桌面 2 / 低配 1，队列有界；
//! 在途上限 4，同一 host 同时 1 个且两次起始间隔 ≥400ms（per-host 令牌桶 300～500ms）。

use std::collections::HashMap;
use std::io;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use xy_reader_model::SourceCancel;

pub const DOWNLOAD_COORDINATOR_DESKTOP_WORKERS: usize = 2;
pub const DOWNLOAD_COORDINATOR_LOW_MEMORY_WORKERS: usize = 1;
pub const DOWNLOAD_QUEUE_CAPACITY: usize = 64;
pub const DOWNLOAD_MAX_IN_FLIGHT: usize = 4;
pub const DOWNLOAD_PER_HOST_MAX_IN_FLIGHT: usize = 1;
pub const DOWNLOAD_PER_HOST_MIN_INTERVAL_MS: u64 = 400;

/// 低配档位：`XINGYUE_LOW_MEMORY=1/true` 时协调线程 2 → 1。
pub fn coordinator_workers(low_memory: bool) -> usize {
    if low_memory {
        DOWNLOAD_COORDINATOR_LOW_MEMORY_WORKERS
    } else {
        DOWNLOAD_COORDINATOR_DESKTOP_WORKERS
    }
}

#[derive(Default)]
struct HostState {
    active: usize,
    last_start: Option<Instant>,
}

struct GateState {
    hosts: HashMap<String, HostState>,
    in_flight: usize,
}

/// 全局在途 + per-host 并发/令牌桶门禁；`acquire` 在下载协程线程等待，不占 UI 线程。
pub struct DownloadGate {
    state: Mutex<GateState>,
    ready: Condvar,
    min_interval: Duration,
}

pub struct DownloadPermit {
    gate: Arc<DownloadGate>,
    host: String,
}

impl Drop for DownloadPermit {
    fn drop(&mut self) {
        let mut state = match self.gate.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        state.in_flight = state.in_flight.saturating_sub(1);
        if let Some(host) = state.hosts.get_mut(&self.host) {
            host.active = host.active.saturating_sub(1);
        }
        drop(state);
        self.gate.ready.notify_all();
    }
}

impl DownloadGate {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(GateState {
                hosts: HashMap::new(),
                in_flight: 0,
            }),
            ready: Condvar::new(),
            min_interval: Duration::from_millis(DOWNLOAD_PER_HOST_MIN_INTERVAL_MS),
        }
    }

    /// 获取一个 host 的下载许可；同 host 同时只 1 个，且距上次开始至少 400ms。
    pub fn acquire(self: &Arc<Self>, host: &str, cancel: &SourceCancel) -> Option<DownloadPermit> {
        let host = host.trim().to_string();
        let mut state = self.state.lock().ok()?;
        loop {
            if cancel.is_cancelled() {
                return None;
            }
            let now = Instant::now();
            let (slot_active, slot_last) = state
                .hosts
                .get(&host)
                .map(|slot| (slot.active, slot.last_start))
                .unwrap_or((0, None));
            let interval_ok = slot_last
                .map(|last| now.duration_since(last) >= self.min_interval)
                .unwrap_or(true);
            if state.in_flight < DOWNLOAD_MAX_IN_FLIGHT
                && slot_active < DOWNLOAD_PER_HOST_MAX_IN_FLIGHT
                && interval_ok
            {
                state.in_flight += 1;
                let slot = state.hosts.entry(host.clone()).or_default();
                slot.active += 1;
                slot.last_start = Some(now);
                return Some(DownloadPermit {
                    gate: self.clone(),
                    host,
                });
            }
            let wait = slot_last
                .map(|last| self.min_interval.saturating_sub(now.duration_since(last)))
                .unwrap_or(Duration::from_millis(25))
                .min(Duration::from_millis(25))
                .max(Duration::from_millis(5));
            let (guard, _) = self.ready.wait_timeout(state, wait).ok()?;
            state = guard;
        }
    }
}

impl Default for DownloadGate {
    fn default() -> Self {
        Self::new()
    }
}

type DownloadJob = Box<dyn FnOnce(Arc<DownloadGate>) + Send + 'static>;

/// 专用协调线程池：只承载字体下载/导入等重 IO 任务，不接收 UI 渲染/查询任务。
pub struct DownloadCoordinator {
    tx: SyncSender<DownloadJob>,
    workers: usize,
}

impl DownloadCoordinator {
    pub fn new(low_memory: bool) -> io::Result<Self> {
        let worker_count = coordinator_workers(low_memory);
        let (tx, rx) = sync_channel::<DownloadJob>(DOWNLOAD_QUEUE_CAPACITY);
        let rx = Arc::new(Mutex::new(rx));
        let gate = Arc::new(DownloadGate::new());
        let mut workers = 0usize;
        for index in 0..worker_count {
            let rx = rx.clone();
            let gate = gate.clone();
            if thread::Builder::new()
                .name(format!("xy-download-{index}"))
                .spawn(move || loop {
                    let job = {
                        let Ok(receiver) = rx.lock() else {
                            break;
                        };
                        receiver.recv()
                    };
                    match job {
                        Ok(job) => job(gate.clone()),
                        Err(_) => break,
                    }
                })
                .is_ok()
            {
                workers += 1;
            }
        }
        Ok(Self { tx, workers })
    }

    pub fn workers(&self) -> usize {
        self.workers
    }

    /// 非阻塞提交；队列满或协调线程不可用时返回 `false`，由调用方回显可读忙态。
    pub fn submit(&self, job: impl FnOnce(Arc<DownloadGate>) + Send + 'static) -> bool {
        if self.workers == 0 {
            return false;
        }
        self.tx.try_send(Box::new(job)).is_ok()
    }
}

/// 从下载 URL 提取 host（无方案时回退整串）；只用于 per-host 限流键，不参与网络请求。
pub fn host_key(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.split(['/', '?', '#'])
        .next()
        .unwrap_or(rest)
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinator_workers_are_2_desktop_and_1_low_memory() {
        assert_eq!(coordinator_workers(false), 2);
        assert_eq!(coordinator_workers(true), 1);
        assert_eq!(DOWNLOAD_QUEUE_CAPACITY, 64);
        assert_eq!(DOWNLOAD_MAX_IN_FLIGHT, 4);
        assert_eq!(DOWNLOAD_PER_HOST_MAX_IN_FLIGHT, 1);
        assert!((300..=500).contains(&DOWNLOAD_PER_HOST_MIN_INTERVAL_MS));
    }

    #[test]
    fn gate_limits_per_host_single_and_respects_interval() {
        let gate = Arc::new(DownloadGate::new());
        let cancel = SourceCancel::new();
        let first = gate.acquire("https://a.test", &cancel).expect("first");
        let second = gate.acquire("https://b.test", &cancel).expect("other host");
        assert_ne!(host_key("https://a.test"), host_key("https://b.test"));
        drop(second);
        let worker = {
            let gate = gate.clone();
            let cancel = cancel.clone();
            std::thread::spawn(move || gate.acquire("https://a.test", &cancel))
        };
        std::thread::sleep(Duration::from_millis(80));
        assert!(!worker.is_finished(), "same host must not run concurrently");
        drop(first);
        let start = Instant::now();
        let third = worker.join().expect("joiner").expect("permit");
        assert!(start.elapsed() >= Duration::from_millis(250));
        drop(third);
    }

    #[test]
    fn host_key_normalizes_scheme_path_and_case() {
        assert_eq!(
            host_key("https://CDN.Example.COM/a/b?x=1"),
            "cdn.example.com"
        );
        assert_eq!(host_key("http://127.0.0.1:8080/x"), "127.0.0.1:8080");
    }

    #[test]
    fn coordinator_runs_submitted_job_on_worker_thread() {
        let coordinator = DownloadCoordinator::new(true).expect("coordinator");
        assert_eq!(coordinator.workers(), 1);
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(coordinator.submit(move |_gate| {
            let _ = tx.send(std::thread::current().name().map(str::to_string));
        }));
        let name = rx.recv_timeout(Duration::from_secs(2)).expect("job ran");
        assert_eq!(name.as_deref(), Some("xy-download-0"));
    }
}
