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
