//! 设置「数据与存储」子页 Binder（XY-PLAN-025 Phase 6C / XY-SPEC-003 §2.13.4）。
//! 数据位置更改/恢复默认仅在 Windows 且未被环境变量锁定时可用；写入指针后重启生效。
//! 配额复用 `cache.settings`；占用明细来自 Maintenance 缓存概览，不伪造统计。

use crate::*;
use std::cell::RefCell;
use std::rc::Rc;
use xy_reader_app::safe_error_text;

fn cache_breakdown_text(state: &AppState) -> (f64, String) {
    let snapshot = state.host.maintenance().snapshot();
    match snapshot.cache_overview.as_ref() {
        None => (0.0, "缓存统计暂不可用".to_string()),
        Some(overview) => {
            let total: u64 = overview.by_kind.iter().map(|row| row.byte_size).sum();
            let parts: Vec<String> = overview
                .by_kind
                .iter()
                .filter(|row| row.byte_size > 0 || row.entry_count > 0)
                .map(|row| format!("{} {}", row.kind.label(), format_bytes(row.byte_size)))
                .collect();
            let detail = if parts.is_empty() {
                "暂无缓存内容".to_string()
            } else {
                parts.join(" · ")
            };
            (
                total as f64,
                format!("共 {}：{detail}", format_bytes(total)),
            )
        }
    }
}

fn lock_reason(state: &AppState) -> String {
    if state.storage_env_locked {
        return "数据位置由环境变量 XINGYUE_DATA_DIR 固定，应用内不可更改".to_string();
    }
    if !composition::storage_location::change_supported() {
        return "当前平台不支持在应用内更改数据位置".to_string();
    }
    if !composition::storage_location::pointer_available() {
        return "无法确定数据位置配置文件路径，应用内不可更改".to_string();
    }
    String::new()
}

/// 投影数据位置、配额、占用与状态；没有概览时显示暂不可用。
pub(crate) fn refresh_storage_settings_surface(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (location_label, editable, reason, quota, error, message, used, breakdown) = {
        let borrowed = state.borrow();
        let reason = lock_reason(&borrowed);
        let (used, breakdown) = cache_breakdown_text(&borrowed);
        (
            borrowed.storage_location.display().to_string(),
            reason.is_empty(),
            reason,
            borrowed.host.cache_settings().settings().quota_mib as i32,
            borrowed.storage_error.clone().unwrap_or_default(),
            borrowed.storage_message.clone().unwrap_or_default(),
            used,
            breakdown,
        )
    };
    let ui = window.global::<crate::MaintenanceUi>();
    ui.set_storage_location_label(location_label.into());
    ui.set_storage_location_editable(editable);
    ui.set_storage_lock_reason(reason.into());
    ui.set_storage_quota_mib(quota);
    ui.set_storage_used_bytes(used as f32);
    ui.set_storage_cache_breakdown(breakdown.into());
    ui.set_storage_error(error.into());
    ui.set_storage_message(message.into());
}

pub(crate) fn install_storage_settings_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    refresh_storage_settings_surface(state, window);
    let ui = window.global::<crate::MaintenanceUi>();
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_change_storage_location(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (editable, current) = {
                let borrowed = state.borrow();
                (
                    lock_reason(&borrowed).is_empty(),
                    borrowed.storage_location.clone(),
                )
            };
            if !editable {
                return;
            }
            let outcome =
                composition::storage_location::pick_new_data_dir().and_then(
                    |picked| match picked {
                        None => Ok(None),
                        Some(target) => {
                            composition::storage_location::change_location(&current, &target)?;
                            Ok(Some(target))
                        }
                    },
                );
            {
                let mut borrowed = state.borrow_mut();
                match outcome {
                    Ok(Some(target)) => {
                        borrowed.storage_error = None;
                        borrowed.storage_message = Some(format!(
                            "已设置新的数据位置：{}，重启应用后生效",
                            target.display()
                        ));
                    }
                    Ok(None) => {}
                    Err(message) => {
                        borrowed.storage_error = Some(message);
                        borrowed.storage_message = None;
                    }
                }
            }
            refresh_storage_settings_surface(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_reset_storage_location(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (editable, is_default) = {
                let borrowed = state.borrow();
                (
                    lock_reason(&borrowed).is_empty(),
                    borrowed.storage_is_default,
                )
            };
            if !editable {
                return;
            }
            let outcome = if is_default {
                Ok(())
            } else {
                composition::storage_location::reset_default_location()
            };
            {
                let mut borrowed = state.borrow_mut();
                match outcome {
                    Ok(()) => {
                        borrowed.storage_error = None;
                        borrowed.storage_message =
                            Some("已恢复默认数据位置，重启应用后生效".into());
                    }
                    Err(message) => {
                        borrowed.storage_error = Some(message);
                        borrowed.storage_message = None;
                    }
                }
            }
            refresh_storage_settings_surface(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_storage_quota(move |value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                let result = borrowed.host.cache_settings_mut().set_quota_mib(value);
                match &result {
                    Ok(_) => {
                        borrowed.storage_error = None;
                        borrowed.storage_message = Some(format!("正文缓存配额已设为 {value} MiB"));
                    }
                    Err(error) => {
                        borrowed.storage_error =
                            Some(safe_error_text(error, "保存缓存配额失败，请稍后重试"));
                        borrowed.storage_message = None;
                    }
                }
            }
            refresh_storage_settings_surface(&state, &window);
            super::refresh_reader_cache_settings(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_refresh_storage_usage(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().storage_error = None;
            super::maintenance_tasks::refresh_cache_async(&state, &window);
            refresh_storage_settings_surface(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_maintenance_category(move |category| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().maintenance_category = category.clamp(0, 1);
            window
                .global::<crate::MaintenanceUi>()
                .set_maintenance_category(category.clamp(0, 1));
            refresh_storage_settings_surface(&state, &window);
        });
    }
}
