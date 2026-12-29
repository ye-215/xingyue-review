//! 进程启动准备（XY-PLAN-025 Phase 1）：全局单实例、数据根目录解析与目录锁。
//! 平台路径/锁细节仅在本组合根内引用，主入口和 UI 层不直接依赖 `xy_reader_platform`。

use std::path::PathBuf;

use xy_reader_platform::{
    acquire_single_instance, resolve_data_root, DataDirLock, DataRootSource, SingleInstance,
    SingleInstanceGuard,
};

pub(crate) struct ProcessRuntime {
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub env_locked: bool,
    pub is_default_location: bool,
    _instance_guard: SingleInstanceGuard,
    _data_lock: DataDirLock,
}

/// 准备进程运行环境；已有实例时返回 `None`（已尝试唤醒现有窗口）。
pub(crate) fn prepare_process() -> Result<Option<ProcessRuntime>, String> {
    let instance_guard = match acquire_single_instance().map_err(|error| error.to_string())? {
        SingleInstance::Acquired(guard) => guard,
        SingleInstance::AlreadyRunning => return Ok(None),
    };
    let data_root = resolve_data_root().map_err(|error| error.to_string())?;
    let env_locked = data_root.env_locked();
    let is_default_location = matches!(data_root.source(), DataRootSource::Default);
    let data_dir = data_root.path().to_path_buf();
    let cache_dir = data_dir.join("cache");
    let data_lock = DataDirLock::try_acquire(&data_dir).map_err(|error| error.to_string())?;
    Ok(Some(ProcessRuntime {
        data_dir,
        cache_dir,
        env_locked,
        is_default_location,
        _instance_guard: instance_guard,
        _data_lock: data_lock,
    }))
}
