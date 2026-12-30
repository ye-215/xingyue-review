//! 浏览器验证组件的运行时开关与网络挑战端口适配（XY-PLAN-023 Wave 5D）。
//! 默认关闭；仅当开关开启、组件已安装且运行时可用时，每次挑战临时启动 sidecar。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use xy_reader_model::ports::{ChallengePage, ChallengePageSolver, ChallengeSolveError};
use xy_reader_model::SourceCancel;

use super::assist::{component_binary, webview2_runtime_available, SidecarBrowserSolver};
use super::{BrowserError, BrowserSolveRequest, BrowserSolver};

/// 共享控制句柄：桌面壳在开关/安装/卸载时更新；网络层只读取，不启动任何驻留进程。
#[derive(Clone)]
pub struct BrowserAssistControl {
    app_data_dir: PathBuf,
    enabled: Arc<AtomicBool>,
}

impl BrowserAssistControl {
    pub fn new(app_data_dir: impl Into<PathBuf>, enabled: bool) -> Self {
        Self {
            app_data_dir: app_data_dir.into(),
            enabled: Arc::new(AtomicBool::new(enabled)),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::SeqCst);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn app_data_dir(&self) -> &Path {
        &self.app_data_dir
    }

    /// 网络客户端注入用的端口句柄（与开关共享同一 AtomicBool）。
    pub fn solver(&self) -> Arc<dyn ChallengePageSolver> {
        Arc::new(self.clone())
    }
}

impl ChallengePageSolver for BrowserAssistControl {
    fn solve(
        &self,
        url: &str,
        wait_ms: u64,
        cancel: &SourceCancel,
    ) -> Result<ChallengePage, ChallengeSolveError> {
        if cancel.is_cancelled() {
            return Err(ChallengeSolveError::Cancelled);
        }
        if !self.enabled.load(Ordering::SeqCst) {
            return Err(ChallengeSolveError::Unsupported(
                "browser_assist_disabled".into(),
            ));
        }
        if cfg!(windows) && !webview2_runtime_available() {
            return Err(ChallengeSolveError::Unsupported(
                "webview2_runtime_missing".into(),
            ));
        }
        let binary = component_binary(&self.app_data_dir);
        let solver = SidecarBrowserSolver::new(binary);
        let request = BrowserSolveRequest {
            url: url.to_string(),
            wait_ms,
        };
        solver
            .solve(&request, cancel)
            .map_err(map_error)
            .map(|page| ChallengePage {
                final_url: page.final_url,
                body: page.body,
                cookies: page.cookies,
                user_agent: page.user_agent,
            })
    }
}

fn map_error(error: BrowserError) -> ChallengeSolveError {
    match error {
        BrowserError::Cancelled => ChallengeSolveError::Cancelled,
        BrowserError::Timeout => ChallengeSolveError::Timeout,
        BrowserError::Unsupported(reason) => ChallengeSolveError::Unsupported(reason),
        BrowserError::Failed(reason) => ChallengeSolveError::Failed(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xy-assist-control-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn disabled_or_missing_component_never_starts() {
        let dir = temp_dir("off");
        let control = BrowserAssistControl::new(&dir, false);
        let err = control
            .solve("https://example.test/", 100, &SourceCancel::new())
            .unwrap_err();
        assert!(matches!(err, ChallengeSolveError::Unsupported(_)));
        control.set_enabled(true);
        let err = control
            .solve("https://example.test/", 100, &SourceCancel::new())
            .unwrap_err();
        assert!(matches!(err, ChallengeSolveError::Unsupported(_)));
    }

    #[cfg(unix)]
    #[test]
    fn enabled_component_maps_sidecar_page() {
        let dir = temp_dir("on");
        let binary = component_binary(&dir);
        std::fs::create_dir_all(binary.parent().unwrap()).unwrap();
        std::fs::write(
            &binary,
            b"#!/bin/sh\ncat >/dev/null\nprintf '%s' '{\"final_url\":\"https://example.test/\",\"body\":\"ok\",\"cookies\":[[\"sid\",\"1\"]]}'\n",
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
        let control = BrowserAssistControl::new(&dir, true);
        let page = control
            .solve("https://example.test/", 100, &SourceCancel::new())
            .unwrap();
        assert_eq!(page.body, "ok");
        assert_eq!(page.cookies, vec![("sid".to_string(), "1".to_string())]);
    }
}
