//! 缓存后台执行策略（XY-PLAN-025 Phase 3 / XY-ARCH-009）。
//!
//! Windows 使用进程内工作池；Android 自动预取仅前台活跃，手动批量使用前台服务+持续通知，
//! 通知权限被拒时降级为仅前台（不引入 WorkManager 常驻）。实际 Android 服务 UI 仍归 `XY-PLAN-010`。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundPlatform {
    Windows,
    Android,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationPermission {
    Granted,
    Denied,
    NotRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheExecutionRoute {
    /// 进程内工作池（Windows / 桌面）；退出停止未完成任务但保留已缓存正文。
    InProcessWorkerPool,
    /// Android 前台服务 + 持续通知。
    ForegroundServiceWithNotification,
    /// 仅应用前台活跃时执行（自动预取，或通知权限被拒后的手动降级）。
    ForegroundOnly,
}

pub fn resolve_auto_cache_route(platform: BackgroundPlatform) -> CacheExecutionRoute {
    match platform {
        BackgroundPlatform::Windows | BackgroundPlatform::Other => {
            CacheExecutionRoute::InProcessWorkerPool
        }
        // Android 自动预取仅前台阅读活跃时执行，不启动常驻服务。
        BackgroundPlatform::Android => CacheExecutionRoute::ForegroundOnly,
    }
}

pub fn resolve_manual_cache_route(
    platform: BackgroundPlatform,
    notification: NotificationPermission,
) -> CacheExecutionRoute {
    match platform {
        BackgroundPlatform::Windows | BackgroundPlatform::Other => {
            CacheExecutionRoute::InProcessWorkerPool
        }
        BackgroundPlatform::Android => match notification {
            NotificationPermission::Granted => {
                CacheExecutionRoute::ForegroundServiceWithNotification
            }
            NotificationPermission::Denied | NotificationPermission::NotRequired => {
                CacheExecutionRoute::ForegroundOnly
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_uses_in_process_worker_pool() {
        assert_eq!(
            resolve_auto_cache_route(BackgroundPlatform::Windows),
            CacheExecutionRoute::InProcessWorkerPool
        );
        assert_eq!(
            resolve_manual_cache_route(
                BackgroundPlatform::Windows,
                NotificationPermission::NotRequired
            ),
            CacheExecutionRoute::InProcessWorkerPool
        );
    }

    #[test]
    fn android_auto_is_foreground_only_and_manual_degrades_without_notification() {
        assert_eq!(
            resolve_auto_cache_route(BackgroundPlatform::Android),
            CacheExecutionRoute::ForegroundOnly
        );
        assert_eq!(
            resolve_manual_cache_route(
                BackgroundPlatform::Android,
                NotificationPermission::Granted
            ),
            CacheExecutionRoute::ForegroundServiceWithNotification
        );
        assert_eq!(
            resolve_manual_cache_route(BackgroundPlatform::Android, NotificationPermission::Denied),
            CacheExecutionRoute::ForegroundOnly
        );
    }
}
