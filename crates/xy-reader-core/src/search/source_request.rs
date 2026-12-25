use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// 跨线程取消句柄：克隆共享同一标记；`cancel()` 会同步通知所有通过 `on_cancel` 注册的回调。
///
/// Core 不依赖旧 `xy_domain::CancelToken`；适配层可注册回调把取消同步到旧令牌，无需轮询线程。
#[derive(Clone)]
pub struct SourceCancel {
    inner: Arc<CancelInner>,
}

#[derive(Default)]
struct CancelInner {
    cancelled: AtomicBool,
    listeners: Mutex<Vec<Box<dyn Fn() + Send + Sync>>>,
}

impl Default for SourceCancel {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for SourceCancel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SourceCancel")
            .field("cancelled", &self.is_cancelled())
            .finish()
    }
}

impl SourceCancel {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(CancelInner::default()),
        }
    }

    /// 触发取消；重复调用无副作用。回调只触发一次。
    pub fn cancel(&self) {
        if self.inner.cancelled.swap(true, Ordering::SeqCst) {
            return;
        }
        let listeners = {
            let mut guard = self
                .inner
                .listeners
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            std::mem::take(&mut *guard)
        };
        for listener in listeners {
            listener();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.inner.cancelled.load(Ordering::SeqCst)
    }

    /// 注册取消回调：若已取消则立即调用一次；否则在下次 `cancel()` 时调用。
    pub fn on_cancel(&self, listener: Box<dyn Fn() + Send + Sync>) {
        if self.is_cancelled() {
            listener();
            return;
        }
        let mut guard = self
            .inner
            .listeners
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if self.is_cancelled() {
            drop(guard);
            listener();
            return;
        }
        guard.push(listener);
    }

    /// 子句柄：父取消会传播到子；子取消不影响父。
    pub fn child(&self) -> Self {
        let child = Self::new();
        let child_for_parent = child.clone();
        self.on_cancel(Box::new(move || child_for_parent.cancel()));
        child
    }
}

/// 发现/正文请求的取消与超时上下文。
///
/// `timeout_ms == 0` 表示使用适配器默认预算（旧引擎按 30_000ms）。
#[derive(Debug, Clone)]
pub struct SourceRequestContext {
    pub cancel: SourceCancel,
    pub timeout_ms: u64,
}

impl Default for SourceRequestContext {
    fn default() -> Self {
        Self {
            cancel: SourceCancel::new(),
            timeout_ms: 0,
        }
    }
}

impl SourceRequestContext {
    pub fn new(timeout_ms: u64) -> Self {
        Self {
            cancel: SourceCancel::new(),
            timeout_ms,
        }
    }

    pub fn with_cancel(cancel: SourceCancel, timeout_ms: u64) -> Self {
        Self { cancel, timeout_ms }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn parent_cancel_propagates_to_child_and_listener_fires_once() {
        let parent = SourceCancel::new();
        let child = parent.child();
        let fired = Arc::new(AtomicUsize::new(0));
        let counter = fired.clone();
        child.on_cancel(Box::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }));
        parent.cancel();
        parent.cancel();
        assert!(parent.is_cancelled());
        assert!(child.is_cancelled());
        assert_eq!(fired.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn child_cancel_does_not_cancel_parent_and_late_listener_fires_immediately() {
        let parent = SourceCancel::new();
        let child = parent.child();
        child.cancel();
        assert!(child.is_cancelled());
        assert!(!parent.is_cancelled());

        let fired = Arc::new(AtomicUsize::new(0));
        let counter = fired.clone();
        child.on_cancel(Box::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }));
        assert_eq!(fired.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn default_context_uses_adapter_default_timeout() {
        let ctx = SourceRequestContext::default();
        assert_eq!(ctx.timeout_ms, 0);
        assert!(!ctx.cancel.is_cancelled());
    }
}
