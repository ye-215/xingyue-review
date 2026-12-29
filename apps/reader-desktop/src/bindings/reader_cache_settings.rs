//! 阅读设置「缓存」子页 Binder（XY-PLAN-025 Phase 6A / XY-SPEC-003 §2.13.4）。
//! 只做只读投影与回调转发；设置校验/持久化在 Host Feature，统计来自 Maintenance 概览。

use crate::form_state::PendingConfirm;
use crate::*;
use std::cell::RefCell;
use std::rc::Rc;
use xy_reader_app::{CacheKind, CacheSettings, CacheSettingsFeature, ReadingError};

fn chapter_used_bytes(state: &AppState) -> Option<u64> {
    state
        .host
        .maintenance()
        .snapshot()
        .cache_overview
        .as_ref()
        .map(|overview| {
            overview
                .by_kind
                .iter()
                .find(|row| row.kind == CacheKind::Chapter)
                .map(|row| row.byte_size)
                .unwrap_or(0)
        })
}

/// 投影缓存设置与正文缓存占用；统计未知时显示「缓存统计暂不可用」，不伪造 0。
pub(crate) fn refresh_reader_cache_settings(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (settings, error, used) = {
        let borrowed = state.borrow();
        (
            borrowed.host.cache_settings().settings().clone(),
            borrowed
                .host
                .cache_settings()
                .error()
                .unwrap_or_default()
                .to_string(),
            chapter_used_bytes(&borrowed),
        )
    };
    let ui = window.global::<crate::ReaderUi>();
    ui.set_reader_cache_auto_enabled(settings.auto_enabled);
    ui.set_reader_cache_prefetch_next(settings.prefetch_next as i32);
    ui.set_reader_cache_prefetch_prev(settings.prefetch_prev as i32);
    ui.set_reader_cache_threshold(settings.threshold_percent as i32);
    ui.set_reader_cache_wifi_only(settings.wifi_only);
    ui.set_reader_cache_quota_mib(settings.quota_mib as i32);
    ui.set_reader_cache_used_bytes(used.unwrap_or(0) as f32);
    let used_text = match used {
        Some(bytes) => format!(
            "正文缓存已占用 {} / {} MiB（{} 项配额上限）",
            format_bytes(bytes),
            settings.quota_mib,
            "LRU 超水位回收"
        ),
        None => "正文缓存统计暂不可用".to_string(),
    };
    ui.set_reader_cache_used_text(used_text.into());
    ui.set_reader_cache_settings_error(error.into());
}

fn apply_cache_settings_action<F>(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    action: F,
) where
    F: FnOnce(&mut CacheSettingsFeature) -> Result<CacheSettings, ReadingError>,
{
    {
        let mut borrowed = state.borrow_mut();
        // 失败已写入 Feature 的 error 并投影到子页；保持上次成功值不变。
        match action(borrowed.host.cache_settings_mut()) {
            Ok(_) => {}
            Err(_) => {}
        }
    }
    refresh_reader_cache_settings(state, window);
}

pub(crate) fn install_reader_cache_settings_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    refresh_reader_cache_settings(state, window);
    let ui = window.global::<crate::ReaderUi>();
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_auto(move |enabled| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_cache_settings_action(&state, &window, |feature| {
                feature.set_auto_enabled(enabled)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_wifi_only(move |enabled| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_cache_settings_action(&state, &window, |feature| {
                feature.set_wifi_only(enabled)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_prefetch_next(move |value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_cache_settings_action(&state, &window, |feature| {
                feature.set_prefetch_next(value)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_prefetch_prev(move |value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_cache_settings_action(&state, &window, |feature| {
                feature.set_prefetch_prev(value)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_threshold(move |value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_cache_settings_action(&state, &window, |feature| {
                feature.set_threshold_percent(value)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_set_reader_cache_quota(move |value| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_cache_settings_action(&state, &window, |feature| {
                feature.set_quota_mib(value)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        ui.on_clear_chapter_cache(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            // 阅读设置子页同样进入统一二次确认，不直接清理。
            open_confirm(
                &state,
                &window,
                PendingConfirm::ClearCache {
                    kind: Some(CacheKind::Chapter),
                },
            );
        });
    }
}
