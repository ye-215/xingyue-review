use std::sync::Arc;

use crate::explore::{ExploreBookPage, ExploreRepository};
use crate::ReadingError;

pub struct LoadExploreBooks {
    repository: Arc<dyn ExploreRepository>,
}

impl LoadExploreBooks {
    pub fn new(repository: Arc<dyn ExploreRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(
        &self,
        source_id: &str,
        category_key: &str,
        page: u32,
        page_size: u32,
        force_refresh: bool,
    ) -> Result<ExploreBookPage, ReadingError> {
        if source_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("发现源标识不能为空".into()));
        }
        if category_key.trim().is_empty() {
            return Err(ReadingError::InvalidInput("分类标识不能为空".into()));
        }
        if page == 0 {
            return Err(ReadingError::InvalidInput("页码必须从 1 开始".into()));
        }
        if page_size == 0 {
            return Err(ReadingError::InvalidInput("每页数量必须大于 0".into()));
        }
        self.repository
            .load_books(source_id, category_key, page, page_size, force_refresh)
    }
}
