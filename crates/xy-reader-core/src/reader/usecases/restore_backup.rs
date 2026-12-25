use std::sync::Arc;

use crate::reader::{BackupPort, BackupRestoreOutcome};
use crate::ReadingError;

pub struct RestoreBackup {
    backups: Arc<dyn BackupPort>,
}

impl RestoreBackup {
    pub fn new(backups: Arc<dyn BackupPort>) -> Self {
        Self { backups }
    }

    pub fn execute(&self, backup_id: &str) -> Result<BackupRestoreOutcome, ReadingError> {
        self.backups.restore_backup(backup_id)
    }
}
