use std::sync::Arc;

use crate::search::{
    BookDiscoveryPort, SearchBooksResult, SearchProgressBatch, SourceRequestContext,
};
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

    /// 流式搜索：逐批回调增量结果，返回最终聚合结果。
    pub fn execute_streaming(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        on_batch: &(dyn Fn(SearchProgressBatch) + Send + Sync),
    ) -> Result<SearchBooksResult, ReadingError> {
        self.discovery.search_books_streaming(query, ctx, on_batch)
    }
}
