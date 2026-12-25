use std::sync::Arc;

use crate::source::{BookSourceEdit, BookSourceRepository};
use crate::ReadingError;

pub struct UpdateBookSource {
    sources: Arc<dyn BookSourceRepository>,
}

impl UpdateBookSource {
    pub fn new(sources: Arc<dyn BookSourceRepository>) -> Self {
        Self { sources }
    }

    pub fn execute(&self, edit: &BookSourceEdit, now_ms: i64) -> Result<(), ReadingError> {
        if edit.name.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书源名称不能为空".into()));
        }
        if edit.source_url.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书源 URL 不能为空".into()));
        }
        self.sources.update_source(edit, now_ms)
    }
}
