/// 本地备份 manifest 的格式版本；与数据库 schema 版本分开演进。
pub const BACKUP_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupManifest {
    pub format_version: u32,
    pub schema_version: i64,
    pub exported_at: i64,
    pub app_version: String,
    pub datasets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupInfo {
    pub backup_id: String,
    pub manifest: BackupManifest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRestoreOutcome {
    pub backup_id: String,
    pub schema_version: i64,
    pub dataset_count: usize,
}
