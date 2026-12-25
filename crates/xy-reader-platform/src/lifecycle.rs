//! 应用生命周期：驱动模型层 `AppScope` 的前后台、离线与退出取消状态。
//!
//! Android 退后台/销毁、Windows 关窗等平台事件由壳层调用本类型；取消令牌由
//! `AppScope` 派发到源引擎/JS/网络/存储任务。`Stopped` 为终态，不可重新启动。

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use xy_reader_model::AppScope;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecyclePhase {
    Running,
    Background,
    Stopped,
}

impl LifecyclePhase {
    fn code(self) -> u8 {
        match self {
            Self::Running => 0,
            Self::Background => 1,
            Self::Stopped => 2,
        }
    }

    fn from_code(code: u8) -> Self {
        match code {
            0 => Self::Running,
            1 => Self::Background,
            _ => Self::Stopped,
        }
    }
}

pub struct Lifecycle {
    scope: Arc<AppScope>,
    phase: AtomicU8,
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self::new()
    }
}

impl Lifecycle {
    /// 新建运行中的应用生命周期，并创建根 `AppScope`。
    pub fn new() -> Self {
        Self {
            scope: Arc::new(AppScope::new()),
            phase: AtomicU8::new(LifecyclePhase::Running.code()),
        }
    }

    /// 共享根取消作用域：注入源引擎/JS/网络/存储任务。
    pub fn scope(&self) -> Arc<AppScope> {
        self.scope.clone()
    }

    pub fn phase(&self) -> LifecyclePhase {
        LifecyclePhase::from_code(self.phase.load(Ordering::SeqCst))
    }

    /// 是否可接收新任务：仅前台运行且根作用域未取消。
    pub fn can_accept_work(&self) -> bool {
        self.phase() == LifecyclePhase::Running && !self.scope.is_cancelled()
    }

    /// 前台启动/恢复；进入 `Stopped` 后返回 `false`（生命周期不可复活）。
    pub fn start(&self) -> bool {
        self.enter_foreground()
    }

    /// 进入后台：保留在途任务，但新任务不再接收，退后台失败不计源健康度。
    pub fn enter_background(&self) -> bool {
        if self.phase() == LifecyclePhase::Stopped {
            return false;
        }
        self.phase
            .store(LifecyclePhase::Background.code(), Ordering::SeqCst);
        self.scope.set_background(true);
        true
    }

    /// 回到前台；若已 `Stopped` 返回 `false`。
    pub fn enter_foreground(&self) -> bool {
        if self.phase() == LifecyclePhase::Stopped {
            return false;
        }
        self.phase
            .store(LifecyclePhase::Running.code(), Ordering::SeqCst);
        self.scope.set_background(false);
        true
    }

    /// 离线状态由网络监听/平台适配更新；离线失败同样豁免源健康度。
    pub fn set_offline(&self, offline: bool) {
        self.scope.set_offline(offline);
    }

    /// 停止/销毁：取消根作用域并进入终态；重复调用返回 `false`。
    pub fn shutdown(&self) -> bool {
        // 先确认当前不是终态：CAS 必须带真实旧值，否则已 Stopped 时 compare_exchange(Stopped, Stopped)
        // 会成功，导致重复 shutdown 误返回 true（测试已覆盖幂等性）。
        loop {
            let current = self.phase.load(Ordering::SeqCst);
            if current == LifecyclePhase::Stopped.code() {
                return false;
            }
            if self
                .phase
                .compare_exchange(
                    current,
                    LifecyclePhase::Stopped.code(),
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                )
                .is_ok()
            {
                break;
            }
        }
        self.scope.set_background(false);
        self.scope.cancel();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foreground_background_shutdown_drive_scope() {
        let lifecycle = Lifecycle::new();
        assert_eq!(lifecycle.phase(), LifecyclePhase::Running);
        assert!(lifecycle.can_accept_work());

        assert!(lifecycle.enter_background());
        assert_eq!(lifecycle.phase(), LifecyclePhase::Background);
        assert!(lifecycle.scope().is_background());
        assert!(lifecycle.scope().health_exempt());
        assert!(!lifecycle.can_accept_work());

        assert!(lifecycle.enter_foreground());
        assert_eq!(lifecycle.phase(), LifecyclePhase::Running);
        assert!(!lifecycle.scope().is_background());
        assert!(lifecycle.can_accept_work());

        lifecycle.set_offline(true);
        assert!(lifecycle.scope().is_offline());
        assert!(lifecycle.scope().health_exempt());
        lifecycle.set_offline(false);

        assert!(lifecycle.shutdown());
        assert_eq!(lifecycle.phase(), LifecyclePhase::Stopped);
        assert!(lifecycle.scope().is_cancelled());
        assert!(!lifecycle.can_accept_work());
        assert!(!lifecycle.shutdown());
        assert!(!lifecycle.start());
        assert!(!lifecycle.enter_background());
    }

    #[test]
    fn scope_token_is_cancelled_on_shutdown() {
        let lifecycle = Lifecycle::new();
        let child = lifecycle.scope().root_cancel().child();
        assert!(!child.is_cancelled());
        lifecycle.shutdown();
        assert!(child.is_cancelled());
    }
}
