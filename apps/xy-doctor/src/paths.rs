//! 数据目录解析：与桌面壳共用 `xy-reader-platform` 的优先级（`XINGYUE_DATA_DIR` > 平台指针 > 默认目录），
//! 但只读计算路径，不创建目录或空库。

use std::path::{Path, PathBuf};

pub const DATA_DIR_ENV: &str = xy_reader_platform::DATA_DIR_ENV;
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

    /// 显式参数 > 平台数据目录解析（与桌面壳同优先级）；只读，不创建目录。
    pub fn resolve(explicit: Option<&str>) -> Result<Self, String> {
        if let Some(dir) = explicit.map(str::trim).filter(|dir| !dir.is_empty()) {
            return Ok(Self::new(dir));
        }
        xy_reader_platform::resolve_data_root_read_only()
            .map(|root| Self::new(root.path().to_path_buf()))
            .map_err(|error| error.user_message())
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
