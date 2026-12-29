//! 全局单实例（XY-PLAN-025 Phase 1 / XY-ARCH-009）：
//! 平台配置目录 `instance.lock` 操作系统文件锁；第二次启动唤醒已有窗口后退出。

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use crate::paths::{platform_config_dir, StoragePathError};

const INSTANCE_LOCK_FILE: &str = "instance.lock";

/// 单实例获取结果。`Acquired` 持有锁直到进程退出；`AlreadyRunning` 表示已通知/发现已有实例。
pub enum SingleInstance {
    Acquired(SingleInstanceGuard),
    AlreadyRunning,
}

#[derive(Debug)]
pub struct SingleInstanceGuard {
    file: Option<File>,
    path: Option<PathBuf>,
}

impl SingleInstanceGuard {
    /// 在指定锁文件上尝试获取单实例锁（供测试与内部使用）。
    pub fn try_acquire_at(path: &Path) -> Result<SingleInstance, StoragePathError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                StoragePathError::Unavailable(format!("无法创建单实例配置目录：{error}"))
            })?;
        }
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(path)
            .map_err(|error| {
                StoragePathError::Unavailable(format!("无法打开单实例锁文件：{error}"))
            })?;
        match file.try_lock() {
            Ok(()) => Ok(SingleInstance::Acquired(SingleInstanceGuard {
                file: Some(file),
                path: Some(path.to_path_buf()),
            })),
            Err(std::fs::TryLockError::WouldBlock) => {
                focus_existing_window();
                Ok(SingleInstance::AlreadyRunning)
            }
            Err(std::fs::TryLockError::Error(error))
                if error.kind() == io::ErrorKind::WouldBlock =>
            {
                focus_existing_window();
                Ok(SingleInstance::AlreadyRunning)
            }
            Err(std::fs::TryLockError::Error(error)) => Err(StoragePathError::Unavailable(
                format!("获取单实例锁失败：{error}"),
            )),
        }
    }

    pub fn lock_path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if let Some(file) = &self.file {
            let _ = file.unlock();
        }
    }
}

/// 获取全局单实例；无法确定配置目录时仍允许启动（由数据根目录锁兜底）。
pub fn acquire_single_instance() -> Result<SingleInstance, StoragePathError> {
    match platform_config_dir() {
        Some(config_dir) => {
            SingleInstanceGuard::try_acquire_at(&config_dir.join(INSTANCE_LOCK_FILE))
        }
        None => Ok(SingleInstance::Acquired(SingleInstanceGuard {
            file: None,
            path: None,
        })),
    }
}

#[cfg(windows)]
fn focus_existing_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    let title: Vec<u16> = "星阅\0".encode_utf16().collect();
    // 第二次启动时窗口可能仍在创建中，短暂重试。
    for _ in 0..20 {
        let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        if !hwnd.is_null() {
            unsafe {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[cfg(not(windows))]
fn focus_existing_window() {}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn second_acquire_reports_already_running_and_drop_releases() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("instance.lock");
        let first = SingleInstanceGuard::try_acquire_at(&path).unwrap();
        assert!(matches!(first, SingleInstance::Acquired(_)));
        let second = SingleInstanceGuard::try_acquire_at(&path).unwrap();
        assert!(matches!(second, SingleInstance::AlreadyRunning));
        drop(first);
        let third = SingleInstanceGuard::try_acquire_at(&path).unwrap();
        assert!(matches!(third, SingleInstance::Acquired(_)));
    }
}
