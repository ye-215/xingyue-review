//! 同步 `HttpFetcher` 端口的阻塞执行池：固定 OS 线程、进程内惰性共享，不在 tokio worker 上阻塞。
//! 独立于每引擎的规则 CPU 池（规则求值/等待 JS 不被 HTTP 阻塞挤占）；
//! 同步端口实现（如 `xy-reader-net` 的 `NetHttpFetcher`）在调用时不得处于 tokio 上下文。

use std::sync::{Arc, OnceLock};

use crate::cpu::CpuPool;

fn global_pool() -> &'static Arc<CpuPool> {
    static POOL: OnceLock<Arc<CpuPool>> = OnceLock::new();
    POOL.get_or_init(|| {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        let workers = (cores * 2).clamp(4, 16);
        CpuPool::new(workers)
    })
}

/// 在阻塞池上执行一次同步 HTTP fetch；返回 `None` 表示池已不可用。
pub(crate) async fn fetch_on_blocking_pool<T, F>(f: F) -> Option<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    global_pool().run(f).await
}
