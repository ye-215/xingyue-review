//! WebView 页面执行端口（XY-ADR-0021 / XY-PLAN-033 Part B）：
//! 与挑战 clearance 端口分离；源引擎/JS 宿主只通过本端口调用页面执行，不依赖平台/WebView。

use crate::search::SourceCancel;

/// 页面执行请求：`url` 与 `html` 至少一个非空；`script` 为空表示不执行页面脚本。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WebPageRequest {
    pub url: String,
    pub html: String,
    pub wait_ms: u64,
    pub script: String,
}

/// 页面执行结果：`body` 为渲染后 HTML（按上限截断）；`script_result` 为脚本字符串结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebPageResponse {
    pub final_url: String,
    pub body: String,
    pub script_result: Option<String>,
    pub cookies: Vec<(String, String)>,
    pub user_agent: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebPageError {
    /// 平台不支持（非 Windows / 组件未开启）。
    Unsupported(String),
    /// 组件不可用（未安装 / 缺少 WebView2 Runtime / 启动失败）。
    Unavailable(String),
    Cancelled,
    Timeout,
    TooLarge,
    Protocol(String),
    Failed(String),
}

/// 同步页面执行端口：调用方在阻塞任务或 JS worker 内调用，并用 `SourceCancel` 取消。
pub trait WebPageFetcher: Send + Sync {
    fn fetch_page(
        &self,
        request: &WebPageRequest,
        cancel: &SourceCancel,
    ) -> Result<WebPageResponse, WebPageError>;
}
