use std::sync::Arc;

use crate::library::{BookGroupRepository, BookSummary};
use crate::ReadingError;

pub struct LoadBookGroupBooks {
    groups: Arc<dyn BookGroupRepository>,
}

impl LoadBookGroupBooks {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(&self, group_id: &str) -> Result<Vec<BookSummary>, ReadingError> {
        self.groups.list_books_in_group(group_id)
    }

    /// 虚拟「默认」分组：未加入任何自定义分组的书籍。
    pub fn execute_default(&self) -> Result<Vec<BookSummary>, ReadingError> {
        self.groups.list_default_group_books()
    }
}
