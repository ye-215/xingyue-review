use std::sync::Arc;

use crate::search::{
    BookDiscoveryPort, SearchBooksResult, SearchEvent, SearchProgressBatch, SearchResumeState,
    SearchSessionLimits, SearchSessionOutcome, SourceRequestContext,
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

    /// 会话式搜索：事件按条即时回调，支持软截止暂停与继续（`XY-ADR-0020` Phase 2）。
    pub fn execute_session(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        self.discovery
            .search_books_session(query, ctx, resume, on_event)
    }

    /// 带分轮预算/软截止的会话搜索（换源 Phase 3 使用）。
    pub fn execute_session_with_limits(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        limits: &SearchSessionLimits,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        self.discovery
            .search_books_session_with_limits(query, ctx, resume, limits, on_event)
    }
}
