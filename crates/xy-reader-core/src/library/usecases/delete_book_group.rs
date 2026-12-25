use std::sync::Arc;

use crate::library::BookGroupRepository;
use crate::ReadingError;

pub struct DeleteBookGroup {
    groups: Arc<dyn BookGroupRepository>,
}

impl DeleteBookGroup {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(&self, group_id: &str) -> Result<bool, ReadingError> {
        if group_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("分组 ID 不能为空".into()));
        }
        self.groups.delete_group(group_id)
    }
}
