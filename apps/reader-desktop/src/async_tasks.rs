//! UI 主线程异步任务边界（XY-ARCH-011 §1.1/§1.2）。
//!
//! 在线 Host 用例在固定后台工作线程执行，完成后仅把回调投回 UI 线程；
//! 回调由 UI 事件循环定时取走，携带请求代次判断过期结果，不跨线程触碰 Slint 对象。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;

use slint::ComponentHandle;

use crate::app_state::AppState;
use crate::ReaderSliceWindow;

type Job = Box<dyn FnOnce() + Send + 'static>;
pub(crate) type AppCallback =
    Box<dyn FnOnce(&Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static>;

const JOB_QUEUE_CAPACITY: usize = 256;
const RESULT_QUEUE_CAPACITY: usize = 256;
const DEFAULT_WORKERS: usize = 4;

/// 固定工作池 + 结果队列：线程与队列生命周期只属于 App Shell。
pub(crate) struct AsyncTasks {
    jobs: SyncSender<Job>,
    results_tx: SyncSender<AppCallback>,
    results_rx: Receiver<AppCallback>,
    workers: usize,
}

impl AsyncTasks {
    pub(crate) fn new() -> Self {
        Self::with_workers(DEFAULT_WORKERS)
    }

    fn with_workers(worker_count: usize) -> Self {
        let (jobs_tx, jobs_rx) = sync_channel::<Job>(JOB_QUEUE_CAPACITY);
        let jobs_rx = Arc::new(Mutex::new(jobs_rx));
        let mut workers = 0usize;
        for index in 0..worker_count.max(1) {
            let receiver = jobs_rx.clone();
            if thread::Builder::new()
                .name(format!("xy-ui-task-{index}"))
                .spawn(move || loop {
                    let job = {
                        let guard = match receiver.lock() {
                            Ok(guard) => guard,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                        guard.recv()
                    };
                    match job {
                        Ok(job) => {
                            // 工作线程内 panic 不让整条消费线程退出，避免后续任务永久卡住。
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                        }
                        Err(_) => break,
                    }
                })
                .is_ok()
            {
                workers += 1;
            }
        }
        let (results_tx, results_rx) = sync_channel::<AppCallback>(RESULT_QUEUE_CAPACITY);
        Self {
            jobs: jobs_tx,
            results_tx,
            results_rx,
            workers,
        }
    }

    /// 提交后台作业；作业输出 `T` 后，把携带 `T` 的 UI 回调投回主线程。
    /// 队列满或已关闭时返回 `false`，不阻塞 UI 线程。
    pub(crate) fn spawn<F, T>(
        &self,
        job: F,
        apply: impl FnOnce(T, &Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static,
    ) -> bool
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let results = self.results_tx.clone();
        let job = Box::new(move || {
            let output = job();
            let callback: AppCallback = Box::new(move |state, window| apply(output, state, window));
            let _ = results.send(callback);
        });
        // 工作线程全部创建失败时不入无人消费的队列，直接走一次性线程尝试。
        if self.workers == 0 {
            return thread::Builder::new()
                .name("xy-ui-task-overflow".into())
                .spawn(job)
                .is_ok();
        }
        match self.jobs.try_send(job) {
            Ok(()) => true,
            Err(TrySendError::Full(job)) => {
                eprintln!("UI 后台任务队列已满，临时溢出到一次性工作线程");
                thread::Builder::new()
                    .name("xy-ui-task-overflow".into())
                    .spawn(job)
                    .is_ok()
            }
            Err(TrySendError::Disconnected(_)) => {
                eprintln!("UI 后台任务线程池已关闭，本次请求提交失败");
                false
            }
        }
    }

    /// 提交流式后台作业：作业可在不同阶段多次向 UI 线程投递回调（如搜索增量批次），
    /// 所有回调仍经既有结果队列由 UI 事件循环在 Slint 主线程执行。
    pub(crate) fn spawn_emitting<F>(&self, job: F) -> bool
    where
        F: FnOnce(Box<dyn Fn(AppCallback) + Send + Sync + 'static>) + Send + 'static,
    {
        let results = Arc::new(Mutex::new(self.results_tx.clone()));
        let job = Box::new(move || {
            let emit = Box::new(move |callback: AppCallback| {
                let sender = match results.lock() {
                    Ok(guard) => guard,
                    Err(poisoned) => poisoned.into_inner(),
                };
                let _ = sender.send(callback);
            });
            job(emit);
        });
        if self.workers == 0 {
            return thread::Builder::new()
                .name("xy-ui-task-overflow".into())
                .spawn(job)
                .is_ok();
        }
        match self.jobs.try_send(job) {
            Ok(()) => true,
            Err(TrySendError::Full(job)) => {
                eprintln!("UI 后台任务队列已满，流式任务临时溢出到一次性工作线程");
                thread::Builder::new()
                    .name("xy-ui-task-overflow".into())
                    .spawn(job)
                    .is_ok()
            }
            Err(TrySendError::Disconnected(_)) => {
                eprintln!("UI 后台任务线程池已关闭，本次流式请求提交失败");
                false
            }
        }
    }

    /// 由 UI 事件循环定时调用：取走已完成任务并依次在 UI 线程执行回填。
    pub(crate) fn drain(&self) -> Vec<AppCallback> {
        self.results_rx.try_iter().collect()
    }
}

/// 每个在线操作独立的代次槽：新请求/重置时递增，旧请求完成后比对不等即丢弃。
#[derive(Debug, Default)]
pub(crate) struct RequestGenerations {
    pub(crate) search: u64,
    pub(crate) detail_load: u64,
    pub(crate) detail_catalog: u64,
    pub(crate) dictionary: u64,
    pub(crate) subscription_refresh: u64,
    pub(crate) subscription_open: u64,
    pub(crate) home_refresh: u64,
    pub(crate) switch_candidates: u64,
    pub(crate) switch_confirm: u64,
    pub(crate) switch_verify: u64,
    pub(crate) reader_load: u64,
    pub(crate) reader_search: u64,
    pub(crate) cache: u64,
    pub(crate) cache_clear: u64,
    pub(crate) diagnostics: u64,
    pub(crate) import: u64,
    pub(crate) source_import: u64,
    pub(crate) cover: u64,
    pub(crate) explore_categories: u64,
    pub(crate) explore_books: u64,
}

impl RequestGenerations {
    pub(crate) fn next(slot: &mut u64) -> u64 {
        *slot = slot.wrapping_add(1).max(1);
        *slot
    }
}

/// 安装 16ms 结果轮询定时器；返回值必须由调用方持有到窗口退出。
pub(crate) fn install_task_polling(
    state: Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> slint::Timer {
    let timer = slint::Timer::default();
    let ui_weak = window.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(16),
        move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let callbacks = { state.borrow().tasks.drain() };
            for callback in callbacks {
                callback(&state, &window);
            }
        },
    );
    timer
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    #[test]
    fn worker_runs_job_and_queues_callback_for_ui_drain() {
        let tasks = AsyncTasks::with_workers(2);
        let ran = Arc::new(AtomicUsize::new(0));
        let ran_job = ran.clone();
        assert!(tasks.spawn(
            move || {
                ran_job.fetch_add(1, Ordering::SeqCst);
                7_i32
            },
            |_value: i32, _state: &Rc<RefCell<AppState>>, _window: &ReaderSliceWindow| {},
        ));
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut callbacks = Vec::new();
        while Instant::now() < deadline && callbacks.is_empty() {
            callbacks = tasks.drain();
            if callbacks.is_empty() {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        assert_eq!(callbacks.len(), 1);
        assert_eq!(ran.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn request_generations_advance_independently_and_skip_zero() {
        let mut generations = RequestGenerations::default();
        generations.reader_load = u64::MAX;
        assert_eq!(RequestGenerations::next(&mut generations.reader_load), 1);
        assert_eq!(RequestGenerations::next(&mut generations.reader_load), 2);
        assert_eq!(generations.search, 0);
        assert_eq!(RequestGenerations::next(&mut generations.search), 1);
    }
}
