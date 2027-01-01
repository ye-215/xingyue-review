//! 壳层日志装配：业务只经本模块写有界日志线程，不直接依赖平台实现。

pub(crate) fn install(log_dir: std::path::PathBuf) {
    let _ = xy_reader_platform::logging::install_global(
        xy_reader_platform::logging::LogLevel::Info,
        log_dir.join("logs").join("xingyue.log"),
    );
}

pub(crate) fn warn(message: impl Into<String>) {
    xy_reader_platform::logging::warn("reader-desktop", message.into());
}

pub(crate) fn info(message: impl Into<String>) {
    xy_reader_platform::logging::log(
        xy_reader_platform::logging::LogLevel::Info,
        "reader-desktop",
        message.into(),
    );
}

/// 自测/退出前等待日志线程把检查点写盘；超时返回 false（不阻塞超过 1 秒）。
pub(crate) fn flush() -> bool {
    xy_reader_platform::logging::flush_global(std::time::Duration::from_secs(1))
}
