use std::collections::BTreeSet;
use std::sync::Arc;

use crate::library::BookGroupRepository;
use crate::ReadingError;

pub struct ReorderBookGroups {
    groups: Arc<dyn BookGroupRepository>,
}

impl ReorderBookGroups {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(&self, ordered_group_ids: &[String], now_ms: i64) -> Result<bool, ReadingError> {
        if ordered_group_ids.is_empty() {
            return Err(ReadingError::InvalidInput("分组顺序不能为空".into()));
        }
        let unique: BTreeSet<&str> = ordered_group_ids.iter().map(String::as_str).collect();
        if unique.len() != ordered_group_ids.len() {
            return Err(ReadingError::InvalidInput("分组顺序不能包含重复项".into()));
        }
        if ordered_group_ids.iter().any(|id| id.trim().is_empty()) {
            return Err(ReadingError::InvalidInput("分组 ID 不能为空".into()));
        }
        self.groups.reorder_groups(ordered_group_ids, now_ms)
    }
}
