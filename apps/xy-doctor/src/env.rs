//! `xy-doctor env`：只读环境信息（不打开数据库、不创建目录）。

use std::fs;
use std::path::Path;

use crate::paths::{directory_usage, DoctorPaths};

fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}

pub fn render(paths: &DoctorPaths) -> String {
    let db = paths.db_path();
    let cache = paths.cache_dir();
    let (cache_files, cache_bytes) = directory_usage(&cache);
    let exe = std::env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| "（未知）".into());
    let mut lines = vec![
        format!("doctor_version: {}", env!("CARGO_PKG_VERSION")),
        format!("os: {}", std::env::consts::OS),
        format!("arch: {}", std::env::consts::ARCH),
        format!("exe: {exe}"),
        format!("data_dir: {}", paths.data_dir().display()),
        format!("data_dir_exists: {}", paths.data_dir().is_dir()),
        format!("db_path: {}", db.display()),
        format!("db_exists: {}", db.is_file()),
        format!("db_size_bytes: {}", file_size(&db)),
        format!("cache_dir: {}", cache.display()),
        format!("cache_dir_exists: {}", cache.is_dir()),
        format!("cache_files: {cache_files}"),
        format!("cache_bytes: {cache_bytes}"),
    ];
    lines.push(format!(
        "want_dir_env: {}",
        std::env::var(crate::paths::DATA_DIR_ENV).unwrap_or_else(|_| "（未设置）".into())
    ));
    lines.join("\n")
}
