//! 挑战浏览器求解端口（XY-PLAN-023 Wave 5D）：网络层不依赖平台/WebView；
//! 仅当平台启用可选浏览器验证组件后才注入实现，并在挑战时用返回 Cookie 重放一次。

use crate::search::SourceCancel;

/// 求解器返回的最终页面与 Cookie（Cookie 只在内存中使用，不落盘、不进日志）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChallengePage {
    pub final_url: String,
    pub body: String,
    pub cookies: Vec<(String, String)>,
    /// 求解浏览器实际使用的 User-Agent；重放挑战与同域后续请求需保持一致。
    pub user_agent: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChallengeSolveError {
    Unsupported(String),
    Cancelled,
    Timeout,
    Failed(String),
}

/// 同步求解端口；网络层在阻塞线程池中调用，单个请求最多调用一次并只重放一次。
pub trait ChallengePageSolver: Send + Sync {
    fn solve(
        &self,
        url: &str,
        wait_ms: u64,
        cancel: &SourceCancel,
    ) -> Result<ChallengePage, ChallengeSolveError>;
}
