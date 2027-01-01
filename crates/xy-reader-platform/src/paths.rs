//! 数据目录解析、平台指针与数据根目录锁（XY-PLAN-025 Phase 1 / XY-ADR-0019）。
//!
//! 优先级：正式环境变量 `XINGYUE_DATA_DIR` > 平台指针 > 默认目录；
//! 开发/测试壳环境变量（`XINGYUE_SLICE_DATA_DIR` / 既有 `XINGYUE_DESKTOP_DATA_DIR`）
//! 仅在 debug 构建生效，不参与发布构建优先级。指针损坏或目录不可用时不回退、
//! 不静默创建空库。

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const DATA_DIR_ENV: &str = "XINGYUE_DATA_DIR";
pub const DEV_DATA_DIR_ENV: &str = "XINGYUE_SLICE_DATA_DIR";
pub const LEGACY_DEV_DATA_DIR_ENV: &str = "XINGYUE_DESKTOP_DATA_DIR";
pub const POINTER_FILE_NAME: &str = "storage.json";
pub const DATA_LOCK_FILE_NAME: &str = ".xingyue.lock";
const POINTER_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataRootSource {
    Env,
    DevEnv(&'static str),
    Pointer,
    Default,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataRoot {
    path: PathBuf,
    source: DataRootSource,
    env_locked: bool,
}

impl DataRoot {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn source(&self) -> &DataRootSource {
        &self.source
    }

    /// 正式环境变量或开发壳变量锁定数据位置时，UI 不得修改数据位置。
    pub fn env_locked(&self) -> bool {
        self.env_locked
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoragePathError {
    PointerCorrupt(String),
    Unavailable(String),
    Locked(PathBuf),
    Io(String),
}

impl StoragePathError {
    pub fn user_message(&self) -> String {
        match self {
            Self::PointerCorrupt(_) => {
                "数据位置配置已损坏，请修复或删除数据位置配置文件后重试".into()
            }
            Self::Unavailable(_) => "数据目录不可用，请检查目录是否存在以及是否有读写权限".into(),
            Self::Locked(_) => "数据目录正在被另一个星阅实例使用，请关闭后重试".into(),
            Self::Io(_) => "数据目录读写失败，请检查磁盘空间或权限".into(),
        }
    }
}

impl std::fmt::Display for StoragePathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PointerCorrupt(detail) => write!(f, "数据位置配置损坏：{detail}"),
            Self::Unavailable(detail) => write!(f, "数据目录不可用：{detail}"),
            Self::Locked(path) => write!(f, "数据目录被占用：{}", path.display()),
            Self::Io(detail) => write!(f, "数据目录 I/O 失败：{detail}"),
        }
    }
}

impl std::error::Error for StoragePathError {}

#[derive(Debug, Serialize, Deserialize)]
struct DataRootPointer {
    version: u32,
    data_dir: String,
}

fn map_io(context: &str, error: io::Error) -> StoragePathError {
    StoragePathError::Unavailable(format!("{context}：{error}"))
}

fn trim_env(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

/// 平台配置目录：Windows `%APPDATA%\XingYueReader`；
/// 其他平台 `$XDG_CONFIG_HOME/xingyue-reader` 或 `$HOME/.config/xingyue-reader`。
pub fn platform_config_dir() -> Option<PathBuf> {
    if let Some(appdata) = trim_env(std::env::var("APPDATA").ok()) {
        return Some(PathBuf::from(appdata).join("XingYueReader"));
    }
    if let Some(xdg) = trim_env(std::env::var("XDG_CONFIG_HOME").ok()) {
        return Some(PathBuf::from(xdg).join("xingyue-reader"));
    }
    trim_env(std::env::var("HOME").ok())
        .map(|home| PathBuf::from(home).join(".config").join("xingyue-reader"))
}

/// 当前平台是否支持在应用内更改数据位置（仅 Windows）。
pub fn storage_location_change_supported() -> bool {
    cfg!(target_os = "windows")
}

/// 平台数据目录指针文件路径；无法确定平台配置目录时返回 `None`。
pub fn platform_pointer_path() -> Option<PathBuf> {
    platform_config_dir().map(|dir| dir.join(POINTER_FILE_NAME))
}

/// 默认数据目录（与 M5-6 后桌面壳默认位置兼容）。
pub fn default_data_dir() -> PathBuf {
    if let Some(appdata) = trim_env(std::env::var("APPDATA").ok()) {
        return PathBuf::from(appdata).join("XingYueReaderDesktop");
    }
    if let Some(xdg) = trim_env(std::env::var("XDG_DATA_HOME").ok()) {
        return PathBuf::from(xdg).join("xingyue-reader-desktop");
    }
    if let Some(home) = trim_env(std::env::var("HOME").ok()) {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("xingyue-reader-desktop");
    }
    std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent()
                .map(|parent| parent.join("xingyue-reader-desktop-data"))
        })
        .unwrap_or_else(|| PathBuf::from("xingyue-reader-desktop-data"))
}

