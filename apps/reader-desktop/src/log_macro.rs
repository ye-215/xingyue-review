//! 壳层日志入口：业务/UI 线程只做非阻塞入队，不直接引用平台细节（满足 ui_gate 分层）。

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        crate::composition::logging::warn(format!($($arg)*))
    };
}

#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        crate::composition::logging::info(format!($($arg)*))
    };
}
