//! 离线缓存批量任务 Binder（XY-PLAN-025 Phase 6B / XY-SPEC-003 §2.13.4）。
//! 范围选择仅存会话状态；章节/缓存计数由 Host 只读预览或 CacheTaskSnapshot 真实投影，
//! 队列、配额、LRU 与后台执行均由 App/CacheService 负责，Slint 不估算计数。

use super::reader_cache_task_projection::{mode_from_code, refresh_reader_cache_task_surface};
use crate::form_state::PendingConfirm;
use crate::shell::Overlay;
use crate::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use xy_reader_app::safe_error_text as se;
use xy_reader_app::{CacheTaskSnapshot, CacheTaskState};

fn apply_snapshot(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: CacheTaskSnapshot,
    error: Option<String>,
) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.reader_cache_task_error = error;
        if snapshot.state != CacheTaskState::Idle {
            borrowed.reader_cache_task_was_busy = true;
        }
    }
    refresh_reader_cache_task_surface(state, window);
}

pub(crate) fn install_reader_cache_task_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let ui = window.global::<crate::ReaderUi>();
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_range(move |mode| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.host.chapter_cache_task_snapshot().state == CacheTaskState::Idle {
                    borrowed.reader_cache_range_mode = mode.clamp(0, 2);
                    borrowed.reader_cache_task_error = None;
                }
            }
            refresh_reader_cache_task_surface(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_start_index(move |value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.host.chapter_cache_task_snapshot().state == CacheTaskState::Idle {
                    borrowed.reader_cache_start_index = Some(i64::from(value.max(0)));
                    borrowed.reader_cache_task_error = None;
                }
            }
            refresh_reader_cache_task_surface(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_end_index(move |value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.host.chapter_cache_task_snapshot().state == CacheTaskState::Idle {
                    borrowed.reader_cache_end_index = Some(i64::from(value.max(0)));
                    borrowed.reader_cache_task_error = None;
                }
            }
            refresh_reader_cache_task_surface(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_start_reader_cache_task(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (book_id, mode, start, end) = {
                let borrowed = state.borrow();
                let Some(book_id) = borrowed.host.reader().book().map(|book| book.id.clone())
                else {
                    return;
                };
                (
                    book_id,
                    mode_from_code(borrowed.reader_cache_range_mode),
                    borrowed.reader_cache_start_index.unwrap_or(0),
                    borrowed.reader_cache_end_index.unwrap_or(0),
                )
            };
            let result = state
                .borrow()
                .host
                .start_chapter_cache_batch(&book_id, mode, start, end);
            match result {
                Ok(snapshot) => {
                    {
                        let mut borrowed = state.borrow_mut();
                        borrowed.reader_cache_task_was_busy = true;
                    }
                    super::record_reader_log(
                        &state,
                        &window,
                        "缓存",
                        format!("开始缓存 {} 章（待处理）", snapshot.total),
                    );
                    apply_snapshot(&state, &window, snapshot, None);
                }
                Err(error) => {
                    let message = se(&error, "开始缓存失败，请稍后重试");
                    let snapshot = state.borrow().host.chapter_cache_task_snapshot();
                    apply_snapshot(&state, &window, snapshot, Some(message));
                }
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_pause_reader_cache_task(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow().host.pause_chapter_cache_batch();
            apply_snapshot(&state, &window, snapshot, None);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_resume_reader_cache_task(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow().host.resume_chapter_cache_batch();
            apply_snapshot(&state, &window, snapshot, None);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_cancel_reader_cache_task(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow().host.cancel_chapter_cache_batch();
            super::record_reader_log(&state, &window, "缓存", "已取消离线缓存任务".to_string());
            {
                let mut borrowed = state.borrow_mut();
                borrowed.reader_cache_task_was_busy = false;
            }
            apply_snapshot(&state, &window, snapshot, None);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_retry_reader_cache_failed(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow().host.retry_failed_chapter_cache();
            {
                let mut borrowed = state.borrow_mut();
                borrowed.reader_cache_task_was_busy = true;
            }
            apply_snapshot(&state, &window, snapshot, None);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_clear_chapter_cache(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_confirm(
                &state,
                &window,
                PendingConfirm::ClearCache {
                    kind: Some(xy_reader_app::CacheKind::Chapter),
                },
            );
        });
    }
}

/// 后台任务轮询：仅当阅读缓存浮层打开且任务非 idle 时刷新投影；完成时刷新缓存概览并记日志。
pub(crate) fn install_reader_cache_task_poll(
    state: Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> slint::Timer {
    let timer = slint::Timer::default();
    let weak = window.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(250),
        move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let (open, state_now, was_busy) = {
                let borrowed = state.borrow();
                (
                    borrowed.overlays.contains(Overlay::ReaderCache),
                    borrowed.host.chapter_cache_task_snapshot().state,
                    borrowed.reader_cache_task_was_busy,
                )
            };
            if !open {
                return;
            }
            if state_now != CacheTaskState::Idle {
                refresh_reader_cache_task_surface(&state, &window);
                return;
            }
            if was_busy {
                state.borrow_mut().reader_cache_task_was_busy = false;
                refresh_reader_cache_task_surface(&state, &window);
                super::record_reader_log(&state, &window, "缓存", "离线缓存任务已结束".to_string());
                super::maintenance_tasks::refresh_cache_async(&state, &window);
            }
        },
    );
    timer
}
