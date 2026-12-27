//! 数据目录解析：与桌面壳 `apps/reader-desktop` 保持同一默认位置与环境变量（`XINGYUE_DESKTOP_DATA_DIR`）。

use std::path::{Path, PathBuf};

pub const DATA_DIR_ENV: &str = "XINGYUE_DESKTOP_DATA_DIR";
pub const DB_FILE_NAME: &str = "reader-desktop.db";
pub const CACHE_DIR_NAME: &str = "cache";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorPaths {
    data_dir: PathBuf,
}

impl DoctorPaths {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
        }
    }

    /// 按壳层同一规则解析数据目录：显式参数 > 环境变量 > APPDATA > XDG_DATA_HOME > HOME > 可执行文件旁。
    pub fn resolve(explicit: Option<&str>) -> Self {
        if let Some(dir) = explicit.map(str::trim).filter(|dir| !dir.is_empty()) {
            return Self::new(dir);
        }
        if let Ok(dir) = std::env::var(DATA_DIR_ENV) {
            if !dir.trim().is_empty() {
                return Self::new(dir);
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.trim().is_empty() {
                return Self::new(PathBuf::from(appdata).join("XingYueReaderDesktop"));
            }
        }
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return Self::new(PathBuf::from(xdg).join("xingyue-reader-desktop"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return Self::new(PathBuf::from(home).join(".local/share/xingyue-reader-desktop"));
            }
        }
        let fallback = std::env::current_exe()
            .ok()
            .and_then(|path| {
                path.parent()
                    .map(|parent| parent.join("xingyue-reader-desktop-data"))
            })
            .unwrap_or_else(|| PathBuf::from("xingyue-reader-desktop-data"));
        Self::new(fallback)
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join(DB_FILE_NAME)
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.data_dir.join(CACHE_DIR_NAME)
    }
}

/// 只读统计目录下的文件数与字节数；目录不存在时返回 (0, 0)。
pub fn directory_usage(dir: &Path) -> (u64, u64) {
    let mut stack = vec![dir.to_path_buf()];
    let mut files = 0u64;
    let mut bytes = 0u64;
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file() {
                files += 1;
                bytes = bytes.saturating_add(meta.len());
            }
        }
    }
    (files, bytes)
}
