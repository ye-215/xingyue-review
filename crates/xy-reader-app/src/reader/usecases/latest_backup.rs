use std::sync::Arc;

use crate::reader::{BackupInfo, BackupPort};
use crate::ReadingError;

#[derive(Clone)]
pub struct LatestBackup {
    backups: Arc<dyn BackupPort>,
}

impl LatestBackup {
    pub fn new(backups: Arc<dyn BackupPort>) -> Self {
        Self { backups }
    }

    pub fn execute(&self) -> Result<Option<BackupInfo>, ReadingError> {
        self.backups.latest_backup()
    }
}
