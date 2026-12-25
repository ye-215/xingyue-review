use std::sync::Arc;

use crate::library::{validate_book_group_name, BookGroup, BookGroupRepository};
use crate::ReadingError;

pub struct CreateBookGroup {
    groups: Arc<dyn BookGroupRepository>,
}

impl CreateBookGroup {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(&self, name: &str, now_ms: i64) -> Result<BookGroup, ReadingError> {
        let name = validate_book_group_name(name)?;
        self.groups.create_group(&name, now_ms)
    }
}
