//! 可选浏览器验证组件的桌面装配（XY-PLAN-023 Wave 5D）：bindings 只调用本模块，不直接依赖平台 crate。

use std::path::Path;

use std::sync::Arc;

use xy_reader_model::ports::ChallengePageSolver;
use xy_reader_platform::browser::assist::{
    component_status, install_component_bundle, uninstall_component, webview2_runtime_supported,
};
use xy_reader_platform::files::{pick_single_file, FileDialogFilter, FileDialogOptions};
use xy_reader_platform::BrowserAssistControl;

pub(crate) fn sidecar_control(
    app_data_dir: std::path::PathBuf,
    enabled: bool,
) -> BrowserAssistControl {
    let limit = if crate::composition::tier::low_memory_tier() {
        1
    } else {
        2
    };
    BrowserAssistControl::new_with_limit(app_data_dir, enabled, limit)
}

pub(crate) fn status_text(app_data_dir: &Path) -> String {
    let status = component_status(app_data_dir);
    if !status.installed {
        return "组件未安装".into();
    }
    if !webview2_runtime_supported() {
        return "已安装（当前系统不支持 WebView2）".into();
    }
    if !status.runtime_available {
        return "已安装 · 系统缺少 WebView2 运行时".into();
    }
    "已安装 · 运行时就绪".into()
}

pub(crate) fn is_installed(app_data_dir: &Path) -> bool {
    component_status(app_data_dir).installed
}

/// 弹出本地文件选择器并安装组件；返回安全中文错误，不暴露平台细节。
pub(crate) fn install_from_picker(app_data_dir: &Path) -> Result<bool, String> {
    let options = FileDialogOptions {
        title: "选择浏览器验证组件包（xingyue-browser-assist-windows.zip 或 browser-assist.exe）"
            .into(),
        filters: vec![
            FileDialogFilter {
                name: "浏览器验证组件包".into(),
                extensions: vec!["zip".into(), "exe".into()],
            },
            FileDialogFilter {
                name: "全部文件".into(),
                extensions: vec!["*".into()],
            },
        ],
        start_dir: None,
    };
    match pick_single_file(&options) {
        Ok(None) => Ok(false),
        Err(_) => Err("无法打开文件选择器，请稍后重试".into()),
        Ok(Some(path)) => install_component_bundle(app_data_dir, &path)
            .map(|_| true)
            .map_err(|_| {
                "安装失败：请选择有效的组件包（xingyue-browser-assist-windows.zip，或与 WebView2Loader.dll 同目录的 browser-assist.exe）"
                    .into()
            }),
    }
}

pub(crate) fn uninstall(app_data_dir: &Path) -> Result<(), String> {
    uninstall_component(app_data_dir).map_err(|_| "卸载失败，请关闭占用组件的程序后重试".into())
}

/// UI/壳层可持有的句柄（避免 AppState 直接引用平台 crate）：共享开关与 sidecar 求解器注入。
#[derive(Clone)]
pub(crate) struct BrowserAssistHandle {
    control: BrowserAssistControl,
}

impl BrowserAssistHandle {
    pub(crate) fn new(control: BrowserAssistControl) -> Self {
        Self { control }
    }

    pub(crate) fn set_enabled(&self, enabled: bool) {
        self.control.set_enabled(enabled);
    }

    pub(crate) fn solver(&self) -> Arc<dyn ChallengePageSolver> {
        self.control.solver()
    }
}
