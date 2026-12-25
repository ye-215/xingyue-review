use std::sync::Arc;

use crate::reader::{BackupInfo, BackupPort};
use crate::ReadingError;

pub struct CreateBackup {
    backups: Arc<dyn BackupPort>,
}

impl CreateBackup {
    pub fn new(backups: Arc<dyn BackupPort>) -> Self {
        Self { backups }
    }

    pub fn execute(&self, now_ms: i64, app_version: &str) -> Result<BackupInfo, ReadingError> {
        self.backups.create_backup(now_ms, app_version)
    }
}
