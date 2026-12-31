//! 浏览器验证组件的运行时开关与网络挑战端口适配（XY-PLAN-023 Wave 5D）。
//! 默认关闭；仅当开关开启、组件已安装且运行时可用时，每次挑战临时启动 sidecar。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use xy_reader_model::ports::{
    ChallengePage, ChallengePageSolver, ChallengeSolveError, WebPageError, WebPageFetcher,
    WebPageRequest, WebPageResponse,
};
use xy_reader_model::SourceCancel;

use super::assist::{component_binary, webview2_runtime_available, SidecarBrowserSolver};
use super::web_page::SidecarPageExecutor;
use super::{BrowserError, BrowserSolveRequest, BrowserSolver};

/// 共享控制句柄：桌面壳在开关/安装/卸载时更新；网络层只读取，不启动任何驻留进程。
/// sidecar 并发上限：桌面 2 / 低配 1（`XY-ARCH-011 §3`），超限排队并响应取消。
pub const SIDECAR_CONCURRENCY_DESKTOP: usize = 2;
pub const SIDECAR_CONCURRENCY_LOW_MEMORY: usize = 1;

struct AssistGate {
    active: Mutex<usize>,
    ready: Condvar,
}

struct AssistState {
    enabled: AtomicBool,
    limit: usize,
    gate: AssistGate,
}

#[derive(Clone)]
pub struct BrowserAssistControl {
    app_data_dir: PathBuf,
    state: Arc<AssistState>,
}

struct AssistPermit {
    state: Arc<AssistState>,
}

impl Drop for AssistPermit {
    fn drop(&mut self) {
        if let Ok(mut active) = self.state.gate.active.lock() {
            *active = active.saturating_sub(1);
        }
        self.state.gate.ready.notify_one();
    }
}

impl BrowserAssistControl {
    pub fn new(app_data_dir: impl Into<PathBuf>, enabled: bool) -> Self {
        Self::new_with_limit(app_data_dir, enabled, SIDECAR_CONCURRENCY_DESKTOP)
    }

    pub fn new_with_limit(app_data_dir: impl Into<PathBuf>, enabled: bool, limit: usize) -> Self {
        Self {
            app_data_dir: app_data_dir.into(),
            state: Arc::new(AssistState {
                enabled: AtomicBool::new(enabled),
                limit: limit.max(1),
                gate: AssistGate {
                    active: Mutex::new(0),
                    ready: Condvar::new(),
                },
            }),
        }
    }

    pub fn concurrency_limit(&self) -> usize {
        self.state.limit
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.state.enabled.store(enabled, Ordering::SeqCst);
    }

    pub fn is_enabled(&self) -> bool {
        self.state.enabled.load(Ordering::SeqCst)
    }

    fn try_acquire(&self) -> Option<AssistPermit> {
        let mut active = self.state.gate.active.lock().ok()?;
        if *active >= self.state.limit {
            return None;
        }
        *active += 1;
        Some(AssistPermit {
            state: self.state.clone(),
        })
    }

    fn acquire_cancellable(
        &self,
        cancel: &SourceCancel,
    ) -> Result<AssistPermit, ChallengeSolveError> {
        loop {
            if cancel.is_cancelled() {
                return Err(ChallengeSolveError::Cancelled);
            }
            if let Some(permit) = self.try_acquire() {
                return Ok(permit);
            }
            let active = self
                .state
                .gate
                .active
                .lock()
                .map_err(|_| ChallengeSolveError::Failed("sidecar_gate".into()))?;
            let _ = self
                .state
                .gate
                .ready
                .wait_timeout(active, Duration::from_millis(25));
        }
    }

    pub fn app_data_dir(&self) -> &Path {
        &self.app_data_dir
    }

    /// 网络客户端注入用的端口句柄（与开关共享同一 AtomicBool）。
    pub fn solver(&self) -> Arc<dyn ChallengePageSolver> {
        Arc::new(self.clone())
    }

    /// 源引擎/JS 宿主注入用的页面执行端口句柄（与 challenge 端口分离，共享开关/并发门禁）。
    pub fn page_fetcher(&self) -> Arc<dyn WebPageFetcher> {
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
        if !self.state.enabled.load(Ordering::SeqCst) {
            return Err(ChallengeSolveError::Unsupported(
                "browser_assist_disabled".into(),
            ));
        }
        if cfg!(windows) && !webview2_runtime_available() {
            return Err(ChallengeSolveError::Unsupported(
                "webview2_runtime_missing".into(),
            ));
        }
        let _permit = self.acquire_cancellable(cancel)?;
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

impl WebPageFetcher for BrowserAssistControl {
    fn fetch_page(
        &self,
        request: &WebPageRequest,
        cancel: &SourceCancel,
    ) -> Result<WebPageResponse, WebPageError> {
        if cancel.is_cancelled() {
            return Err(WebPageError::Cancelled);
        }
        if !cfg!(windows) {
            return Err(WebPageError::Unsupported(
                "webview2_requires_windows".into(),
            ));
        }
        if !self.state.enabled.load(Ordering::SeqCst) {
            return Err(WebPageError::Unsupported("browser_assist_disabled".into()));
        }
        if !webview2_runtime_available() {
            return Err(WebPageError::Unavailable("webview2_runtime_missing".into()));
        }
        let _permit = self
            .acquire_cancellable(cancel)
            .map_err(|error| match error {
                ChallengeSolveError::Cancelled => WebPageError::Cancelled,
                ChallengeSolveError::Timeout => WebPageError::Timeout,
                ChallengeSolveError::Unsupported(reason) => WebPageError::Unsupported(reason),
                ChallengeSolveError::Failed(reason) => WebPageError::Failed(reason),
            })?;
        let binary = component_binary(&self.app_data_dir);
        SidecarPageExecutor::new(binary).execute(request, cancel)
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

    #[test]
    fn sidecar_gate_limits_desktop_2_and_low_memory_1() {
        let dir = temp_dir("gate");
        let control = BrowserAssistControl::new(&dir, true);
        assert_eq!(control.concurrency_limit(), SIDECAR_CONCURRENCY_DESKTOP);
        let first = control.try_acquire().expect("slot 1");
        let second = control.try_acquire().expect("slot 2");
        assert!(control.try_acquire().is_none());
        drop(second);
        drop(first);
        let low = BrowserAssistControl::new_with_limit(&dir, true, SIDECAR_CONCURRENCY_LOW_MEMORY);
        let only = low.try_acquire().expect("slot 1");
        assert!(low.try_acquire().is_none());
        drop(only);
        let cancel = SourceCancel::new();
        cancel.cancel();
        assert!(matches!(
            low.acquire_cancellable(&cancel),
            Err(ChallengeSolveError::Cancelled)
        ));
    }
}
