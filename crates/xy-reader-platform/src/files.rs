//! 文件能力端口（XY-PLAN-022 WIN-007 / XY-PLAN-023 CHAIN-03）：
//! 系统选择器、受限读写与原子写；平台分支集中在 `files_dialogs`，不新增第三方依赖。

#[cfg(test)]
mod files_tests;

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// 书源/文本文件读取上限：10 MiB。
pub const MAX_TEXT_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// 文件对话框过滤器（扩展名不带点）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// 文件对话框可选参数。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileDialogOptions {
    pub title: String,
    pub filters: Vec<FileDialogFilter>,
    pub start_dir: Option<PathBuf>,
}

/// 面向 UI 的结构化文件错误：细节只进日志，`user_message` 输出安全中文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileToolError {
    Unavailable,
    NotFound,
    PermissionDenied,
    NotAFile,
    TooLarge { limit: u64 },
    InvalidEncoding,
    Io(String),
    Unsupported(String),
}

impl FileToolError {
    pub fn user_message(&self) -> String {
        match self {
            Self::Unavailable => "无法打开系统文件选择器，请检查系统组件或手动输入路径".into(),
            Self::NotFound => "找不到所选文件，请检查路径或文件是否存在".into(),
            Self::PermissionDenied => "无法访问所选文件，请检查文件权限".into(),
            Self::NotAFile => "所选路径不是文件".into(),
            Self::TooLarge { limit } if *limit == MAX_TEXT_FILE_BYTES => {
                "书源文件超过 10 MB 上限".into()
            }
            Self::TooLarge { .. } => "文件超过大小上限".into(),
            Self::InvalidEncoding => "书源文件不是有效的 UTF-8/UTF-16 文本".into(),
            Self::Io(_) => "文件读写失败，请检查磁盘空间或稍后重试".into(),
            Self::Unsupported(detail) if !detail.is_empty() => detail.clone(),
            Self::Unsupported(_) => "当前平台暂不支持该文件操作".into(),
        }
    }
}

impl std::fmt::Display for FileToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

/// 选择单个或多个本地文件；取消返回 `Ok(None)`。
pub fn pick_files(options: &FileDialogOptions) -> Result<Option<Vec<PathBuf>>, FileToolError> {
    crate::files_dialogs::pick_files(options, true)
}

/// 选择单个本地文件（用于只需一个文件的既有入口）。
pub fn pick_single_file(options: &FileDialogOptions) -> Result<Option<PathBuf>, FileToolError> {
    Ok(pick_files(options)?.and_then(|mut files| files.drain(..).next()))
}

/// 选择保存目标路径；取消返回 `Ok(None)`。
pub fn pick_save_path(options: &FileDialogOptions) -> Result<Option<PathBuf>, FileToolError> {
    crate::files_dialogs::pick_save_path(options)
}

/// 选择目录；取消返回 `Ok(None)`。
pub fn pick_directory(options: &FileDialogOptions) -> Result<Option<PathBuf>, FileToolError> {
    crate::files_dialogs::pick_directory(options)
}

/// 受限读取文本文件：拒绝目录/超限文件，BOM 解码规则与 WIN-007 保持一致。
pub fn read_text_limited(path: &Path, max_bytes: u64) -> Result<String, String> {
    let bytes = read_binary_limited(path, max_bytes).map_err(|error| error.user_message())?;
    decode_text(&bytes)
}

/// 受限读取二进制文件：metadata 预检 + 流式读取至上限，超限立即失败避免整文件入内存。
pub fn read_binary_limited(path: &Path, max_bytes: u64) -> Result<Vec<u8>, FileToolError> {
    let meta = fs::metadata(path).map_err(map_io_error)?;
    if !meta.is_file() {
        return Err(FileToolError::NotAFile);
    }
    if meta.len() > max_bytes {
        return Err(FileToolError::TooLarge { limit: max_bytes });
    }
    let file = File::open(path).map_err(map_io_error)?;
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(map_io_error)?;
    if bytes.len() as u64 > max_bytes {
        return Err(FileToolError::TooLarge { limit: max_bytes });
    }
    Ok(bytes)
}

/// 原子写：同目录临时文件 → sync → 替换目标；失败保留旧目标并清理临时文件。
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), FileToolError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| FileToolError::Io("目标文件缺少父目录".into()))?;
    if !parent.is_dir() {
        return Err(FileToolError::NotFound);
    }
    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        ".xingyue-write-{}-{}-{}.tmp",
        std::process::id(),
        stamp,
        counter
    );
    let tmp_path = parent.join(tmp_name);
    let write_result = (|| -> Result<(), FileToolError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)
            .map_err(map_io_error)?;
        file.write_all(bytes).map_err(map_io_error)?;
        file.sync_all().map_err(map_io_error)?;
        Ok(())
    })();
    if let Err(error) = write_result {
        let _cleanup = fs::remove_file(&tmp_path);
        return Err(error);
    }
    let backup = if path.exists() {
        let backup_path = parent.join(format!(
            ".xingyue-write-backup-{}-{}.bak",
            std::process::id(),
            counter
        ));
        match fs::rename(path, &backup_path) {
            Ok(()) => Some(backup_path),
            Err(error) => {
                let _cleanup = fs::remove_file(&tmp_path);
                return Err(map_io_error(error));
            }
        }
    } else {
        None
    };
    match fs::rename(&tmp_path, path) {
        Ok(()) => {
            if let Some(backup_path) = backup {
                let _cleanup = fs::remove_file(backup_path);
            }
            Ok(())
        }
        Err(error) => {
            if let Some(backup_path) = backup {
                let _restore = fs::rename(&backup_path, path);
            }
            let _cleanup = fs::remove_file(&tmp_path);
            Err(map_io_error(error))
        }
    }
}

fn map_io_error(error: std::io::Error) -> FileToolError {
    use std::io::ErrorKind;
    match error.kind() {
        ErrorKind::NotFound => FileToolError::NotFound,
        ErrorKind::PermissionDenied => FileToolError::PermissionDenied,
        _ => FileToolError::Io(error.to_string()),
    }
}

/// 兼容 WIN-007 既有入口：选择单个书源文本文件；取消返回 `Ok(None)`。
pub fn pick_text_file() -> Result<Option<PathBuf>, String> {
    let options = FileDialogOptions {
        title: "选择书源文件".into(),
        filters: vec![FileDialogFilter {
            name: "书源文本".into(),
            extensions: vec!["json".into(), "txt".into()],
        }],
        start_dir: None,
    };
    pick_single_file(&options).map_err(|error| error.user_message())
}

/// 解码 UTF-8（可带 BOM）与 UTF-16 LE/BE BOM 文本。
pub fn decode_text(bytes: &[u8]) -> Result<String, String> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return std::str::from_utf8(&bytes[3..])
            .map(|text| text.to_string())
            .map_err(|_| "书源文件不是有效的 UTF-8/UTF-16 文本".into());
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect::<Vec<_>>();
        return Ok(String::from_utf16_lossy(&units));
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect::<Vec<_>>();
        return Ok(String::from_utf16_lossy(&units));
    }
    std::str::from_utf8(bytes)
        .map(|text| text.to_string())
        .map_err(|_| "书源文件不是有效的 UTF-8/UTF-16 文本".into())
}
