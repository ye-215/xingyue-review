use std::path::{Component, Path, PathBuf};

use xy_reader_data::{BlobStore, DataError};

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
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| DataError::Blob(format!("create dir failed: {error}")))?;
        }
        std::fs::write(&path, content)
            .map_err(|error| DataError::Blob(format!("write {} failed: {error}", path.display())))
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
}
