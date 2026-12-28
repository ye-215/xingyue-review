use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use crate::{BackupArchive, DataError};

#[derive(Debug, Clone, PartialEq, Eq)]
struct ArchiveFingerprint {
    files: Vec<(String, u64, u128)>,
}

/// 本地备份文件归档：每份备份一个 JSON 文件，不向调用方暴露路径。
pub struct FileBackupArchive {
    dir: PathBuf,
    latest_cache: Mutex<Option<(ArchiveFingerprint, Option<String>)>>,
}

impl FileBackupArchive {
    pub fn new(dir: impl AsRef<Path>) -> Result<Self, DataError> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir).map_err(|error| DataError::Blob(error.to_string()))?;
        Ok(Self {
            dir,
            latest_cache: Mutex::new(None),
        })
    }

    fn fingerprint(&self) -> Result<ArchiveFingerprint, DataError> {
        let entries =
            fs::read_dir(&self.dir).map_err(|error| DataError::Blob(error.to_string()))?;
        let mut files = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| DataError::Blob(error.to_string()))?;
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let meta = entry
                .metadata()
                .map_err(|error| DataError::Blob(error.to_string()))?;
            let modified = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            files.push((stem.to_string(), meta.len(), modified));
        }
        files.sort();
        Ok(ArchiveFingerprint { files })
    }

    fn scan_latest_id(&self) -> Result<Option<String>, DataError> {
        let mut files = self.fingerprint()?.files;
        files.sort_by(|left, right| right.0.cmp(&left.0));
        let mut best: Option<(i64, String)> = None;
        for (backup_id, _, _) in files {
            let path = self.dir.join(format!("{backup_id}.json"));
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else {
                continue;
            };
            let Some(exported_at) = value
                .get("manifest")
                .and_then(|manifest| manifest.get("exported_at"))
                .and_then(serde_json::Value::as_i64)
            else {
                continue;
            };
            let replace = match &best {
                None => true,
                Some((current_time, current_id)) => {
                    exported_at > *current_time
                        || (exported_at == *current_time && backup_id > *current_id)
                }
            };
            if replace {
                best = Some((exported_at, backup_id));
            }
        }
        Ok(best.map(|(_, backup_id)| backup_id))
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

    /// OBS-014：按备份 ID 升序保留最新 `keep` 份，清理更早文件避免归档无限累积。
    fn prune(&self, keep: usize) -> Result<usize, DataError> {
        let ids = self.collect_ids()?;
        if ids.len() <= keep {
            return Ok(0);
        }
        let remove_count = ids.len() - keep;
        let mut removed = 0usize;
        for backup_id in ids.into_iter().take(remove_count) {
            let path = self.path_for(&backup_id)?;
            if path.exists() {
                fs::remove_file(&path).map_err(|error| DataError::Blob(error.to_string()))?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// OBS-014：按目录文件指纹缓存最近备份 ID；文件变化后才重新扫描，避免重复进页解析全部归档。
    fn cached_latest_id(&self) -> Result<Option<String>, DataError> {
        let fingerprint = self.fingerprint()?;
        {
            let guard = self
                .latest_cache
                .lock()
                .map_err(|_| DataError::Blob("备份缓存锁异常".into()))?;
            if let Some((cached, latest)) = guard.as_ref() {
                if *cached == fingerprint {
                    return Ok(latest.clone());
                }
            }
        }
        let latest = self.scan_latest_id()?;
        let mut guard = self
            .latest_cache
            .lock()
            .map_err(|_| DataError::Blob("备份缓存锁异常".into()))?;
        *guard = Some((fingerprint, latest.clone()));
        Ok(latest)
    }
}
