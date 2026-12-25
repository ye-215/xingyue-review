use std::fs;
use std::path::{Path, PathBuf};

use xy_reader_data::{BackupArchive, DataError};

/// 本地备份文件归档：每份备份一个 JSON 文件，不向调用方暴露路径。
pub struct FileBackupArchive {
    dir: PathBuf,
}

impl FileBackupArchive {
    pub fn new(dir: impl AsRef<Path>) -> Result<Self, DataError> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir).map_err(|error| DataError::Blob(error.to_string()))?;
        Ok(Self { dir })
    }

    fn path_for(&self, backup_id: &str) -> Result<PathBuf, DataError> {
        if backup_id.is_empty()
            || !backup_id
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
        {
            return Err(DataError::Invalid(format!("非法备份标识: {backup_id}")));
        }
        Ok(self.dir.join(format!("{backup_id}.json")))
    }

    fn collect_ids(&self) -> Result<Vec<String>, DataError> {
        let entries =
            fs::read_dir(&self.dir).map_err(|error| DataError::Blob(error.to_string()))?;
        let mut ids = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| DataError::Blob(error.to_string()))?;
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
                ids.push(stem.to_string());
            }
        }
        ids.sort();
        Ok(ids)
    }
}

impl BackupArchive for FileBackupArchive {
    fn write(&self, backup_id: &str, content: &str) -> Result<(), DataError> {
        let path = self.path_for(backup_id)?;
        let temp_path = path.with_extension("json.tmp");
        fs::write(&temp_path, content).map_err(|error| DataError::Blob(error.to_string()))?;
        fs::rename(&temp_path, &path).map_err(|error| DataError::Blob(error.to_string()))?;
        Ok(())
    }

    fn read(&self, backup_id: &str) -> Result<Option<String>, DataError> {
        let path = self.path_for(backup_id)?;
        if !path.exists() {
            return Ok(None);
        }
        fs::read_to_string(&path)
            .map(Some)
            .map_err(|error| DataError::Blob(error.to_string()))
    }

    fn list_ids(&self) -> Result<Vec<String>, DataError> {
        self.collect_ids()
    }
}
