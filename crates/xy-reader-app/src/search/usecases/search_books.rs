use std::sync::Arc;

use crate::search::{BookDiscoveryPort, SearchBooksResult, SourceRequestContext};
use crate::ReadingError;

/// B 主路径：搜索只返回派生候选，不写入权威书架表。
#[derive(Clone)]
pub struct SearchBooks {
    discovery: Arc<dyn BookDiscoveryPort>,
}

impl SearchBooks {
    pub fn new(discovery: Arc<dyn BookDiscoveryPort>) -> Self {
        Self { discovery }
    }

    pub fn execute(&self, query: &str) -> Result<SearchBooksResult, ReadingError> {
        let ctx = SourceRequestContext::default();
        self.discovery.search_books(query, &ctx)
    }
}
