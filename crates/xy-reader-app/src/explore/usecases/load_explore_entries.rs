use std::sync::Arc;

use crate::explore::{ExploreEntry, ExploreRepository};
use crate::ReadingError;

pub struct LoadExploreEntries {
    repository: Arc<dyn ExploreRepository>,
}

impl LoadExploreEntries {
    pub fn new(repository: Arc<dyn ExploreRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) -> Result<Vec<ExploreEntry>, ReadingError> {
        self.repository.list_entries()
    }
}
