//! 维护页/阅读缓存/诊断导出的 UI 线程后台化（GAP-055/069，OBS-051/052）。
//!
//! 所有 DB/文件/备份探测进入 AsyncTasks；提交失败立即回填可读错误和 busy=false，
//! 回调以 `RequestGenerations` 代次校验，过期结果丢弃。

use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::shell::Overlay;
use crate::*;
use xy_reader_app::CacheKind;

pub(crate) fn start_maintenance_load(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (task, snapshot, token) = {
        let mut borrowed = state.borrow_mut();
        let token = RequestGenerations::next(&mut borrowed.generations.cache);
        let (task, snapshot) = borrowed.host.maintenance_mut().prepare_enter_page();
        (task, snapshot, token)
    };
    apply_maintenance_snapshot(window, &snapshot);
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |(latest, overview), state, window| {
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.cache != token {
                    return;
                }
                borrowed
                    .host
                    .maintenance_mut()
                    .apply_load_result(latest, overview)
            };
            apply_maintenance_snapshot(window, &snapshot);
        },
    );
    if !spawned {
        let snapshot = state
            .borrow_mut()
            .host
            .maintenance_mut()
            .fail_load_task("维护信息加载暂不可用，请稍后重试");
        apply_maintenance_snapshot(window, &snapshot);
    }
}

pub(crate) fn refresh_cache_async(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (task, snapshot, token) = {
        let mut borrowed = state.borrow_mut();
        let token = RequestGenerations::next(&mut borrowed.generations.cache);
        let task = borrowed
            .host
            .maintenance_mut()
            .prepare_refresh_cache_overview();
        let snapshot = borrowed.host.maintenance().snapshot();
        (task, snapshot, token)
    };
    apply_maintenance_snapshot(window, &snapshot);
    if state.borrow().overlays.contains(Overlay::ReaderCache) {
        crate::bindings::reader::project_reader_cache_from_snapshot(state, window, &snapshot);
    }
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |result, state, window| {
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.cache != token {
                    return;
                }
                borrowed
                    .host
                    .maintenance_mut()
                    .apply_cache_overview_result(result)
            };
            apply_maintenance_snapshot(window, &snapshot);
            if state.borrow().overlays.contains(Overlay::ReaderCache) {
                crate::bindings::reader::project_reader_cache_from_snapshot(
                    state, window, &snapshot,
                );
            }
        },
    );
    if !spawned {
        let snapshot = state
            .borrow_mut()
            .host
            .maintenance_mut()
            .fail_cache_task("读取缓存概览暂不可用，请稍后重试");
        apply_maintenance_snapshot(window, &snapshot);
        if state.borrow().overlays.contains(Overlay::ReaderCache) {
            crate::bindings::reader::project_reader_cache_from_snapshot(state, window, &snapshot);
        }
    }
}

pub(crate) fn clear_cache_async(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    kind: Option<CacheKind>,
) {
    let (task, snapshot, token, label) = {
        let mut borrowed = state.borrow_mut();
        if borrowed.host.maintenance().snapshot().cache_busy {
            return;
        }
        let label = kind.map(CacheKind::label).unwrap_or("全部");
        let token = RequestGenerations::next(&mut borrowed.generations.cache_clear);
        let (task, snapshot) = borrowed.host.maintenance_mut().prepare_clear_cache(kind);
        (task, snapshot, token, label)
    };
    apply_maintenance_snapshot(window, &snapshot);
    if state.borrow().overlays.contains(Overlay::ReaderCache) {
        crate::bindings::reader::project_reader_cache_from_snapshot(state, window, &snapshot);
    }
    let clear_kind = kind;
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |(result, reload), state, window| {
            let (snapshot, outcome) = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.cache_clear != token {
                    return;
                }
                let outcome = borrowed
                    .host
                    .maintenance_mut()
                    .apply_clear_cache_result(label, result, reload);
                if outcome.1.is_ok() {
                    borrowed.reader_page_renderer.clear_reader_memory();
                    borrowed.prelayout_key = None;
                }
                outcome
            };
            apply_maintenance_snapshot(window, &snapshot);
            if outcome.is_ok() {
                crate::bindings::refresh_reader_cache_settings(state, window);
            }
            let cleared_ok = outcome.is_ok();
            finish_clear_cache_feedback(state, window, snapshot, outcome);
            if cleared_ok && matches!(clear_kind, None | Some(CacheKind::Image)) {
                crate::bindings::shelf_covers::invalidate_cover_memory(state, window);
            }
        },
    );
    if !spawned {
        let snapshot = state
            .borrow_mut()
            .host
            .maintenance_mut()
            .fail_cache_task("清理缓存任务暂不可用，请稍后重试");
        apply_maintenance_snapshot(window, &snapshot);
        if state.borrow().overlays.contains(Overlay::ReaderCache) {
            crate::bindings::reader::project_reader_cache_from_snapshot(state, window, &snapshot);
        }
    }
}

fn finish_clear_cache_feedback(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: MaintenanceState,
    outcome: Result<xy_reader_app::CacheClearResult, xy_reader_app::ReadingError>,
) {
    if window.get_current_route() != Route::Reader.code() {
        return;
    }
    match outcome {
        Ok(result) => {
            window.set_error_text("".into());
            window.set_reader_toast("已清空章节正文缓存".into());
            record_reader_log(
                state,
                window,
                "缓存",
                format!(
                    "清理章节缓存：{} 条 · 释放 {}",
                    result.cleared_entries,
                    format_bytes(result.freed_bytes)
                ),
            );
            if state.borrow().overlays.contains(Overlay::ReaderCache) {
                crate::bindings::reader::project_reader_cache_from_snapshot(
                    state, window, &snapshot,
                );
                super::reader_cache_task_projection::refresh_reader_cache_task_surface(
                    state, window,
                );
            }
        }
        Err(_) => {
            let message = snapshot
                .cache_error
                .clone()
                .unwrap_or_else(|| "清理章节缓存失败，请稍后重试".to_string());
            record_reader_log(
                state,
                window,
                "缓存",
                format!("清理章节缓存失败：{message}"),
            );
            if state.borrow().overlays.contains(Overlay::ReaderCache) {
                // GAP-071：失败投影到离线缓存浮层专属错误槽，不抢占全局错误条。
                crate::bindings::reader::project_reader_cache_from_snapshot(
                    state, window, &snapshot,
                );
                window.set_error_text("".into());
            } else {
                window.set_error_text(message.into());
            }
        }
    }
}

pub(crate) fn export_diagnostics_async(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (task, snapshot, token) = {
        let mut borrowed = state.borrow_mut();
        let now = borrowed.host.now_ms();
        let app_version = borrowed.host.app_version().to_string();
        let token = RequestGenerations::next(&mut borrowed.generations.diagnostics);
        let (task, snapshot) = borrowed
            .host
            .maintenance_mut()
            .prepare_export_diagnostics(now, &app_version);
        (task, snapshot, token)
    };
    apply_maintenance_snapshot(window, &snapshot);
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |result, state, window| {
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.diagnostics != token {
                    return;
                }
                borrowed
                    .host
                    .maintenance_mut()
                    .apply_export_diagnostics_result(result)
            };
            apply_maintenance_snapshot(window, &snapshot);
        },
    );
    if !spawned {
        let snapshot = state
            .borrow_mut()
            .host
            .maintenance_mut()
            .fail_diagnostics_task("导出诊断任务暂不可用，请稍后重试");
        apply_maintenance_snapshot(window, &snapshot);
    }
}
