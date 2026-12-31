//! 源引擎装配配置（XY-PLAN-014 E5）：所有并发/池参数显式可配，Android 降档只改配置。

/// 调度与资源上限；默认值与 `XY-PLAN-013 §5.5` 口径一致（在途源 4、tokio + 固定 CPU 池）。
#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub max_inflight_sources: usize,
    pub max_jobs_per_source: usize,
    pub max_requests_per_host: usize,
    pub cpu_workers: usize,
    pub default_timeout_ms: u64,
    pub batch_window_ms: u64,
    pub batch_max_items: usize,
    pub max_toc_pages: usize,
    pub max_content_pages: usize,
    pub compiled_source_capacity: usize,
    /// 低配档位标记：搜索并发按 `policy::low_memory_concurrency` 取值。
    pub low_memory: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2);
        Self {
            max_inflight_sources: 4,
            max_jobs_per_source: 2,
            max_requests_per_host: 8,
            cpu_workers: cores.clamp(1, 4),
            default_timeout_ms: 30_000,
            batch_window_ms: 120,
            batch_max_items: 8,
            max_toc_pages: 5,
            max_content_pages: 10,
            compiled_source_capacity: 64,
            low_memory: false,
        }
    }
}

impl EngineConfig {
    /// Android 低内存/少核降档位：CPU 池 1 线程、在途源 2；其他规则不变。
    pub fn low_memory() -> Self {
        Self {
            max_inflight_sources: 2,
            cpu_workers: 1,
            max_jobs_per_source: 1,
            max_requests_per_host: 4,
            low_memory: true,
            ..Self::default()
        }
    }

    pub fn with_cpu_workers(mut self, workers: usize) -> Self {
        self.cpu_workers = workers.max(1);
        self
    }
    pub fn with_max_inflight(mut self, n: usize) -> Self {
        self.max_inflight_sources = n.max(1);
        self
    }
    pub fn with_limits(mut self, jobs_per_source: usize, requests_per_host: usize) -> Self {
        self.max_jobs_per_source = jobs_per_source.max(1);
        self.max_requests_per_host = requests_per_host.max(1);
        self
    }
    pub fn with_batch(mut self, window_ms: u64, max_items: usize) -> Self {
        self.batch_window_ms = window_ms.max(1);
        self.batch_max_items = max_items.max(1);
        self
    }
}
