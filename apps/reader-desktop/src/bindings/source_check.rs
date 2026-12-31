//! 书源校验 UI 绑定（`XY-PLAN-030` Phase 4）：批量/单源校验、继续/停止、失败重试与状态投影。
//! 后台 lane 只回投事件；所有 Feature/窗口写入发生在 UI 线程。

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;

fn search_ui(window: &ReaderSliceWindow) -> crate::SearchUi {
    window.global::<crate::SearchUi>()
}
use xy_reader_app::{BookSource, SourceCheckLimits, SourceCheckTask};
use xy_reader_model::{SearchSessionPhase, SourceCheckEvent};

use crate::app_state::AppState;
use crate::navigation::Route;
use crate::source_check_lane::SourceCheckLaneEvent;
use crate::ui_model::WindowUiExt;
use crate::{apply_source_snapshot, ReaderSliceWindow};

fn next_generation(state: &Rc<RefCell<AppState>>) -> u64 {
    let mut borrowed = state.borrow_mut();
    borrowed.source_check_generation = borrowed.source_check_generation.wrapping_add(1).max(1);
    borrowed.source_check_generation
}

fn submit_task(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, task: SourceCheckTask) {
    let generation = next_generation(state);
    let sent = state.borrow().source_check_lane.submit(generation, task);
    if !sent {
        state
            .borrow_mut()
            .host
            .source_check_mut()
            .task_rejected("校验任务队列已满，请稍后重试");
        window.set_source_error("校验任务队列已满，请稍后重试".into());
    }
    refresh_source_check_ui(state, window, true);
}

pub(crate) fn start_source_check(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    sources: Vec<BookSource>,
) {
    if sources.is_empty() {
        window.set_source_message("暂无可校验的书源".into());
        return;
    }
    window.set_source_error("".into());
    window.set_source_message("".into());
    let task = {
        state
            .borrow_mut()
            .host
            .source_check_mut()
            .start(sources, SourceCheckLimits::default())
    };
    submit_task(state, window, task);
}

fn summary_text(
    phase: SearchSessionPhase,
    p: &xy_reader_model::SourceCheckProgressSnapshot,
) -> String {
    match phase {
        SearchSessionPhase::Running | SearchSessionPhase::Draining => format!(
            "校验中 {}/{} · 通过 {} · 失败 {} · 在途 {} · 待校验 {}",
            p.scanned, p.total, p.passed, p.failed, p.active, p.pending
        ),
        SearchSessionPhase::Paused => format!(
            "已暂停 {}/{} · 通过 {} · 失败 {} · 待校验 {}（可继续）",
            p.scanned, p.total, p.passed, p.failed, p.pending
        ),
        SearchSessionPhase::Stopped => format!(
            "已停止 {}/{} · 通过 {} · 失败 {}",
            p.scanned, p.total, p.passed, p.failed
        ),
        SearchSessionPhase::Completed => {
            if p.total == 0 {
                String::new()
            } else {
                format!(
                    "校验完成 {}/{} · 通过 {} · 失败 {}",
                    p.scanned, p.total, p.passed, p.failed
                )
            }
        }
    }
}

pub(crate) fn refresh_source_check_ui(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    refresh_rows: bool,
) {
    let snapshot = { state.borrow().host.source_check().snapshot() };
    let last_error = snapshot.last_error.clone();
    let phase = snapshot.phase;
    let has_session = snapshot.progress.total > 0 || snapshot.result_count > 0;
    let ui = search_ui(window);
    ui.set_source_check_summary(if has_session || last_error.is_some() {
        summary_text(phase, &snapshot.progress).into()
    } else {
        "".into()
    });
    ui.set_source_check_can_continue(phase == SearchSessionPhase::Paused);
    ui.set_source_check_can_stop(matches!(
        phase,
        SearchSessionPhase::Running | SearchSessionPhase::Draining | SearchSessionPhase::Paused
    ));
    ui.set_source_check_can_retry(
        !matches!(
            phase,
            SearchSessionPhase::Running | SearchSessionPhase::Draining
        ) && snapshot.progress.failed > 0,
    );
    if let Some(error) = last_error {
        window.set_source_error(error.into());
    }
    if refresh_rows && state.borrow().routes.current() == Route::Source {
        let source_snapshot = { state.borrow().host.sources().snapshot() };
        apply_source_snapshot(window, state, &source_snapshot);
    }
}

pub(crate) fn apply_source_check_events(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    events: Vec<(u64, SourceCheckLaneEvent)>,
) {
    let mut refresh_rows = false;
    let mut refresh_ui = false;
    let mut failed_error: Option<String> = None;
    for (generation, event) in events {
        let current = { state.borrow().source_check_generation };
        if generation != current {
            continue;
        }
        match event {
            SourceCheckLaneEvent::Event(event) => {
                let touches_rows = matches!(
                    event,
                    SourceCheckEvent::Result { .. } | SourceCheckEvent::Final { .. }
                );
                {
                    let mut borrowed = state.borrow_mut();
                    borrowed.host.source_check_mut().apply_event(event);
                }
                refresh_rows |= touches_rows;
                refresh_ui = true;
            }
            SourceCheckLaneEvent::Failed(error) => {
                {
                    let mut borrowed = state.borrow_mut();
                    borrowed.host.source_check_mut().apply_error(&error);
                }
                failed_error = Some(format!(
                    "书源校验失败：{}",
                    xy_reader_app::safe_error_text(&error, "请稍后重试")
                ));
                refresh_ui = true;
            }
        }
    }
    if refresh_ui {
        refresh_source_check_ui(state, window, refresh_rows);
    }
    if let Some(error) = failed_error {
        window.set_source_error(error.into());
    }
}

pub(crate) fn install_source_check_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_recheck_source(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = window.get_editing_index();
            let source = {
                let borrowed = state.borrow();
                borrowed
                    .host
                    .sources()
                    .items()
                    .get(index.max(0) as usize)
                    .map(|item| item.source.clone())
            };
            match source {
                Some(source) => start_source_check(&state, &window, vec![source]),
                None => window.set_source_message("请先选择要校验的书源".into()),
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        search_ui(&window).on_check_all_sources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let sources: Vec<BookSource> = state
                .borrow()
                .host
                .sources()
                .items()
                .iter()
                .map(|item| item.source.clone())
                .collect();
            start_source_check(&state, &window, sources);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        search_ui(&window).on_continue_source_check(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let task = { state.borrow_mut().host.source_check_mut().continue_check() };
            if let Some(task) = task {
                submit_task(&state, &window, task);
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        search_ui(&window).on_stop_source_check(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let stopped = { state.borrow_mut().host.source_check_mut().stop() };
            if stopped {
                next_generation(&state);
                refresh_source_check_ui(&state, &window, false);
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        search_ui(&window).on_retry_failed_sources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let task = { state.borrow_mut().host.source_check_mut().retry_failed() };
            match task {
                Some(task) => submit_task(&state, &window, task),
                None => window.set_source_message("当前没有可重试的失败项".into()),
            }
        });
    }
}
