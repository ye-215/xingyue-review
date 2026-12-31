//! 共享引擎 tokio runtime（`XY-ARCH-011 §1.1`）：搜索、换源、补齐、校验与同步桥共享同一实例，
//! 不再由每个 `SyncSource` 自建 runtime。桌面 2 worker，低配 1 worker，硬上限 4。

use std::io;
use std::time::Duration;

use crate::config::EngineConfig;

pub const ENGINE_RUNTIME_DESKTOP_WORKERS: usize = 2;
pub const ENGINE_RUNTIME_LOW_MEMORY_WORKERS: usize = 1;
pub const ENGINE_RUNTIME_MAX_WORKERS: usize = 4;

/// 按档位计算引擎 runtime worker 数：桌面 2 / 低配 1，并钳制在 1..=4。
pub fn engine_runtime_workers(low_memory: bool) -> usize {
    let workers = if low_memory {
        ENGINE_RUNTIME_LOW_MEMORY_WORKERS
    } else {
        ENGINE_RUNTIME_DESKTOP_WORKERS
    };
    workers.clamp(1, ENGINE_RUNTIME_MAX_WORKERS)
}

pub struct EngineRuntime {
    rt: Option<tokio::runtime::Runtime>,
}

impl EngineRuntime {
    pub fn new(workers: usize) -> io::Result<Self> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(workers.clamp(1, ENGINE_RUNTIME_MAX_WORKERS))
            .enable_all()
            .thread_name("xy-engine-rt")
            .build()?;
        Ok(Self { rt: Some(rt) })
    }

    pub fn for_engine(config: &EngineConfig) -> io::Result<Self> {
        Self::new(engine_runtime_workers(config.low_memory))
    }

    pub fn worker_count(&self) -> usize {
        self.rt
            .as_ref()
            .map(|rt| rt.metrics().num_workers())
            .unwrap_or(0)
    }

    pub fn block_on<F: std::future::Future>(&self, fut: F) -> F::Output {
        self.rt
            .as_ref()
            .expect("engine runtime is alive until drop")
            .block_on(fut)
    }

    pub fn spawn<F>(&self, fut: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.rt
            .as_ref()
            .expect("engine runtime is alive until drop")
            .spawn(fut)
    }
}

impl Drop for EngineRuntime {
    fn drop(&mut self) {
        if let Some(rt) = self.rt.take() {
            rt.shutdown_timeout(Duration::from_millis(500));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn runtime_workers_follow_tier_and_cap() {
        assert_eq!(engine_runtime_workers(false), 2);
        assert_eq!(engine_runtime_workers(true), 1);
        assert_eq!(
            engine_runtime_workers(false).min(ENGINE_RUNTIME_MAX_WORKERS),
            2
        );
        assert_eq!(
            engine_runtime_workers(true).min(ENGINE_RUNTIME_MAX_WORKERS),
            1
        );
    }

    #[test]
    fn runtime_can_be_shared_across_clones() {
        let runtime = Arc::new(EngineRuntime::new(1).expect("runtime"));
        let second = runtime.clone();
        let value = second.block_on(async { 21 * 2 });
        assert_eq!(value, 42);
        assert_eq!(runtime.worker_count(), 1);
    }
}
