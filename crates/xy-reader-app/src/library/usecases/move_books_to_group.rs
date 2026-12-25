use std::collections::BTreeSet;
use std::sync::Arc;

use crate::library::BookGroupRepository;
use crate::ReadingError;

pub struct MoveBooksToGroup {
    groups: Arc<dyn BookGroupRepository>,
}

impl MoveBooksToGroup {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(
        &self,
        book_ids: &[String],
        target_group_id: Option<&str>,
        now_ms: i64,
    ) -> Result<usize, ReadingError> {
        if book_ids.is_empty() {
            return Err(ReadingError::InvalidInput("请先选择要移动的书籍".into()));
        }
        let unique: BTreeSet<&str> = book_ids.iter().map(String::as_str).collect();
        if unique.len() != book_ids.len() {
            return Err(ReadingError::InvalidInput("书籍列表不能包含重复项".into()));
        }
        if book_ids.iter().any(|id| id.trim().is_empty()) {
            return Err(ReadingError::InvalidInput("书籍 ID 不能为空".into()));
        }
        if target_group_id.is_some_and(|id| id.trim().is_empty()) {
            return Err(ReadingError::InvalidInput("目标分组 ID 不能为空".into()));
        }
        self.groups
            .move_books_to_group(book_ids, target_group_id, now_ms)
    }
}
