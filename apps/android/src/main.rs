//! 星阅 Windows / 桌面端入口。
//!
//! 复用 Android 壳同一套 `app_core`、共享 UI 与核心服务；平台入口统一放在 `desktop` 模块。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_os = "android"))]
fn main() {
    xingyue_android::desktop::launch();
}

#[cfg(target_os = "android")]
fn main() {}
