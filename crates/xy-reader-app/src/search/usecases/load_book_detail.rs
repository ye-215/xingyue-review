use std::sync::Arc;

use crate::search::{BookDetail, BookDiscoveryPort, SourceRequestContext};
use crate::ReadingError;

/// B 主路径：详情读取是派生展示，只有后续“加入书架”才落权威表。
#[derive(Clone)]
pub struct LoadBookDetail {
    discovery: Arc<dyn BookDiscoveryPort>,
}

impl LoadBookDetail {
    pub fn new(discovery: Arc<dyn BookDiscoveryPort>) -> Self {
        Self { discovery }
    }

    pub fn execute(&self, detail_key: &str) -> Result<BookDetail, ReadingError> {
        if detail_key.trim().is_empty() {
            return Err(ReadingError::InvalidInput("详情标识不能为空".into()));
        }
        let ctx = SourceRequestContext::default();
        self.discovery.load_book_detail(detail_key, &ctx)
    }
}
