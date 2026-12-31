use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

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
    next_id: AtomicU64,
    listeners: Mutex<Vec<ListenerEntry>>,
}

struct ListenerEntry {
    id: u64,
    listener: Box<dyn Fn() + Send + Sync>,
}

/// 可注销的取消监听句柄：Drop 时从令牌移除对应监听器，避免会话替换/停止后长期挂在根作用域。
pub struct CancelListenerHandle {
    inner: Weak<CancelInner>,
    id: u64,
}

impl std::fmt::Debug for CancelListenerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancelListenerHandle")
            .field("id", &self.id)
            .field("active", &self.inner.strong_count())
            .finish()
    }
}

impl Drop for CancelListenerHandle {
    fn drop(&mut self) {
        if self.id == 0 {
            return;
        }
        if let Some(inner) = self.inner.upgrade() {
            let mut guard = inner
                .listeners
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.retain(|entry| entry.id != self.id);
        }
    }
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
        for entry in listeners {
            (entry.listener)();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.inner.cancelled.load(Ordering::SeqCst)
    }

    /// 注册取消回调：若已取消则立即调用一次；否则在下次 `cancel()` 时调用。
    /// 兼容旧接口：监听器随令牌一直存活；需要会话级注销请使用 `on_cancel_handle`。
    pub fn on_cancel(&self, listener: Box<dyn Fn() + Send + Sync>) {
        if let Some(handle) = self.register(listener) {
            // 兼容接口无句柄可返回：监听器随令牌存活到 cancel()/令牌 Drop。
            std::mem::forget(handle);
        }
    }

    /// 注册可注销监听器：返回句柄 Drop 时移除；若已取消则立即调用并返回空句柄。
    pub fn on_cancel_handle(&self, listener: Box<dyn Fn() + Send + Sync>) -> CancelListenerHandle {
        match self.register(listener) {
            Some(handle) => handle,
            None => CancelListenerHandle {
                inner: Weak::new(),
                id: 0,
            },
        }
    }

    fn register(&self, listener: Box<dyn Fn() + Send + Sync>) -> Option<CancelListenerHandle> {
        if self.is_cancelled() {
            listener();
            return None;
        }
        let id = self.inner.next_id.fetch_add(1, Ordering::SeqCst).max(1);
        let mut guard = self
            .inner
            .listeners
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if self.is_cancelled() {
            drop(guard);
            listener();
            return None;
        }
        guard.push(ListenerEntry { id, listener });
        Some(CancelListenerHandle {
            inner: Arc::downgrade(&self.inner),
            id,
        })
    }

    /// 子句柄：父取消会传播到子；子取消不影响父。
    /// 兼容旧接口：父令牌会保留一个转发监听器；会话生命周期请用 `child_handle` 在结束时注销。
    pub fn child(&self) -> Self {
        let child = Self::new();
        let child_for_parent = child.clone();
        self.on_cancel(Box::new(move || child_for_parent.cancel()));
        child
    }

    /// 带注销句柄的子令牌：父取消传播到子；Drop 返回句柄即可从父令牌移除转发监听器。
    pub fn child_handle(&self) -> (Self, CancelListenerHandle) {
        let child = Self::new();
        let child_for_parent = child.clone();
        let handle = self.on_cancel_handle(Box::new(move || child_for_parent.cancel()));
        (child, handle)
    }
}

/// 发现/正文请求的取消与超时上下文。
///
/// `timeout_ms == 0` 表示使用适配器默认预算（旧引擎按 30_000ms）。
#[derive(Debug, Clone)]
pub struct SourceRequestContext {
    pub cancel: SourceCancel,
    pub timeout_ms: u64,
    /// 手动暂停信号（P6-03 §4）：触发后停止派发新源、在途收尾进入 Paused；与 `cancel`（终态）分离。
    pub pause: Option<SourceCancel>,
}

impl Default for SourceRequestContext {
    fn default() -> Self {
        Self {
            cancel: SourceCancel::new(),
            timeout_ms: 0,
            pause: None,
        }
    }
}

impl SourceRequestContext {
    pub fn new(timeout_ms: u64) -> Self {
        Self {
            cancel: SourceCancel::new(),
            timeout_ms,
            pause: None,
        }
    }

    pub fn with_cancel(cancel: SourceCancel, timeout_ms: u64) -> Self {
        Self {
            cancel,
            timeout_ms,
            pause: None,
        }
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
    fn listener_handle_unregisters_before_cancel_and_stays_safe_after_cancel() {
        let parent = SourceCancel::new();
        let fired = Arc::new(AtomicUsize::new(0));
        let counter = fired.clone();
        let handle = parent.on_cancel_handle(Box::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }));
        drop(handle);
        parent.cancel();
        assert_eq!(fired.load(Ordering::SeqCst), 0);

        let late_fired = Arc::new(AtomicUsize::new(0));
        let late_counter = late_fired.clone();
        let late = parent.on_cancel_handle(Box::new(move || {
            late_counter.fetch_add(1, Ordering::SeqCst);
        }));
        assert_eq!(late_fired.load(Ordering::SeqCst), 1);
        drop(late);
    }

    #[test]
    fn child_handle_removes_parent_forwarding_listener() {
        let parent = SourceCancel::new();
        let (child, guard) = parent.child_handle();
        drop(guard);
        parent.cancel();
        assert!(!child.is_cancelled());
    }

    #[test]
    fn default_context_uses_adapter_default_timeout() {
        let ctx = SourceRequestContext::default();
        assert_eq!(ctx.timeout_ms, 0);
        assert!(!ctx.cancel.is_cancelled());
    }
}
