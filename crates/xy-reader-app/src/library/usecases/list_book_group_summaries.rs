use std::sync::Arc;

use crate::library::{BookGroupRepository, BookGroupSummary};
use crate::ReadingError;

pub struct ListBookGroupSummaries {
    groups: Arc<dyn BookGroupRepository>,
}

impl ListBookGroupSummaries {
    pub fn new(groups: Arc<dyn BookGroupRepository>) -> Self {
        Self { groups }
    }

    pub fn execute(&self) -> Result<Vec<BookGroupSummary>, ReadingError> {
        self.groups.list_group_summaries()
    }
}
