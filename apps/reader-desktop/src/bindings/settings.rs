use super::*;
use crate::*;
use xy_reader_app::ScriptMode;

/// 把 ReaderSettings 投影到阅读设置 UI（XY-DESIGN-006 补充 3 整合原型控件范围）。
pub(crate) fn apply_settings_to_window(window: &ReaderSliceWindow, settings: &ReaderSettings) {
    window.set_page_font_size(settings.font_size_px);
    window.set_font_size_text(format!("{:.0} px", settings.font_size_px).into());
    let ui = window.global::<ReaderUi>();
    ui.set_line_height_text(format!("{:.2}", settings.line_height).into());
    ui.set_paragraph_spacing_text(format!("{:.2} em", settings.paragraph_spacing_em).into());
    ui.set_indent_text(
        if settings.first_line_indent_em >= 1.5 {
            "首行缩进 2 字"
        } else if settings.first_line_indent_em >= 0.5 {
            "首行缩进 1 字"
        } else {
            "不缩进"
        }
        .into(),
    );
    // 字间距滑块内部 0–50 对应 0.00–0.50em（步进 0.01em），显示两位小数。
    let letter_step = (settings.letter_spacing_em * 100.0).round() as i32;
    ui.set_reader_letter_spacing_step(letter_step.clamp(0, 50));
    ui.set_reader_letter_spacing_text(format!("{:.2} em", settings.letter_spacing_em).into());
    let line_step = ((settings.line_height - 1.0) / 0.05).round() as i32;
    ui.set_reader_line_height_step(line_step.clamp(0, 40));
    let paragraph_step = (settings.paragraph_spacing_em * 10.0).round() as i32;
    ui.set_reader_paragraph_spacing_step(paragraph_step.clamp(0, 30));
    ui.set_reader_script_mode(match settings.script_mode {
        ScriptMode::Simplified => 0,
        ScriptMode::Traditional => 1,
    });
    ui.set_reader_script_convert(settings.script_convert);
    window.set_theme_index(match settings.reading_theme {
        ReadingTheme::Paper => 0,
        ReadingTheme::EyeCare => 1,
        ReadingTheme::Dark => 2,
        ReadingTheme::Bean => 3,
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
    if settings.page_turn_mode == PageTurnMode::Scroll {
        if !super::rebuild_scroll_reader_page(state, window, &snapshot, true) {
            state.borrow_mut().reader_scroll_active = false;
            rebuild_reader_page(state, window, &snapshot, &settings);
            window.set_error_text("当前章节不支持滚动排版，已回退分页显示".into());
        }
    } else {
        state.borrow_mut().reader_scroll_active = false;
        rebuild_reader_page(state, window, &snapshot, &settings);
    }
    // 字体族变化（选择/下载/导入/删除/重置）后同步字体弹层选中项与按钮状态。
    super::sync_font_catalog(state, window);
    if let Some(error) = error {
        window.set_error_text(error.into());
    } else {
        window.set_error_text("".into());
    }
}

/// 执行一次设置动作并提交重排；返回是否成功（供字体切换失败回滚判断）。
pub(crate) fn run_settings_action<F>(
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
    match outcome {
        Ok(_) => {
            commit_settings(state, window);
            true
        }
        Err(error) => {
            window.set_error_text(error.to_string().into());
            false
        }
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
                3 => ReadingTheme::Bean,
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
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_set_letter_spacing(move |step| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let em = (step.clamp(0, 50) as f32) * 0.01;
            run_settings_action(&state, &window, move |settings| {
                settings.set_letter_spacing_em(em)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_set_line_height(move |step| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let line_height = 1.0 + (step.clamp(0, 40) as f32) * 0.05;
            run_settings_action(&state, &window, move |settings| {
                settings.set_line_height(line_height)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_set_paragraph_spacing(move |step| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let em = (step.clamp(0, 30) as f32) * 0.1;
            run_settings_action(&state, &window, move |settings| {
                settings.set_paragraph_spacing_em(em)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_set_script_mode(move |mode| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let script_mode = if mode == 1 {
                ScriptMode::Traditional
            } else {
                ScriptMode::Simplified
            };
            run_settings_action(&state, &window, move |settings| {
                settings.set_script_mode(script_mode)
            });
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui_handle = window.global::<ReaderUi>();
        ui_handle.on_toggle_script_convert(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let next = !state.borrow().host.settings().current().script_convert;
            run_settings_action(&state, &window, move |settings| {
                settings.set_script_convert(next)
            });
        });
    }
    simple_action!(on_reset_settings, |settings: &mut ReaderSettingsFeature| {
        settings.reset_defaults()
    });
}
