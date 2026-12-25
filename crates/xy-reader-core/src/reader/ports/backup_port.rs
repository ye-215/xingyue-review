use crate::reader::{BackupInfo, BackupRestoreOutcome};
use crate::ReadingError;

/// 本地备份导出/恢复端口：只处理用户权威数据，不暴露文件路径与 SQL。
pub trait BackupPort: Send + Sync {
    fn create_backup(&self, now_ms: i64, app_version: &str) -> Result<BackupInfo, ReadingError>;

    fn latest_backup(&self) -> Result<Option<BackupInfo>, ReadingError>;

    fn restore_backup(&self, backup_id: &str) -> Result<BackupRestoreOutcome, ReadingError>;
}
