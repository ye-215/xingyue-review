//! 根取消作用域 `AppScope`：挂平台生命周期；离线/退后台期间失败不纳入源健康度。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::{CancelListenerHandle, SourceCancel};

#[derive(Debug)]
pub struct AppScope {
    root: SourceCancel,
    offline: AtomicBool,
    background: AtomicBool,
}

impl Default for AppScope {
    fn default() -> Self {
        Self::new()
    }
}

impl AppScope {
    pub fn new() -> Self {
        Self {
            root: SourceCancel::new(),
            offline: AtomicBool::new(false),
            background: AtomicBool::new(false),
        }
    }

    pub fn root_cancel(&self) -> SourceCancel {
        self.root.clone()
    }

    pub fn cancel(&self) {
        self.root.cancel();
    }

    pub fn is_cancelled(&self) -> bool {
        self.root.is_cancelled()
    }

    pub fn set_offline(&self, offline: bool) {
        self.offline.store(offline, Ordering::SeqCst);
    }

    pub fn set_background(&self, background: bool) {
        self.background.store(background, Ordering::SeqCst);
    }

    pub fn is_offline(&self) -> bool {
        self.offline.load(Ordering::SeqCst)
    }

    pub fn is_background(&self) -> bool {
        self.background.load(Ordering::SeqCst)
    }

    /// 健康度豁免：取消、离线、退后台三类失败都不计源质量。
    pub fn health_exempt(&self) -> bool {
        self.is_cancelled() || self.is_offline() || self.is_background()
    }

    /// 把用户/请求取消与根作用域合并为本次任务子令牌：任一取消即传播。
    pub fn request_cancel(&self, request: &SourceCancel) -> SourceCancel {
        let child = self.root.child();
        let user_child = child.clone();
        request.on_cancel(Box::new(move || user_child.cancel()));
        if request.is_cancelled() {
            child.cancel();
        }
        child
    }
}

/// 为子任务派生取消令牌（继承根作用域）；供调用方构造请求作用域。
/// 兼容旧接口：返回令牌但不提供注销句柄；会话生命周期请用 `ScopedCancel`。
pub fn derive_cancel(scope: &Arc<AppScope>, user: &SourceCancel) -> SourceCancel {
    scope.request_cancel(user)
}

/// 带自动注销监听句柄的会话取消链：根作用域或用户取消任一触发即取消本会话令牌；
/// `ScopedCancel` Drop 时从根令牌/用户令牌移除监听器，避免会话替换或停止后泄漏。
pub struct ScopedCancel {
    cancel: SourceCancel,
    _guards: Vec<CancelListenerHandle>,
}

impl ScopedCancel {
    pub fn new(scope: &AppScope, user: &SourceCancel) -> Self {
        let cancel = SourceCancel::new();
        let mut guards = Vec::new();
        let from_root = cancel.clone();
        guards.push(
            scope
                .root_cancel()
                .on_cancel_handle(Box::new(move || from_root.cancel())),
        );
        let from_user = cancel.clone();
        guards.push(user.on_cancel_handle(Box::new(move || from_user.cancel())));
        Self {
            cancel,
            _guards: guards,
        }
    }

    pub fn token(&self) -> SourceCancel {
        self.cancel.clone()
    }
}
