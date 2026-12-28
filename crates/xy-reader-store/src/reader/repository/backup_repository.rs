use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use xy_reader_model::reader::{
    BackupInfo, BackupManifest, BackupPort, BackupRestoreOutcome, BACKUP_FORMAT_VERSION,
};
use xy_reader_model::ReadingError;

use crate::reader::source::{BackupArchive, BackupStore};
use crate::DataError;

/// OBS-014：本地备份保留最近 10 份，超出后按 ID 最旧优先清理。
const BACKUP_RETENTION_KEEP: usize = 10;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ManifestDto {
    format_version: u32,
    schema_version: i64,
    exported_at: i64,
    app_version: String,
    datasets: Vec<String>,
}

impl From<&BackupManifest> for ManifestDto {
    fn from(manifest: &BackupManifest) -> Self {
        Self {
            format_version: manifest.format_version,
            schema_version: manifest.schema_version,
            exported_at: manifest.exported_at,
            app_version: manifest.app_version.clone(),
            datasets: manifest.datasets.clone(),
        }
    }
}

impl From<ManifestDto> for BackupManifest {
    fn from(dto: ManifestDto) -> Self {
        Self {
            format_version: dto.format_version,
            schema_version: dto.schema_version,
            exported_at: dto.exported_at,
            app_version: dto.app_version,
            datasets: dto.datasets,
        }
    }
}

/// 本地备份实现：manifest 版本校验、快照序列化与归档读写。
pub struct DefaultBackupRepository {
    store: Arc<dyn BackupStore>,
    archive: Arc<dyn BackupArchive>,
}

impl DefaultBackupRepository {
    pub fn new(store: Arc<dyn BackupStore>, archive: Arc<dyn BackupArchive>) -> Self {
        Self { store, archive }
    }

    fn parse_envelope(content: &str) -> Result<(BackupManifest, Map<String, Value>), DataError> {
        let value: Value = serde_json::from_str(content)
            .map_err(|error| DataError::Invalid(format!("备份文件不是有效 JSON: {error}")))?;
        let manifest_value = value
            .get("manifest")
            .ok_or_else(|| DataError::Invalid("备份缺少 manifest".into()))?;
        let dto: ManifestDto = serde_json::from_value(manifest_value.clone())
            .map_err(|error| DataError::Invalid(format!("备份 manifest 无效: {error}")))?;
        let manifest: BackupManifest = dto.into();
        let payload = value
            .get("payload")
            .and_then(Value::as_object)
            .ok_or_else(|| DataError::Invalid("备份缺少 payload".into()))?
            .clone();
        for dataset in &manifest.datasets {
            payload
                .get(dataset)
                .and_then(Value::as_array)
                .ok_or_else(|| DataError::Invalid(format!("备份缺少数据集: {dataset}")))?;
        }
        Ok((manifest, payload))
    }
}

impl BackupPort for DefaultBackupRepository {
    fn create_backup(&self, now_ms: i64, app_version: &str) -> Result<BackupInfo, ReadingError> {
        let snapshot = self
            .store
            .export_snapshot()
            .map_err(DataError::into_reading_error)?;
        let datasets: Vec<String> = snapshot.datasets.keys().cloned().collect();
        let manifest = BackupManifest {
            format_version: BACKUP_FORMAT_VERSION,
            schema_version: snapshot.schema_version,
            exported_at: now_ms,
            app_version: app_version.to_string(),
            datasets,
        };
        let envelope = json!({
            "manifest": ManifestDto::from(&manifest),
            "payload": Value::Object(snapshot.datasets),
        });
        let content = serde_json::to_string_pretty(&envelope)
            .map_err(|error| ReadingError::Storage(format!("备份序列化失败: {error}")))?;
        let backup_id = format!("backup-{now_ms}");
        self.archive
            .write(&backup_id, &content)
            .map_err(DataError::into_reading_error)?;
        // OBS-014：备份清理失败不阻断本次备份成功，仅记录日志。
        if let Err(error) = self.archive.prune(BACKUP_RETENTION_KEEP) {
            eprintln!("本地备份清理旧文件失败：{error}");
        }
        Ok(BackupInfo {
            backup_id,
            manifest,
        })
    }

    fn latest_backup(&self) -> Result<Option<BackupInfo>, ReadingError> {
        // OBS-014：优先使用归档层缓存的最新备份 ID（文件未变不重复扫描全部归档）。
        if let Some(backup_id) = self
            .archive
            .cached_latest_id()
            .map_err(DataError::into_reading_error)?
        {
            if let Some(content) = self
                .archive
                .read(&backup_id)
                .map_err(DataError::into_reading_error)?
            {
                let (manifest, _) =
                    Self::parse_envelope(&content).map_err(DataError::into_reading_error)?;
                return Ok(Some(BackupInfo {
                    backup_id,
                    manifest,
                }));
            }
        }
        let ids = self
            .archive
            .list_ids()
            .map_err(DataError::into_reading_error)?;
        let mut best: Option<BackupInfo> = None;
        let mut first_error: Option<String> = None;
        for backup_id in ids {
            let Some(content) = self
                .archive
                .read(&backup_id)
                .map_err(DataError::into_reading_error)?
            else {
                continue;
            };
            match Self::parse_envelope(&content) {
                Ok((manifest, _)) => {
                    let replace = match &best {
                        None => true,
                        Some(current) => {
                            manifest.exported_at > current.manifest.exported_at
                                || (manifest.exported_at == current.manifest.exported_at
                                    && backup_id > current.backup_id)
                        }
                    };
                    if replace {
                        best = Some(BackupInfo {
                            backup_id,
                            manifest,
                        });
                    }
                }
                Err(error) => {
                    if first_error.is_none() {
                        first_error = Some(format!("{backup_id}: {error}"));
                    }
                }
            }
        }
        if let Some(info) = best {
            return Ok(Some(info));
        }
        if let Some(error) = first_error {
            return Err(ReadingError::InvalidInput(format!(
                "本地备份文件损坏，无法读取：{error}"
            )));
        }
        Ok(None)
    }

    fn restore_backup(&self, backup_id: &str) -> Result<BackupRestoreOutcome, ReadingError> {
        let content = self
            .archive
            .read(backup_id)
            .map_err(DataError::into_reading_error)?
            .ok_or_else(|| ReadingError::InvalidInput(format!("备份不存在: {backup_id}")))?;
        let (manifest, payload) =
            Self::parse_envelope(&content).map_err(DataError::into_reading_error)?;
        if manifest.format_version != BACKUP_FORMAT_VERSION {
            return Err(ReadingError::InvalidInput(format!(
                "备份格式版本不兼容: {}（当前支持 {}）",
                manifest.format_version, BACKUP_FORMAT_VERSION
            )));
        }
        let current_schema = self
            .store
            .current_schema_version()
            .map_err(DataError::into_reading_error)?;
        if manifest.schema_version != current_schema {
            return Err(ReadingError::InvalidInput(format!(
                "备份 schema 版本不兼容: {}（当前 {}）",
                manifest.schema_version, current_schema
            )));
        }
        self.store
            .restore_snapshot(&payload)
            .map_err(DataError::into_reading_error)?;
        Ok(BackupRestoreOutcome {
            backup_id: backup_id.to_string(),
            schema_version: manifest.schema_version,
            dataset_count: manifest.datasets.len(),
        })
    }
}
