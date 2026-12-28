use super::*;

impl BookshelfFeature {
    pub(super) fn delete_group_inner(&mut self, group_id: &str) -> Result<bool, ReadingError> {
        self.clear_operation_feedback();
        let affected_books = self
            .summaries
            .iter()
            .find(|summary| summary.id.as_deref() == Some(group_id))
            .map(|summary| summary.book_count)
            .unwrap_or(0);
        match self.delete_group.execute(group_id) {
            Ok(changed) => {
                if changed {
                    if self.filter.group_id() == Some(group_id) {
                        self.filter = ShelfGroupFilter::All;
                    }
                    if let Err(error) = self.refresh_summaries() {
                        self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                    }
                    self.operation_message = Some(if affected_books > 0 {
                        format!("已删除分组，{affected_books} 本书已移入「默认」分组")
                    } else {
                        "已删除分组，书籍已保留在书架".to_string()
                    });
                }
                Ok(changed)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }
}
