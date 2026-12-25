use std::sync::Arc;

use crate::explore::ExploreSourceEdit;
use crate::source::{BookSourceEdit, BookSourceRepository, UpdateBookSource};
use crate::ReadingError;

/// 发现页源基础信息编辑：读取原源并复用 `UpdateBookSource`，保持 URL/启停状态不变。
pub struct UpdateExploreSource {
    sources: Arc<dyn BookSourceRepository>,
    update_book_source: UpdateBookSource,
}

impl UpdateExploreSource {
    pub fn new(sources: Arc<dyn BookSourceRepository>) -> Self {
        Self {
            update_book_source: UpdateBookSource::new(sources.clone()),
            sources,
        }
    }

    pub fn execute(&self, edit: &ExploreSourceEdit, now_ms: i64) -> Result<(), ReadingError> {
        if edit.source_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("发现源标识不能为空".into()));
        }
        let source = self
            .sources
            .get_source(&edit.source_id)?
            .ok_or_else(|| ReadingError::InvalidInput("书源不存在或已被删除".into()))?;
        let book_edit = BookSourceEdit {
            source_id: source.id,
            name: edit.name.clone(),
            source_url: source.source_url,
            comment: edit.comment.clone(),
            is_enabled: source.is_enabled,
            is_explore_enabled: edit.is_explore_enabled,
            group_names: edit.group_names.clone(),
        };
        self.update_book_source.execute(&book_edit, now_ms)
    }
}