fn ensure_data_dir(path: &Path, allow_create: bool) -> Result<(), StoragePathError> {
    if path.exists() {
        let meta = fs::metadata(path).map_err(|e| map_io("无法读取数据目录", e))?;
        if !meta.is_dir() {
            return Err(StoragePathError::Unavailable(format!(
                "路径不是目录：{}",
                path.display()
            )));
        }
        return Ok(());
    }
    if !allow_create {
        return Err(StoragePathError::Unavailable(format!(
            "数据目录不存在：{}",
            path.display()
        )));
    }
    fs::create_dir_all(path).map_err(|e| map_io("无法创建数据目录", e))
}

fn read_pointer(path: &Path) -> Result<Option<PathBuf>, StoragePathError> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|error| {
        StoragePathError::PointerCorrupt(format!("无法读取 {}：{error}", path.display()))
    })?;
    let pointer: DataRootPointer = serde_json::from_str(&raw)
        .map_err(|error| StoragePathError::PointerCorrupt(format!("JSON 无效：{error}")))?;
    if pointer.version != POINTER_VERSION {
        return Err(StoragePathError::PointerCorrupt(format!(
            "不支持的指针版本：{}",
            pointer.version
        )));
    }
    let data_dir = pointer.data_dir.trim();
    if data_dir.is_empty() {
        return Err(StoragePathError::PointerCorrupt("data_dir 不能为空".into()));
    }
    let path = PathBuf::from(data_dir);
    if !path.is_absolute() {
        return Err(StoragePathError::PointerCorrupt(
            "data_dir 必须为绝对路径".into(),
        ));
    }
    Ok(Some(path))
}

/// 供测试与未来“更改数据位置”入口使用的纯逻辑解析函数。
pub(crate) fn resolve_with(
    env: impl Fn(&str) -> Option<String>,
    allow_dev_env: bool,
    pointer_path: Option<&Path>,
    default_dir: &Path,
) -> Result<DataRoot, StoragePathError> {
    if let Some(dir) = trim_env(env(DATA_DIR_ENV)) {
        let path = PathBuf::from(dir);
        ensure_data_dir(&path, true)?;
        return Ok(DataRoot {
            path,
            source: DataRootSource::Env,
            env_locked: true,
        });
    }
    if allow_dev_env {
        for key in [DEV_DATA_DIR_ENV, LEGACY_DEV_DATA_DIR_ENV] {
            if let Some(dir) = trim_env(env(key)) {
                let path = PathBuf::from(dir);
                ensure_data_dir(&path, true)?;
                return Ok(DataRoot {
                    path,
                    source: DataRootSource::DevEnv(key),
                    env_locked: true,
                });
            }
        }
    }
    if let Some(pointer_path) = pointer_path {
        if let Some(path) = read_pointer(pointer_path)? {
            // 指针指向的用户目录必须已经存在（选择新目录时创建）；不静默创建空库。
            ensure_data_dir(&path, false)?;
            return Ok(DataRoot {
                path,
                source: DataRootSource::Pointer,
                env_locked: false,
            });
        }
    }
    ensure_data_dir(default_dir, true)?;
    Ok(DataRoot {
        path: default_dir.to_path_buf(),
        source: DataRootSource::Default,
        env_locked: false,
    })
}

/// 按正式优先级解析当前数据根目录。
pub fn resolve_data_root() -> Result<DataRoot, StoragePathError> {
    let pointer_path = platform_pointer_path();
    resolve_with(
        |key| std::env::var(key).ok(),
        cfg!(debug_assertions),
        pointer_path.as_deref(),
        &default_data_dir(),
    )
}

