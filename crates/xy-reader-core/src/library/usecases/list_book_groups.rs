use std::sync::Arc;

use crate::library::{BookGroup, BookGroupRepository};
use crate::ReadingError;

pub struct ListBookGroups {
    groups: Arc<dyn BookGroupRepository>,
}

impl ListBookGroups {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(&self) -> Result<Vec<BookGroup>, ReadingError> {
        self.groups.list_groups()
    }
}
