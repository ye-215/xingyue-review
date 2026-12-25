use std::sync::Arc;

use crate::source::BookSourceRepository;
use crate::ReadingError;

pub struct SetExploreSourcePinned {
    sources: Arc<dyn BookSourceRepository>,
}

impl SetExploreSourcePinned {
    pub fn new(sources: Arc<dyn BookSourceRepository>) -> Self {
        Self { sources }
    }

    pub fn execute(&self, source_id: &str, pinned: bool) -> Result<i64, ReadingError> {
        if source_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("发现源标识不能为空".into()));
        }
        self.sources.set_source_pinned(source_id, pinned)
    }
}