/// 只读解析数据根路径（供 `xy-doctor` 等只读工具使用）：不创建目录，
/// 指针目标缺失也返回路径供诊断展示，但损坏的指针仍返回错误。
pub fn resolve_data_root_read_only() -> Result<DataRoot, StoragePathError> {
    if let Some(dir) = trim_env(std::env::var(DATA_DIR_ENV).ok()) {
        return Ok(DataRoot {
            path: PathBuf::from(dir),
            source: DataRootSource::Env,
            env_locked: true,
        });
    }
    if cfg!(debug_assertions) {
        for key in [DEV_DATA_DIR_ENV, LEGACY_DEV_DATA_DIR_ENV] {
            if let Some(dir) = trim_env(std::env::var(key).ok()) {
                return Ok(DataRoot {
                    path: PathBuf::from(dir),
                    source: DataRootSource::DevEnv(key),
                    env_locked: true,
                });
            }
        }
    }
    if let Some(pointer_path) = platform_pointer_path() {
        if let Some(path) = read_pointer(&pointer_path)? {
            return Ok(DataRoot {
                path,
                source: DataRootSource::Pointer,
                env_locked: false,
            });
        }
    }
    Ok(DataRoot {
        path: default_data_dir(),
        source: DataRootSource::Default,
        env_locked: false,
    })
}

/// 将新数据位置写入平台指针（原子替换；仅保存已存在且可用的目录）。
pub fn write_data_root_pointer_to(
    pointer_path: &Path,
    data_dir: &Path,
) -> Result<(), StoragePathError> {
    if !data_dir.is_absolute() {
        return Err(StoragePathError::Unavailable(
            "数据目录必须为绝对路径".into(),
        ));
    }
    ensure_data_dir(data_dir, false)?;
    check_data_dir_available(data_dir)?;
    let parent = pointer_path
        .parent()
        .ok_or_else(|| StoragePathError::Unavailable("数据位置配置文件缺少父目录".into()))?;
    fs::create_dir_all(parent).map_err(|e| map_io("无法创建配置目录", e))?;
    let pointer = DataRootPointer {
        version: POINTER_VERSION,
        data_dir: data_dir.to_string_lossy().into_owned(),
    };
    let json = serde_json::to_string_pretty(&pointer)
        .map_err(|error| StoragePathError::Io(format!("序列化数据位置指针失败：{error}")))?;
    let tmp = pointer_path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| map_io("写入数据位置指针失败", e))?;
    if pointer_path.exists() {
        fs::remove_file(pointer_path).map_err(|e| map_io("替换数据位置指针失败", e))?;
    }
    fs::rename(&tmp, pointer_path).map_err(|e| map_io("提交数据位置指针失败", e))
}

/// 清除平台数据位置指针，恢复默认目录。
pub fn clear_data_root_pointer(pointer_path: &Path) -> Result<(), StoragePathError> {
    match fs::remove_file(pointer_path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(map_io("清除数据位置指针失败", error)),
    }
}

/// 检查目标目录当前未被其他实例锁定（用于更改数据位置前预检）。
pub fn check_data_dir_available(data_dir: &Path) -> Result<(), StoragePathError> {
    let _lock = DataDirLock::try_acquire(data_dir)?;
    Ok(())
}

/// 数据根目录 `.xingyue.lock` 操作系统文件锁；进程异常退出自动释放。
#[derive(Debug)]
pub struct DataDirLock {
    file: File,
    path: PathBuf,
}

impl DataDirLock {
    pub fn try_acquire(data_dir: &Path) -> Result<Self, StoragePathError> {
        ensure_data_dir(data_dir, false)?;
        let path = data_dir.join(DATA_LOCK_FILE_NAME);
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .map_err(|e| map_io("无法打开数据目录锁文件", e))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { file, path }),
            Err(std::fs::TryLockError::WouldBlock) => {
                Err(StoragePathError::Locked(data_dir.to_path_buf()))
            }
            Err(std::fs::TryLockError::Error(error)) => Err(map_io("获取数据目录锁失败", error)),
        }
    }

    pub fn lock_path(&self) -> &Path {
        &self.path
    }
}

impl Drop for DataDirLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

#[cfg(test)]
mod paths_tests;
