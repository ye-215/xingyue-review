use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

use crate::{BlobStore, DataError};

/// 以缓存根目录为边界的 UTF-8 正文文件存储。
pub struct FileBlobStore {
    root: PathBuf,
}

impl FileBlobStore {
    pub fn new(root: impl AsRef<Path>) -> Result<Self, DataError> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(&root)
            .map_err(|error| DataError::Blob(format!("create cache dir failed: {error}")))?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn resolve(&self, relative_path: &str) -> Result<PathBuf, DataError> {
        let relative = Path::new(relative_path);
        if relative.is_absolute()
            || relative.components().any(|part| {
                matches!(
                    part,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
        {
            return Err(DataError::Invalid(format!(
                "invalid cache relative path: {relative_path}"
            )));
        }
        Ok(self.root.join(relative))
    }
}

impl BlobStore for FileBlobStore {
    fn read(&self, relative_path: &str) -> Result<Option<String>, DataError> {
        let path = self.resolve(relative_path)?;
        match std::fs::read_to_string(&path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(DataError::Blob(format!(
                "read {} failed: {error}",
                path.display()
            ))),
        }
    }

    fn write(&self, relative_path: &str, content: &str) -> Result<(), DataError> {
        let path = self.resolve(relative_path)?;
        let parent = path
            .parent()
            .ok_or_else(|| DataError::Blob("invalid cache path".into()))?;
        std::fs::create_dir_all(parent)
            .map_err(|error| DataError::Blob(format!("create dir failed: {error}")))?;
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| DataError::Blob("invalid cache file name".into()))?;
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = parent.join(format!(".{file_name}.tmp-{}-{seq}", std::process::id()));
        if let Err(error) = std::fs::write(&temp_path, content) {
            let _ = std::fs::remove_file(&temp_path);
            return Err(DataError::Blob(format!(
                "write {} failed: {error}",
                temp_path.display()
            )));
        }
        if let Err(error) = std::fs::rename(&temp_path, &path) {
            // Windows 不允许 rename 覆盖已存在目标：先把旧文件改名为备份，
            // 新文件成功就位后再删备份；任一步失败则恢复旧文件，保证不丢旧缓存。
            if !path.exists() {
                let _ = std::fs::remove_file(&temp_path);
                return Err(DataError::Blob(format!(
                    "rename {} failed: {error}",
                    path.display()
                )));
            }
            let backup_path = parent.join(format!(".{file_name}.bak-{}-{seq}", std::process::id()));
            std::fs::rename(&path, &backup_path).map_err(|backup_error| {
                let _ = std::fs::remove_file(&temp_path);
                DataError::Blob(format!(
                    "replace {} failed: {error}; backup: {backup_error}",
                    path.display()
                ))
            })?;
            if let Err(retry_error) = std::fs::rename(&temp_path, &path) {
                let _ = std::fs::rename(&backup_path, &path);
                let _ = std::fs::remove_file(&temp_path);
                return Err(DataError::Blob(format!(
                    "rename {} failed: {error}; retry: {retry_error}",
                    path.display()
                )));
            }
            let _ = std::fs::remove_file(&backup_path);
        }
        Ok(())
    }

    fn remove(&self, relative_path: &str) -> Result<(), DataError> {
        let path = self.resolve(relative_path)?;
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(DataError::Blob(format!(
                "remove {} failed: {error}",
                path.display()
            ))),
        }
    }

    fn list_paths(&self) -> Result<Vec<String>, DataError> {
        let mut out = Vec::new();
        for sub in ["chapters", "source_raw"] {
            let root = self.root.join(sub);
            if !root.exists() {
                continue;
            }
            collect_files(&self.root, &root, &mut out)?;
        }
        out.sort();
        Ok(out)
    }
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), DataError> {
    let entries = std::fs::read_dir(dir)
        .map_err(|error| DataError::Blob(format!("read dir {} failed: {error}", dir.display())))?;
    for entry in entries {
        let entry =
            entry.map_err(|error| DataError::Blob(format!("read dir entry failed: {error}")))?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if let Ok(relative) = path.strip_prefix(root) {
            if let Some(text) = relative.to_str() {
                out.push(text.replace('\\', "/"));
            }
        }
    }
    Ok(())
}
