use crate::form_state::PendingConfirm;
use crate::navigation::Route;
use crate::shell::Overlay;
use crate::*;
use chrono::{Local, TimeZone};
use xy_reader_app::{safe_error_text as se, CacheKind, CacheKindSummary, CacheOverview};
pub(crate) fn apply_maintenance_snapshot(window: &ReaderSliceWindow, snapshot: &MaintenanceState) {
    let rows = build_cache_rows(snapshot.cache_overview.as_ref());
    window.set_maintenance_cache_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
    let (summary, has_overview, empty) = match snapshot.cache_overview.as_ref() {
        Some(overview) => (
            format_cache_summary(overview),
            true,
            overview.total_entries == 0,
        ),
        None => (
            if snapshot.cache_error.is_some() {
                "无法读取缓存概览".to_string()
            } else {
                "正在读取缓存概览…".to_string()
            },
            false,
            false,
        ),
    };
    window.set_maintenance_cache_summary(summary.into());
    window.set_maintenance_cache_has_overview(has_overview);
    window.set_maintenance_cache_empty(empty);
    window.set_maintenance_cache_message(snapshot.cache_message.clone().unwrap_or_default().into());
    window.set_maintenance_cache_error(snapshot.cache_error.clone().unwrap_or_default().into());
    window
        .set_maintenance_backup_message(snapshot.backup_message.clone().unwrap_or_default().into());
    window.set_maintenance_latest_backup(
        snapshot
            .latest_backup_text
            .clone()
            .unwrap_or_default()
            .into(),
    );
    window.set_maintenance_entry_notice(snapshot.entry_notice.clone().unwrap_or_default().into());
    window.set_maintenance_diagnostics_message(
        snapshot
            .diagnostics_message
            .clone()
            .unwrap_or_default()
            .into(),
    );
    window.set_maintenance_error(snapshot.error.clone().unwrap_or_default().into());
}
fn build_cache_rows(overview: Option<&CacheOverview>) -> Vec<CacheKindRow> {
    let Some(overview) = overview else {
        return Vec::new();
    };
    overview
        .by_kind
        .iter()
        .map(cache_kind_row)
        .collect::<Vec<_>>()
}
fn cache_kind_row(row: &CacheKindSummary) -> CacheKindRow {
    CacheKindRow {
        kind: row.kind.as_str().unwrap_or("other").into(),
        label: row.kind.label().into(),
        count_text: format!("{} 条", row.entry_count).into(),
        bytes_text: format_bytes(row.byte_size).into(),
        accessed_text: row
            .last_accessed_at
            .map(|ms| format!("最近访问 {}", format_local_time(ms)))
            .unwrap_or_else(|| "从未访问".to_string())
            .into(),
        clearable: row.kind.is_clearable(),
    }
}
fn format_cache_summary(overview: &CacheOverview) -> String {
    if overview.total_entries == 0 {
        "共 0 条 · 占用 0 B · 暂无缓存".to_string()
    } else {
        format!(
            "共 {} 条 · 占用 {} · 最近访问 {}",
            overview.total_entries,
            format_bytes(overview.total_bytes),
            overview
                .latest_accessed_at
                .map(format_local_time)
                .unwrap_or_else(|| "—".to_string())
        )
    }
}
pub(crate) fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    const GB: u64 = 1024 * 1024 * 1024;
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}
fn format_local_time(ms: i64) -> String {
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|time| time.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}
/// 二次确认后执行缓存清理；维护页显示结果，阅读页保留 toast/错误提示。
pub(crate) fn confirm_clear_cache(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    kind: Option<CacheKind>,
) {
    let (snapshot, clear_outcome) = {
        let mut borrowed = state.borrow_mut();
        let result = borrowed.host.maintenance_mut().clear_cache(kind);
        let snapshot = borrowed.host.maintenance().snapshot();
        (snapshot, result)
    };
    apply_maintenance_snapshot(window, &snapshot);
    if window.get_current_route() == Route::Reader.code() {
        match clear_outcome {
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
                let cache_open = state.borrow().overlays.contains(Overlay::ReaderCache);
                if cache_open {
                    project_reader_cache(state, window);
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
                let cache_open = state.borrow().overlays.contains(Overlay::ReaderCache);
                if cache_open {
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
}
/// 登记维护页回调（XY-IMPL-020 R-2e / VS-18）：缓存概览与清理、备份/恢复、诊断与功能入口。
pub(crate) fn install_maintenance_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_maintenance(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let from_reader = state.borrow().routes.current() == Route::Reader;
            let session_error = if from_reader {
                leave_reader_session(&state)
            } else {
                None
            };
            {
                let mut borrowed = state.borrow_mut();
                // 打开设置页时重读系统主题（System 模式可能已随系统变化）。
                borrowed.host.appearance_mut().refresh_system_theme();
            }
            apply_appearance_to_window(&state, &window);
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.maintenance_mut().enter_page()
            };
            apply_maintenance_snapshot(&window, &snapshot);
            if let Some(error) = session_error {
                window.set_maintenance_error(format!("已离开阅读页，但{error}").into());
            }
            window.set_maintenance_restore_confirming(false);
            reset_route_to_shelf(&state, &window);
            state.borrow_mut().routes.push(Route::Maintenance);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_maintenance(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.host.maintenance_mut().cancel_restore();
            }
            window.set_maintenance_restore_confirming(false);
            let query = window.get_shelf_query().to_string();
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.routes.current() == Route::Maintenance {
                    borrowed.routes.back();
                } else {
                    borrowed.routes.clear_to(Route::Shelf);
                }
            }
            sync_route_projection(&state, &window);
            if state.borrow().routes.current() == Route::Shelf {
                refresh_shelf_view(&state, &window, &query);
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_refresh_cache(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.maintenance_mut().refresh_cache_overview()
            };
            apply_maintenance_snapshot(&window, &snapshot);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_request_clear_cache(move |kind_code| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let Some(kind) =
                CacheKind::from_code(kind_code.as_str()).filter(|kind| kind.is_clearable())
            else {
                eprintln!("未知或不可单独清理的缓存类型：{kind_code}");
                return;
            };
            open_confirm(
                &state,
                &window,
                PendingConfirm::ClearCache { kind: Some(kind) },
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_request_clear_all_cache(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_confirm(&state, &window, PendingConfirm::ClearCache { kind: None });
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_clear_chapter_cache(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            // 阅读页快捷入口同样必须经过统一确认框，不直接清理。
            open_confirm(
                &state,
                &window,
                PendingConfirm::ClearCache {
                    kind: Some(CacheKind::Chapter),
                },
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_export_backup(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (snapshot, error) = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                let app_version = borrowed.host.app_version().to_string();
                let result = borrowed
                    .host
                    .maintenance_mut()
                    .export_backup(now, &app_version);
                (borrowed.host.maintenance().snapshot(), result.err())
            };
            apply_maintenance_snapshot(&window, &snapshot);
            if let Some(error) = error {
                window.set_maintenance_error(se(&error, "导出备份失败，请稍后重试").into());
            }
            window.set_maintenance_restore_confirming(false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_export_diagnostics(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (snapshot, error) = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                let app_version = borrowed.host.app_version().to_string();
                let result = borrowed
                    .host
                    .maintenance_mut()
                    .export_diagnostics(now, &app_version);
                (borrowed.host.maintenance().snapshot(), result.err())
            };
            apply_maintenance_snapshot(&window, &snapshot);
            if let Some(error) = error {
                window.set_maintenance_error(se(&error, "导出诊断报告失败，请稍后重试").into());
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_restore_backup(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (snapshot, confirming, restored_settings) = {
                let mut borrowed = state.borrow_mut();
                if window.get_maintenance_restore_confirming() {
                    let outcome = borrowed.host.maintenance_mut().confirm_restore();
                    let succeeded = outcome.is_ok();
                    let mut settings = None;
                    if succeeded {
                        borrowed.host.refresh_after_restore();
                        settings = Some(borrowed.host.settings().current().clone());
                    }
                    (borrowed.host.maintenance().snapshot(), !succeeded, settings)
                } else {
                    // 只有确实读到备份并进入待确认状态时才点亮确认态；失败写入 snapshot.error。
                    let has_pending = matches!(
                        borrowed.host.maintenance_mut().request_restore(),
                        Ok(Some(_))
                    );
                    (borrowed.host.maintenance().snapshot(), has_pending, None)
                }
            };
            apply_maintenance_snapshot(&window, &snapshot);
            window.set_maintenance_restore_confirming(confirming);
            if let Some(settings) = restored_settings {
                apply_settings_to_window(&window, &settings);
                apply_appearance_to_window(&state, &window);
                let query = window.get_shelf_query().to_string();
                refresh_shelf_view(&state, &window, &query);
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_cancel_restore(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.maintenance_mut().cancel_restore();
                borrowed.host.maintenance().snapshot()
            };
            apply_maintenance_snapshot(&window, &snapshot);
            window.set_maintenance_restore_confirming(false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_maintenance_entry(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if index == 0 {
                // 书签入口已随 VS-08 接入真实书签列表。
                open_bookmarks_view(&state, &window);
                return;
            }
            if index == 1 {
                // 阅读记录已随 P1 统计切片接入真实首页/会话数据，不再停留在占位提示。
                open_home_view(&state, &window);
                return;
            }
            if (2..=4).contains(&index) {
                // 替换净化 / TXT 目录 / 词典入口已随 VS-09 接入真实规则中心。
                open_rules_view(&state, &window, index - 2);
                return;
            }
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                if borrowed.host.maintenance_mut().open_entry(index).is_none() {
                    eprintln!("未知维护入口：{index}");
                }
                borrowed.host.maintenance().snapshot()
            };
            apply_maintenance_snapshot(&window, &snapshot);
        });
    }
}
