//! UI 主线程异步任务边界（XY-ARCH-011 §1.1/§1.2）。
//!
//! 在线 Host 用例在固定后台工作线程执行，完成后仅把回调投回 UI 线程；
//! 回调由 UI 事件循环定时取走，携带请求代次判断过期结果，不跨线程触碰 Slint 对象。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use slint::ComponentHandle;

use crate::app_state::AppState;
use crate::ReaderSliceWindow;

type Job = Box<dyn FnOnce() + Send + 'static>;
pub(crate) type AppCallback =
    Box<dyn FnOnce(&Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static>;

/// UI 异步任务池队列口径（`XY-ARCH-011 §1.1`）：总 128 = 交互 32 + 后台 96。
pub(crate) const INTERACTIVE_QUEUE_CAPACITY: usize = 32;
pub(crate) const BACKGROUND_QUEUE_CAPACITY: usize = 96;
pub(crate) const TOTAL_QUEUE_CAPACITY: usize =
    INTERACTIVE_QUEUE_CAPACITY + BACKGROUND_QUEUE_CAPACITY;
pub(crate) const RESULT_QUEUE_CAPACITY: usize = 256;
pub(crate) const DEFAULT_WORKERS: usize = 4;
pub(crate) const LOW_MEMORY_WORKERS: usize = 2;

#[derive(Default)]
struct JobQueues {
    interactive: VecDeque<Job>,
    background: VecDeque<Job>,
    closed: bool,
}

/// UI 任务池低配档位：`XINGYUE_LOW_MEMORY=1/true` 时桌面 4 → 低配 2。
pub(crate) fn low_memory_tier_enabled() -> bool {
    crate::composition::tier::low_memory_tier()
}

/// 固定工作池 + 有界双优先级队列 + 结果队列：线程与队列生命周期只属于 App Shell。
/// 池满直接拒绝，不创建一次性溢出线程（`XY-ARCH-011 §1.2`）。
pub(crate) struct AsyncTasks {
    queues: Arc<(Mutex<JobQueues>, Condvar)>,
    results_tx: SyncSender<AppCallback>,
    results_rx: Receiver<AppCallback>,
    workers: usize,
}

impl AsyncTasks {
    pub(crate) fn new() -> Self {
        let workers = if low_memory_tier_enabled() {
            LOW_MEMORY_WORKERS
        } else {
            DEFAULT_WORKERS
        };
        Self::with_workers(workers)
    }

    fn with_workers(worker_count: usize) -> Self {
        let queues = Arc::new((Mutex::new(JobQueues::default()), Condvar::new()));
        let worker_count = worker_count.max(1);
        let mut workers = 0usize;
        for index in 0..worker_count {
            let shared = queues.clone();
            if thread::Builder::new()
                .name(format!("xy-ui-task-{index}"))
                .spawn(move || loop {
                    let job = {
                        let (lock, cvar) = &*shared;
                        let mut queues = match lock.lock() {
                            Ok(guard) => guard,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                        loop {
                            if let Some(job) = queues.interactive.pop_front() {
                                break Some(job);
                            }
                            if let Some(job) = queues.background.pop_front() {
                                break Some(job);
                            }
                            if queues.closed {
                                break None;
                            }
                            queues = match cvar.wait(queues) {
                                Ok(guard) => guard,
                                Err(poisoned) => poisoned.into_inner(),
                            };
                        }
                    };
                    match job {
                        Some(job) => {
                            // 工作线程内 panic 不让整条消费线程退出，避免后续任务永久卡住。
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                        }
                        None => break,
                    }
                })
                .is_ok()
            {
                workers += 1;
            }
        }
        let (results_tx, results_rx) = sync_channel::<AppCallback>(RESULT_QUEUE_CAPACITY);
        Self {
            queues,
            results_tx,
            results_rx,
            workers,
        }
    }

    /// 提交后台作业；队列满或池已关闭时返回 `false`（不阻塞、不新建线程）。
    pub(crate) fn spawn<F, T>(
        &self,
        job: F,
        apply: impl FnOnce(T, &Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static,
    ) -> bool
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        self.submit(job, apply, false)
    }

    /// 提交交互优先作业（进入 32 容量交互队列，worker 优先消费）。
    pub(crate) fn spawn_interactive<F, T>(
        &self,
        job: F,
        apply: impl FnOnce(T, &Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static,
    ) -> bool
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        self.submit(job, apply, true)
    }

    fn submit<F, T>(
        &self,
        job: F,
        apply: impl FnOnce(T, &Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static,
        interactive: bool,
    ) -> bool
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        if self.workers == 0 {
            return false;
        }
        let results = self.results_tx.clone();
        let job: Job = Box::new(move || {
            let output = job();
            let callback: AppCallback = Box::new(move |state, window| apply(output, state, window));
            let _ = results.try_send(callback);
        });
        let (lock, cvar) = &*self.queues;
        let mut queues = match lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if queues.closed {
            return false;
        }
        let accepted = if interactive {
            if queues.interactive.len() >= INTERACTIVE_QUEUE_CAPACITY {
                false
            } else {
                queues.interactive.push_back(job);
                true
            }
        } else if queues.background.len() >= BACKGROUND_QUEUE_CAPACITY {
            false
        } else {
            queues.background.push_back(job);
            true
        };
        if accepted {
            drop(queues);
            cvar.notify_one();
        }
        accepted
    }

    /// 由 UI 事件循环定时调用：取走已完成任务并依次在 UI 线程执行回填。
    pub(crate) fn drain(&self) -> Vec<AppCallback> {
        self.results_rx.try_iter().collect()
    }

    #[cfg(test)]
    fn queued_len(&self) -> (usize, usize) {
        let (lock, _) = &*self.queues;
        let queues = lock.lock().expect("queues");
        (queues.interactive.len(), queues.background.len())
    }
}

impl Drop for AsyncTasks {
    fn drop(&mut self) {
        let (lock, cvar) = &*self.queues;
        if let Ok(mut queues) = lock.lock() {
            queues.closed = true;
            queues.interactive.clear();
            queues.background.clear();
        }
        cvar.notify_all();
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
            let search_events = { state.borrow().search_events.drain() };
            if !search_events.is_empty() {
                crate::bindings::apply_search_lane_events(&state, &window, search_events);
            }
            let switch_enrich = { state.borrow().switch_enrich_events.drain() };
            if !switch_enrich.is_empty() {
                crate::bindings::apply_switch_enrich_events(&state, &window, switch_enrich);
            }
            let source_check = { state.borrow().source_check_events.drain() };
            if !source_check.is_empty() {
                crate::bindings::apply_source_check_events(&state, &window, source_check);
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

    #[test]
    fn ui_queue_caps_are_32_plus_96_and_reject_without_overflow_thread() {
        assert_eq!(INTERACTIVE_QUEUE_CAPACITY, 32);
        assert_eq!(BACKGROUND_QUEUE_CAPACITY, 96);
        assert_eq!(TOTAL_QUEUE_CAPACITY, 128);
        assert_eq!(DEFAULT_WORKERS, 4);
        assert_eq!(LOW_MEMORY_WORKERS, 2);
        // 0 workers simulates a closed/unavailable pool: spawn must reject synchronously.
        let tasks = AsyncTasks::with_workers(0);
        assert_eq!(tasks.workers, 0);
        assert!(!tasks.spawn(|| 1_i32, |_, _, _| {}));
    }

    #[test]
    fn interactive_jobs_are_served_before_background_jobs() {
        use std::sync::mpsc;
        let tasks = AsyncTasks::with_workers(1);
        let order = Arc::new(Mutex::new(Vec::new()));
        let block = Arc::new((Mutex::new(false), Condvar::new()));
        // Occupy the single worker until both queued jobs are enqueued.
        let block_worker = block.clone();
        assert!(tasks.spawn(
            move || {
                let (lock, cvar) = &*block_worker;
                let mut started = lock.lock().expect("started");
                while !*started {
                    started = cvar.wait(started).expect("wait");
                }
            },
            |(), _, _| {}
        ));
        let (gate_tx, gate_rx) = mpsc::channel::<()>();
        let gate_rx = Arc::new(Mutex::new(gate_rx));
        let bg = order.clone();
        let bg_rx = gate_rx.clone();
        assert!(tasks.spawn(
            move || {
                let _ = bg_rx.lock().expect("rx").recv();
                bg.lock().expect("order").push("bg");
            },
            |(), _, _| {}
        ));
        let fg = order.clone();
        let fg_rx = gate_rx.clone();
        assert!(tasks.spawn_interactive(
            move || {
                let _ = fg_rx.lock().expect("rx").recv();
                fg.lock().expect("order").push("fg");
            },
            |(), _, _| {}
        ));
        {
            let (lock, cvar) = &*block;
            *lock.lock().expect("unblock") = true;
            cvar.notify_all();
        }
        // Release queued jobs one by one; whichever is served first executes first.
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && order.lock().expect("order").len() < 2 {
            let _ = gate_tx.send(());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(order.lock().expect("order").as_slice(), ["fg", "bg"]);
    }
}
