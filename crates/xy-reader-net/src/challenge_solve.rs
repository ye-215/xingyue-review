//! Wave 5D 挑战求解适配：在阻塞线程池调用注入的可选浏览器求解器；
//! 成功则合并返回 Cookie，由 `NetClient` 重放一次原请求。

use std::sync::Arc;

use xy_reader_model::ports::{
    ChallengePage, ChallengePageSolver, ChallengeSolveError, CookieStore,
};
use xy_reader_model::SourceCancel;

use crate::cookies::MemoryCookieStore;
use crate::error::NetError;

/// 浏览器验证求解等待上限（毫秒）。
const BROWSER_SOLVE_WAIT_MS: u64 = 30_000;

/// 返回 `Some(page)` 表示可重放一次；`None` 表示求解器不可用/失败，保留原挑战错误。
pub(crate) async fn solve(
    solver: Arc<dyn ChallengePageSolver>,
    url: String,
    cancel: &SourceCancel,
) -> Result<Option<ChallengePage>, NetError> {
    let cancel_for_solver = cancel.clone();
    let joined = tokio::task::spawn_blocking(move || {
        solver.solve(&url, BROWSER_SOLVE_WAIT_MS, &cancel_for_solver)
    })
    .await;
    match joined {
        Ok(Ok(page)) => Ok(Some(page)),
        Ok(Err(ChallengeSolveError::Cancelled)) => {
            Err(NetError::cancelled("browser assist cancelled"))
        }
        Ok(Err(ChallengeSolveError::Timeout)) => {
            Err(NetError::timeout("browser assist challenge solve timeout"))
        }
        Ok(Err(ChallengeSolveError::Unsupported(_)))
        | Ok(Err(ChallengeSolveError::Failed(_)))
        | Err(_) => Ok(None),
    }
}

/// 求解并合并 Cookie；返回浏览器实际 User-Agent（非空表示调用方应重放一次原请求）。
pub(crate) async fn solve_and_merge(
    solver: Arc<dyn ChallengePageSolver>,
    url: &str,
    store: &MemoryCookieStore,
    cancel: &SourceCancel,
) -> Result<Option<String>, NetError> {
    match solve(solver, url.to_string(), cancel).await? {
        Some(page) => {
            merge_cookies(store, url, &page);
            Ok(Some(page.user_agent))
        }
        None => Ok(None),
    }
}

/// 将求解结果 Cookie 以单个 Set-Cookie 形式写入内存 CookieJar；非法字段直接忽略。
fn merge_cookies(store: &MemoryCookieStore, request_url: &str, page: &ChallengePage) {
    let base = if page.final_url.starts_with("http://") || page.final_url.starts_with("https://") {
        page.final_url.as_str()
    } else {
        request_url
    };
    for (name, value) in &page.cookies {
        if name.is_empty()
            || name.contains(['\r', '\n', ';', '='])
            || value.contains(['\r', '\n', ';'])
        {
            continue;
        }
        store.set_cookie(base, &format!("{name}={value}; Path=/"));
    }
}
