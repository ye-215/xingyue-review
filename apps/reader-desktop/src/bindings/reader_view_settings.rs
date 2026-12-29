//! 阅读设置 → 排版：视图模式（单页/双页）与双页外观（隐藏页缝/隐藏纸张边界）回调。

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;
use xy_reader_app::{ReaderSettings, ReaderSettingsFeature, ReaderViewMode, ReadingError};

use crate::{AppState, ReaderSliceWindow, ReaderUi, WindowUiExt};

use super::settings::run_settings_action;

/// 仅更新双页装饰设置并投影两个布尔属性；不提交排版、不重建页图。
/// 设置保存失败时 `ReaderSettingsFeature` 保留旧值，UI 同步回当前值并展示错误。
fn run_decoration_action<F>(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    action: F,
) -> bool
where
    F: FnOnce(&mut ReaderSettingsFeature) -> Result<ReaderSettings, ReadingError>,
{
    let outcome = {
        let mut state = state.borrow_mut();
        action(state.host.settings_mut())
    };
    let settings = state.borrow().host.settings().current().clone();
    let ui = window.global::<ReaderUi>();
    ui.set_reader_hide_page_seam(settings.hide_page_seam);
    ui.set_reader_hide_page_border(settings.hide_page_border);
    match outcome {
        Ok(_) => {
            window.set_error_text("".into());
            true
        }
        Err(error) => {
            window.set_error_text(error.to_string().into());
            false
        }
    }
}

pub(crate) fn install_reader_view_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_set_view_mode(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let mode = if index == 1 {
                ReaderViewMode::Double
            } else {
                ReaderViewMode::Single
            };
            run_settings_action(&state, &window, move |settings| {
                settings.set_view_mode(mode)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_set_hide_page_seam(move |hidden| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            run_decoration_action(&state, &window, move |settings| {
                settings.set_hide_page_seam(hidden)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_set_hide_page_border(move |hidden| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            run_decoration_action(&state, &window, move |settings| {
                settings.set_hide_page_border(hidden)
            });
        });
    }
}
