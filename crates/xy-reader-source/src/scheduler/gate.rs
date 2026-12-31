//! 请求门与 `ScheduledFetcher`：全局/每 host 许可只包住单次 HTTP fetch，不跨 JS/子任务持有。

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use xy_reader_model::ports::{HttpFailure, HttpFetcher, JsHttpRequest, JsHttpResponse};
use xy_reader_model::SourceCancel;

use super::{RequestClass, SourceScheduler};

struct GateState {
    active: usize,
}

/// 可阻塞等待的许可门（std Condvar）：同步 JS 线程与 CPU 线程均可使用。
/// permit 只在单次 HTTP 请求期间存在，返回/取消时立即 Drop。
pub struct RequestGate {
    limit: usize,
    state: Mutex<GateState>,
    cv: Condvar,
    /// 异步管线（P6-01 方案 B）唤醒：同步 JS/词典线程仍走 `cv`，两条路径共享同一个 `active` 计数。
    notify: tokio::sync::Notify,
}

pub struct GatePermit {
    gate: Arc<RequestGate>,
}

impl RequestGate {
    pub fn new(limit: usize) -> Self {
        Self {
            limit: limit.max(1),
            state: Mutex::new(GateState { active: 0 }),
            cv: Condvar::new(),
            notify: tokio::sync::Notify::new(),
        }
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn enter(self: &Arc<Self>, cancel: Option<&SourceCancel>) -> Result<GatePermit, ()> {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(());
            }
            if g.active < self.limit {
                g.active += 1;
                return Ok(GatePermit { gate: self.clone() });
            }
            let (next, _) = self
                .cv
                .wait_timeout(g, Duration::from_millis(5))
                .unwrap_or_else(|e| e.into_inner());
            g = next;
        }
    }

    /// 异步获取同一 host/global 许可（P6-01 方案 B）：不阻塞 tokio worker；取消与容量变化由 5ms 轮询兜底。
    pub async fn enter_async(
        self: &Arc<Self>,
        cancel: Option<&SourceCancel>,
    ) -> Result<GatePermit, ()> {
        loop {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(());
            }
            {
                let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                if g.active < self.limit {
                    g.active += 1;
                    return Ok(GatePermit { gate: self.clone() });
                }
            }
            let notified = self.notify.notified();
            tokio::select! {
                _ = notified => {},
                _ = tokio::time::sleep(Duration::from_millis(5)) => {},
            }
        }
    }

    pub fn active(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).active
    }
}

impl Drop for GatePermit {
    fn drop(&mut self) {
        let mut g = self.gate.state.lock().unwrap_or_else(|e| e.into_inner());
        g.active = g.active.saturating_sub(1);
        drop(g);
        self.gate.cv.notify_one();
        // 只在 drop 时通知，避免异步等待方丢失唤醒；notify_one 会为尚未轮询的 Notified 保留一个许可。
        self.gate.notify.notify_one();
    }
}

pub struct ScheduledFetcher {
    inner: Arc<dyn HttpFetcher>,
    scheduler: Arc<SourceScheduler>,
    class: RequestClass,
}

impl ScheduledFetcher {
    pub fn new(
        inner: Arc<dyn HttpFetcher>,
        scheduler: Arc<SourceScheduler>,
        class: RequestClass,
    ) -> Self {
        Self {
            inner,
            scheduler,
            class,
        }
    }
}

impl HttpFetcher for ScheduledFetcher {
    // P6-01 方案 B：异步管线走异步许可 + 内层异步 fetch；同步 `fetch` 留给 JS `java.ajax`/词典线程。
    fn fetch_async<'a>(
        &'a self,
        request: &'a JsHttpRequest,
        cancel: &'a SourceCancel,
    ) -> xy_reader_model::ports::BoxFuture<'a, Result<JsHttpResponse, HttpFailure>> {
        Box::pin(async move {
            let host = host_of(&request.url);
            let global = self.scheduler.global_request_gate(self.class).clone();
            let _global_permit = global.enter_async(Some(cancel)).await.map_err(|_| {
                HttpFailure::new(
                    xy_reader_model::ports::HttpFailureKind::Cancelled,
                    "cancelled",
                )
            })?;
            let gate = self.scheduler.host_gate_for(self.class, &host);
            let _host_permit = gate.enter_async(Some(cancel)).await.map_err(|_| {
                HttpFailure::new(
                    xy_reader_model::ports::HttpFailureKind::Cancelled,
                    "cancelled",
                )
            })?;
            self.scheduler.note_request(&host);
            self.inner.fetch_async(request, cancel).await
        })
    }

    fn fetch(
        &self,
        request: &JsHttpRequest,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        let host = host_of(&request.url);
        let global = self.scheduler.global_request_gate(self.class).clone();
        let _global_permit = global.enter(Some(cancel)).map_err(|_| {
            HttpFailure::new(
                xy_reader_model::ports::HttpFailureKind::Cancelled,
                "cancelled",
            )
        })?;
        let gate = self.scheduler.host_gate_for(self.class, &host);
        let _host_permit = gate.enter(Some(cancel)).map_err(|_| {
            HttpFailure::new(
                xy_reader_model::ports::HttpFailureKind::Cancelled,
                "cancelled",
            )
        })?;
        self.scheduler.note_request(&host);
        self.inner.fetch(request, cancel)
    }
}

/// 轻量 host 提取：scheme://authority/...；解析失败用原始串（仍能限流）。
pub fn host_of(url: &str) -> String {
    let trimmed = url.trim();
    let rest = trimmed
        .split_once("://")
        .map(|(_, tail)| tail)
        .unwrap_or(trimmed);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = authority.rsplit('@').next().unwrap_or(authority);
    host.to_ascii_lowercase()
}
