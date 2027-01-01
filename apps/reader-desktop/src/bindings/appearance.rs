use xy_reader_app::{
    safe_error_text, AppearanceSettings, FontScale, ReadingError, ShelfDensity, ThemeMode,
};

use super::*;
use crate::*;

fn theme_mode_index(mode: ThemeMode) -> i32 {
    match mode {
        ThemeMode::System => 0,
        ThemeMode::Light => 1,
        ThemeMode::Dark => 2,
    }
}

fn font_scale_index(scale: FontScale) -> i32 {
    match scale {
        FontScale::Small => 0,
        FontScale::Normal => 1,
        FontScale::Large => 2,
    }
}

fn shelf_density_index(density: ShelfDensity) -> i32 {
    match density {
        ShelfDensity::Comfortable => 0,
        ShelfDensity::Compact => 1,
    }
}

/// 唯一外观投影入口：把 `AppearanceFeature` 状态写到根主题、书架和设置页控件。
/// 阅读正文的 `ReaderSettings` 投影仍由 `apply_settings_to_window` 独立完成，二者互不覆盖。
pub(crate) fn apply_appearance_to_window(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (dark, scale, show_covers, density, theme_mode, font_scale, density_index, error) = {
        let borrowed = state.borrow();
        let feature = borrowed.host.appearance();
        (
            feature.effective_dark(),
            feature.font_scale().factor(),
            feature.show_covers(),
            feature.shelf_density(),
            theme_mode_index(feature.theme_mode()),
            font_scale_index(feature.font_scale()),
            shelf_density_index(feature.shelf_density()),
            feature.error().map(clean_error_text).unwrap_or_default(),
        )
    };
    window.set_theme_dark(dark);
    window.set_font_scale(scale);

    let shelf = window.global::<ShelfUi>();
    shelf.set_shelf_show_covers(show_covers);
    shelf.set_shelf_density(shelf_density_index(density));

    let maintenance = window.global::<MaintenanceUi>();
    maintenance.set_maintenance_appearance_theme_mode(theme_mode);
    maintenance.set_maintenance_appearance_font_scale(font_scale);
    maintenance.set_maintenance_appearance_show_covers(show_covers);
    maintenance.set_maintenance_appearance_density(density_index);
    maintenance.set_maintenance_appearance_error(error.into());
    maintenance.set_maintenance_appearance_effective_text(
        format!(
            "当前实际：{} · 修改即时生效并保存；阅读正文主题与字号不受影响。",
            if dark { "深色" } else { "浅色" }
        )
        .into(),
    );
}

fn run_appearance_action(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    action: impl FnOnce(
        &mut xy_reader_app::AppearanceFeature,
    ) -> Result<AppearanceSettings, ReadingError>,
) {
    let outcome = {
        let mut borrowed = state.borrow_mut();
        action(borrowed.host.appearance_mut())
    };
    let toast = match outcome {
        Ok(_) => String::new(),
        Err(error) => {
            crate::log_warn!("外观设置保存失败：{error}");
            state
                .borrow()
                .host
                .appearance()
                .error()
                .map(str::to_string)
                .unwrap_or_else(|| safe_error_text(&error, "保存外观设置失败，请稍后重试"))
        }
    };
    apply_appearance_to_window(state, window);
    // XY-SPEC-003 v2.3：卡片/列表切换会改变书架列数，当前在书架页时重建行模型。
    if state.borrow().routes.current() == Route::Shelf {
        let query = window.global::<ShelfUi>().get_shelf_query().to_string();
        refresh_shelf_view(state, window, &query);
    }
    // GAP-076：跨页可见的全局轻量提示，不覆盖阅读浮层/书架/发现页专属错误槽。
    window.set_app_toast(toast.into());
}

/// 登记应用外观回调（VS-19 维护页「应用外观」区块）；不触碰阅读设置回调。
pub(crate) fn install_appearance_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_set_maintenance_appearance_theme_mode(move |index| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let mode = match index {
                    1 => ThemeMode::Light,
                    2 => ThemeMode::Dark,
                    _ => ThemeMode::System,
                };
                run_appearance_action(&state, &window, |feature| feature.set_theme_mode(mode));
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_set_maintenance_appearance_font_scale(move |index| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let scale = match index {
                    0 => FontScale::Small,
                    2 => FontScale::Large,
                    _ => FontScale::Normal,
                };
                run_appearance_action(&state, &window, |feature| feature.set_font_scale(scale));
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_set_maintenance_appearance_show_covers(move |show| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                run_appearance_action(&state, &window, |feature| feature.set_show_covers(show));
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_set_maintenance_appearance_density(move |index| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let density = if index == 1 {
                    ShelfDensity::Compact
                } else {
                    ShelfDensity::Comfortable
                };
                run_appearance_action(&state, &window, |feature| {
                    feature.set_shelf_density(density)
                });
            });
    }
}
