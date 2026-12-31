//! 浏览器能力接口与降级占位（XY-PLAN-014 M5-3）。
//!
//! 提供 UI/平台无关接口；默认 `UnsupportedBrowserSolver` 返回结构化 `Unsupported`，调用方不得据此伪造页面结果。
//! Wave 5D 起 `assist`/`assist_control` 支持用户安装的可选 sidecar 组件（默认关闭、用时临时启动、用完退出）。

pub mod assist;
pub mod assist_control;
pub mod web_page;

use std::fmt;
use std::sync::Arc;

use xy_reader_model::SourceCancel;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSolveRequest {
    pub url: String,
    pub wait_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSolveResponse {
    pub final_url: String,
    pub body: String,
    pub cookies: Vec<(String, String)>,
    pub user_agent: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserError {
    Unsupported(String),
    Cancelled,
    Timeout,
    Failed(String),
}

impl fmt::Display for BrowserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(reason) => write!(f, "browser unsupported: {reason}"),
            Self::Cancelled => f.write_str("browser solve cancelled"),
            Self::Timeout => f.write_str("browser solve timeout"),
            Self::Failed(reason) => write!(f, "browser solve failed: {reason}"),
        }
    }
}

impl std::error::Error for BrowserError {}

pub trait BrowserSolver: Send + Sync {
    fn solve(
        &self,
        request: &BrowserSolveRequest,
        cancel: &SourceCancel,
    ) -> Result<BrowserSolveResponse, BrowserError>;
}

/// 降级占位：显式拒绝，不联网、不启动 WebView、不返回伪造内容。
#[derive(Debug, Default)]
pub struct UnsupportedBrowserSolver;

impl BrowserSolver for UnsupportedBrowserSolver {
    fn solve(
        &self,
        _request: &BrowserSolveRequest,
        cancel: &SourceCancel,
    ) -> Result<BrowserSolveResponse, BrowserError> {
        if cancel.is_cancelled() {
            return Err(BrowserError::Cancelled);
        }
        Err(BrowserError::Unsupported(
            "browser_automation_unavailable: L2 浏览器求解不在 1.0 范围".to_string(),
        ))
    }
}

pub fn degraded_browser_solver() -> Arc<dyn BrowserSolver> {
    Arc::new(UnsupportedBrowserSolver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_rejects_without_webview() {
        let solver = degraded_browser_solver();
        let request = BrowserSolveRequest {
            url: "https://example.test".into(),
            wait_ms: 0,
        };
        let error = solver.solve(&request, &SourceCancel::new()).unwrap_err();
        assert!(matches!(error, BrowserError::Unsupported(_)));
    }

    #[test]
    fn placeholder_honours_cancellation() {
        let solver = UnsupportedBrowserSolver;
        let cancel = SourceCancel::new();
        cancel.cancel();
        let request = BrowserSolveRequest {
            url: "https://example.test".into(),
            wait_ms: 0,
        };
        assert_eq!(
            solver.solve(&request, &cancel).unwrap_err(),
            BrowserError::Cancelled
        );
    }
}
