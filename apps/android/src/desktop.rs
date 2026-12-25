//! 桌面端（Windows / Linux 开发）共享配置与入口。
//!
//! Android 与桌面端复用同一套 `UiContext`、核心服务与 Slint 界面；
//! 平台差异只集中在窗口尺寸、数据目录与阅读版心参数。

use std::path::PathBuf;

pub const WINDOW_WIDTH: f32 = 1280.0;
pub const WINDOW_HEIGHT: f32 = 800.0;
pub const MIN_WINDOW_WIDTH: f32 = 960.0;
pub const MIN_WINDOW_HEIGHT: f32 = 640.0;
pub const READER_VIEWPORT: (f32, f32) = (1120.0, 760.0);
pub const READER_MARGIN_TOP: f32 = 64.0;
pub const READER_MARGIN_SIDE: f32 = 190.0;
pub const READER_MARGIN_BOTTOM: f32 = 84.0;

/// 数据目录优先级：显式环境变量 → Windows `%APPDATA%` → XDG → HOME → 可执行文件同级。
pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("XINGYUE_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return PathBuf::from(appdata).join("XingYue");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("xingyue");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".local/share/xingyue");
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("xingyue-data")))
        .unwrap_or_else(|| PathBuf::from("xingyue-data"))
}

/// 桌面入口：确保数据目录存在后启动共享 UI。
pub fn launch() {
    let dir = data_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("无法创建星阅数据目录 {}：{e}", dir.display());
        return;
    }
    crate::run_desktop(dir);
}
