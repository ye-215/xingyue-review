//! 有界 CPU 池（固定 OS 线程，默认按核数 1–4，Android 可用配置降档）：
//! 解析/抽取/规则执行在此执行，不占用 tokio worker 或 JS 专用线程。

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct PoolInner {
    tx: Mutex<Option<Sender<Job>>>,
    handles: Mutex<Vec<JoinHandle<()>>>,
}

impl Drop for PoolInner {
    fn drop(&mut self) {
        if let Ok(mut tx) = self.tx.lock() {
            tx.take();
        }
        if let Ok(mut handles) = self.handles.lock() {
            for handle in handles.drain(..) {
                let _ = handle.join();
            }
        }
    }
}

#[derive(Clone)]
pub struct CpuPool {
    inner: Arc<PoolInner>,
}

impl CpuPool {
    /// 创建固定线程 CPU 池；worker 数至少 1。队列无界但由调度器在途源上限约束。
    pub fn new(workers: usize) -> Arc<Self> {
        let workers = workers.max(1);
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let mut handles = Vec::with_capacity(workers);
        for i in 0..workers {
            let rx: Arc<Mutex<Receiver<Job>>> = rx.clone();
            let handle = std::thread::Builder::new()
                .name(format!("xy-reader-cpu-{i}"))
                .spawn(move || loop {
                    let job = {
                        let guard = rx.lock().unwrap_or_else(|e| e.into_inner());
                        guard.recv()
                    };
                    match job {
                        Ok(job) => job(),
                        Err(_) => break,
                    }
                })
                .expect("spawn xy-reader-source cpu worker");
            handles.push(handle);
        }
        Arc::new(Self {
            inner: Arc::new(PoolInner {
                tx: Mutex::new(Some(tx)),
                handles: Mutex::new(handles),
            }),
        })
    }

    pub fn worker_count(&self) -> usize {
        self.inner.handles.lock().map(|h| h.len()).unwrap_or(0)
    }

    /// 在 CPU 池上执行闭包并 await 结果；不会阻塞 tokio worker。
    pub async fn run<T, F>(&self, f: F) -> Option<T>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
        let sender = {
            let guard = self.inner.tx.lock().unwrap_or_else(|e| e.into_inner());
            guard.clone()
        };
        let sender = sender?;
        let job: Job = Box::new(move || {
            let _ = reply_tx.send(f());
        });
        sender.send(job).ok()?;
        reply_rx.await.ok()
    }
}
