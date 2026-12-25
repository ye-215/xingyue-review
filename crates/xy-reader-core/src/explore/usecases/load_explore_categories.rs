use std::sync::Arc;

use crate::explore::{ExploreCategory, ExploreRepository};
use crate::ReadingError;

pub struct LoadExploreCategories {
    repository: Arc<dyn ExploreRepository>,
}

impl LoadExploreCategories {
    pub fn new(repository: Arc<dyn ExploreRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(
        &self,
        source_id: &str,
        force_refresh: bool,
    ) -> Result<Vec<ExploreCategory>, ReadingError> {
        if source_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("发现源标识不能为空".into()));
        }
        self.repository.load_categories(source_id, force_refresh)
    }
}
