use std::sync::Arc;

use crate::library::{validate_book_group_name, BookGroupRepository};
use crate::ReadingError;

pub struct RenameBookGroup {
    groups: Arc<dyn BookGroupRepository>,
}

impl RenameBookGroup {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(&self, group_id: &str, name: &str, now_ms: i64) -> Result<bool, ReadingError> {
        if group_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("分组 ID 不能为空".into()));
        }
        let name = validate_book_group_name(name)?;
        self.groups.rename_group(group_id, &name, now_ms)
    }
}
