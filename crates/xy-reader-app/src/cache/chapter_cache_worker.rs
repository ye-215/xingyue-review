//! 缓存队列工作线程（XY-PLAN-025 Phase 3）。

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use super::chapter_cache_queue::{
    is_retryable, select_next_job, Deps, ManualJobState, QueueState, MAX_RETRIES,
};

pub(super) fn spawn_worker(state: Arc<Mutex<QueueState>>, cv: Arc<Condvar>, deps: Arc<Deps>) {
    std::thread::spawn(move || loop {
        let job = {
            let mut guard = match state.lock() {
                Ok(guard) => guard,
                Err(_) => return,
            };
            loop {
                if guard.shutdown {
                    return;
                }
                if let Some(job) = select_next_job(&mut guard) {
                    break job;
                }
                guard = match cv.wait(guard) {
                    Ok(next) => next,
                    Err(_) => return,
                };
            }
        };
        let outcome = match deps.content.is_cached(&job.book, &job.chapter) {
            Ok(true) => Ok(()),
            Ok(false) => deps
                .content
                .load_content(&job.book, &job.chapter)
                .map(|_| ()),
            Err(error) => Err(error),
        };
        let mut guard = match state.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        guard.in_flight.remove(&job.key);
        match outcome {
            Ok(()) => {
                guard.done_keys.insert(job.key.clone());
                if let Some(status) = guard.manual.jobs.get_mut(&job.key) {
                    *status = ManualJobState::Cached;
                }
            }
            Err(error) if is_retryable(&error) && job.attempts < MAX_RETRIES => {
                if let Some(status) = guard.manual.jobs.get_mut(&job.key) {
                    *status = ManualJobState::Waiting;
                }
                let backoff = deps.retry_backoff_ms;
                drop(guard);
                if backoff > 0 {
                    std::thread::sleep(Duration::from_millis(backoff));
                }
                let Ok(mut guard) = state.lock() else {
                    return;
                };
                if guard.shutdown {
                    return;
                }
                let mut retry_job = job.clone();
                retry_job.attempts += 1;
                retry_job.seq = guard.next_seq();
                guard.jobs.push(retry_job);
                cv.notify_all();
                continue;
            }
            Err(_) => {
                if let Some(status) = guard.manual.jobs.get_mut(&job.key) {
                    *status = ManualJobState::Failed;
                }
                guard.failed_jobs.insert(job.key.clone(), job.clone());
            }
        }
        if guard.manual.active
            && !guard.manual.paused
            && !guard.manual.jobs.values().any(|status| {
                matches!(
                    status,
                    ManualJobState::Waiting | ManualJobState::Downloading
                )
            })
        {
            guard.manual.active = false;
        }
        cv.notify_all();
    });
}
