//! 网络代理设置 Binder（XY-PLAN-023 Wave 4 / CHAIN-04）。
//! 只做 UI 投影与保存后切换共享 ProxyHandle；载荷校验/持久化由 App Feature 负责，不泄露代理凭据。

use crate::*;
use xy_reader_app::{NetworkSettingsState, ProxyMode};
use xy_reader_net::ProxyPolicy;

fn mode_index(mode: ProxyMode) -> i32 {
    match mode {
        ProxyMode::System => 0,
        ProxyMode::Direct => 1,
        ProxyMode::Manual => 2,
    }
}

fn app_data_dir(state: &AppState) -> std::path::PathBuf {
    state
        .cover_cache_dir
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| state.cover_cache_dir.clone())
}

fn browser_assist_status_text(state: &AppState) -> String {
    crate::composition::browser_assist::status_text(&app_data_dir(state))
}

fn project_network_state(
    state: &AppState,
    window: &ReaderSliceWindow,
    snapshot: &NetworkSettingsState,
) {
    let ui = window.global::<MaintenanceUi>();
    ui.set_network_mode(mode_index(snapshot.settings.proxy_mode));
    ui.set_network_url(
        snapshot
            .settings
            .manual_proxy_url
            .clone()
            .unwrap_or_default()
            .into(),
    );
    ui.set_network_summary(snapshot.settings.summary_text().into());
    ui.set_network_message(snapshot.message.clone().unwrap_or_default().into());
    ui.set_network_error(snapshot.error.clone().unwrap_or_default().into());
    ui.set_browser_assist_enabled(snapshot.settings.browser_assist_enabled);
    ui.set_browser_assist_status(browser_assist_status_text(state).into());
}

/// 打开维护页或启动时重读网络设置：损坏时展示安全中文错误而不是覆盖原值。
pub(crate) fn refresh_network_settings_surface(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let snapshot = {
        let mut borrowed = state.borrow_mut();
        if borrowed.host.network_settings_mut().load().is_err() {
            // 错误已写入 Feature 状态并投影到卡片，不覆盖原存储。
        }
        borrowed.host.network_settings().state()
    };
    project_network_state(&state.borrow(), window, &snapshot);
}

pub(crate) fn install_network_settings_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_set_network_mode(move |mode| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                window
                    .global::<MaintenanceUi>()
                    .set_network_mode(mode.clamp(0, 2));
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_save_network_settings(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let ui = window.global::<MaintenanceUi>();
                let mode = match ui.get_network_mode() {
                    1 => ProxyMode::Direct,
                    2 => ProxyMode::Manual,
                    _ => ProxyMode::System,
                };
                let url = ui.get_network_url().trim().to_string();
                let manual = if mode == ProxyMode::Manual && !url.is_empty() {
                    Some(url)
                } else {
                    None
                };
                let saved = state
                    .borrow_mut()
                    .host
                    .network_settings_mut()
                    .save(mode, manual);
                match saved {
                    Ok(settings) => {
                        // 保存成功后下一请求立即使用新策略；共享句柄递增代次清空旧代理客户端缓存。
                        state
                            .borrow()
                            .proxy
                            .set(ProxyPolicy::from_settings(&settings));
                        let snapshot = state.borrow().host.network_settings().state();
                        project_network_state(&state.borrow(), &window, &snapshot);
                    }
                    Err(_) => {
                        // 失败保留用户输入与上次生效策略，只内联显示安全中文原因。
                        let snapshot = state.borrow().host.network_settings().state();
                        let ui = window.global::<MaintenanceUi>();
                        ui.set_network_message("".into());
                        ui.set_network_error(snapshot.error.unwrap_or_default().into());
                    }
                }
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_refresh_network_settings(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                refresh_network_settings_surface(&state, &window);
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_toggle_browser_assist(move |enabled| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let saved = state
                    .borrow_mut()
                    .host
                    .network_settings_mut()
                    .set_browser_assist(enabled);
                let ui = window.global::<MaintenanceUi>();
                ui.set_browser_assist_error("".into());
                match saved {
                    Ok(settings) => {
                        state
                            .borrow()
                            .browser_assist
                            .set_enabled(settings.browser_assist_enabled);
                        let installed = crate::composition::browser_assist::is_installed(
                            &app_data_dir(&state.borrow()),
                        );
                        ui.set_browser_assist_enabled(settings.browser_assist_enabled);
                        ui.set_browser_assist_status(
                            browser_assist_status_text(&state.borrow()).into(),
                        );
                        ui.set_browser_assist_message(if enabled && !installed {
                            "已开启；请先安装组件后才会在遇到验证时生效".into()
                        } else if enabled {
                            "已开启；仅在遇到站点验证时临时启动".into()
                        } else {
                            "已关闭；不会启动浏览器验证组件".into()
                        });
                    }
                    Err(_) => {
                        ui.set_browser_assist_message("".into());
                        ui.set_browser_assist_error("保存浏览器验证设置失败，请稍后重试".into());
                    }
                }
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_install_browser_assist(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let dir = app_data_dir(&state.borrow());
                let ui = window.global::<MaintenanceUi>();
                match crate::composition::browser_assist::install_from_picker(&dir) {
                    Ok(false) => {}
                    Err(message) => {
                        ui.set_browser_assist_message("".into());
                        ui.set_browser_assist_error(message.into());
                    }
                    Ok(true) => {
                        ui.set_browser_assist_error("".into());
                        ui.set_browser_assist_status(
                            browser_assist_status_text(&state.borrow()).into(),
                        );
                        ui.set_browser_assist_message(
                            "组件已安装；只有开启后遇到验证时才会临时启动".into(),
                        );
                    }
                }
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<MaintenanceUi>()
            .on_uninstall_browser_assist(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let dir = app_data_dir(&state.borrow());
                let ui = window.global::<MaintenanceUi>();
                match crate::composition::browser_assist::uninstall(&dir) {
                    Ok(()) => {
                        ui.set_browser_assist_error("".into());
                        ui.set_browser_assist_status(
                            browser_assist_status_text(&state.borrow()).into(),
                        );
                        ui.set_browser_assist_message("组件已卸载；不会驻留任何浏览器进程".into());
                    }
                    Err(message) => {
                        ui.set_browser_assist_message("".into());
                        ui.set_browser_assist_error(message.into());
                    }
                }
            });
    }
}
