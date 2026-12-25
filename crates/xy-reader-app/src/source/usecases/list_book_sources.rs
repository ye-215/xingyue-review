use std::sync::Arc;

use crate::source::{BookSourceListItem, BookSourceRepository};
use crate::ReadingError;

pub struct ListBookSources {
    sources: Arc<dyn BookSourceRepository>,
}

impl ListBookSources {
    pub fn new(sources: Arc<dyn BookSourceRepository>) -> Self {
        Self { sources }
    }

    pub fn execute(&self) -> Result<Vec<BookSourceListItem>, ReadingError> {
        self.sources.list_sources()
    }
}
