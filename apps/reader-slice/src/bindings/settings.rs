use super::*;
use crate::*;

pub(crate) fn apply_settings_to_window(window: &ReaderSliceWindow, settings: &ReaderSettings) {
    window.set_page_font_size(settings.font_size_px);
    window.set_font_size_text(format!("{:.0} px", settings.font_size_px).into());
    window.set_line_height_text(format!("行距 {:.1}", settings.line_height).into());
    let paragraph_label = if settings.paragraph_spacing_em < 0.4 {
        "小"
    } else if settings.paragraph_spacing_em < 1.05 {
        "中"
    } else {
        "大"
    };
    window.set_paragraph_spacing_text(format!("段距 {paragraph_label}").into());
    window.set_indent_text(
        if settings.first_line_indent_em > 0.5 {
            "首行缩进 2 字"
        } else {
            "首行缩进 无"
        }
        .into(),
    );
    window.set_font_family_text(format!("字体 {}", settings.font_family_label()).into());
    window.set_theme_index(match settings.reading_theme {
        ReadingTheme::Paper => 0,
        ReadingTheme::EyeCare => 1,
        ReadingTheme::Dark => 2,
    });
    window.set_turn_mode_index(match settings.page_turn_mode {
        PageTurnMode::Cover => 0,
        PageTurnMode::Slide => 1,
        PageTurnMode::Scroll => 2,
    });
}

pub(crate) fn commit_settings(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (snapshot, settings, error) = {
        let mut state = state.borrow_mut();
        let applied = state.host.sync_reader_settings();
        let error = if applied {
            state.host.reader().last_error().map(str::to_string)
        } else {
            state
                .host
                .reader()
                .last_error()
                .map(str::to_string)
                .or_else(|| Some("排版失败，已回滚阅读设置".to_string()))
        };
        (
            state.host.reader().snapshot(),
            state.host.settings().current().clone(),
            error,
        )
    };
    apply_settings_to_window(window, &settings);
    apply_snapshot(window, &snapshot);
    rebuild_reader_page(state, window, &snapshot, &settings);
    if let Some(error) = error {
        window.set_error_text(error.into());
    } else {
        window.set_error_text("".into());
    }
}

pub(crate) fn run_settings_action<F>(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    action: F,
) where
    F: FnOnce(&mut ReaderSettingsFeature) -> Result<ReaderSettings, ReadingError>,
{
    let outcome = {
        let mut state = state.borrow_mut();
        action(state.host.settings_mut())
    };
    match outcome {
        Ok(_) => commit_settings(state, window),
        Err(error) => window.set_error_text(error.to_string().into()),
    }
}

/// 登记阅读设置回调（XY-IMPL-020 R-2b）；不再写入 main.rs。
pub(crate) fn install_settings_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    macro_rules! simple_action {
        ($callback:ident, $action:expr) => {{
            let state = state.clone();
            let ui_weak = window.as_weak();
            window.$callback(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                run_settings_action(&state, &window, $action);
            });
        }};
    }
    simple_action!(
        on_decrease_font_size,
        |settings: &mut ReaderSettingsFeature| { settings.decrease_font_size() }
    );
    simple_action!(
        on_increase_font_size,
        |settings: &mut ReaderSettingsFeature| { settings.increase_font_size() }
    );
    simple_action!(
        on_toggle_font_family,
        |settings: &mut ReaderSettingsFeature| { settings.toggle_font_family() }
    );
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_cycle_line_height(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let current = state.borrow().host.settings().current().line_height;
            let steps = [1.4f32, 1.6, 1.8, 2.0];
            let next = steps
                .iter()
                .copied()
                .find(|value| *value > current + 0.01)
                .unwrap_or(steps[0]);
            run_settings_action(&state, &window, move |settings| {
                settings.set_line_height(next)
            });
        });
    }
    simple_action!(
        on_cycle_paragraph_spacing,
        |settings: &mut ReaderSettingsFeature| settings.step_paragraph_spacing()
    );
    simple_action!(
        on_toggle_first_line_indent,
        |settings: &mut ReaderSettingsFeature| settings.toggle_first_line_indent()
    );
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_set_reading_theme(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let theme = match index {
                1 => ReadingTheme::EyeCare,
                2 => ReadingTheme::Dark,
                _ => ReadingTheme::Paper,
            };
            run_settings_action(&state, &window, move |settings| {
                settings.set_reading_theme(theme)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_set_page_turn_mode(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let mode = match index {
                1 => PageTurnMode::Slide,
                2 => PageTurnMode::Scroll,
                _ => PageTurnMode::Cover,
            };
            run_settings_action(&state, &window, move |settings| {
                settings.set_page_turn_mode(mode)
            });
        });
    }
    simple_action!(on_reset_settings, |settings: &mut ReaderSettingsFeature| {
        settings.reset_defaults()
    });
}
