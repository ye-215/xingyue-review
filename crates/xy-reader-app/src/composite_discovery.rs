//! 双轨发现路由（XY-PLAN-008 §5.5）：
//! - 库内存在「启用且非夹具协议的文本源」时，只走真实适配器；
//! - 否则走夹具发现；判断在请求前完成，真实源失败时不自动回退夹具。
//!
//! 书源是否属于夹具协议只看 URL scheme，不解析书源规则。

use std::sync::Arc;

use crate::{
    BookDetail, BookDiscoveryPort, BookSourceRepository, BookSourceType, ChapterDraft,
    ReadingError, SearchBooksResult, SearchEvent, SearchResumeState, SearchSessionLimits,
    SearchSessionOutcome, SourceRequestContext,
};

pub(crate) struct CompositeBookDiscovery {
    sources: Arc<dyn BookSourceRepository>,
    real: Arc<dyn BookDiscoveryPort>,
    fixture: Arc<dyn BookDiscoveryPort>,
}

impl CompositeBookDiscovery {
    pub(crate) fn new(
        sources: Arc<dyn BookSourceRepository>,
        real: Arc<dyn BookDiscoveryPort>,
        fixture: Arc<dyn BookDiscoveryPort>,
    ) -> Self {
        Self {
            sources,
            real,
            fixture,
        }
    }

    fn has_real_source(&self) -> Result<bool, ReadingError> {
        Ok(self.sources.list_sources()?.into_iter().any(|item| {
            item.source.is_enabled
                && item.source.source_type == BookSourceType::Text
                && is_online_source_url(&item.source.source_url)
        }))
    }

    fn active(&self) -> Result<&Arc<dyn BookDiscoveryPort>, ReadingError> {
        if self.has_real_source()? {
            Ok(&self.real)
        } else {
            Ok(&self.fixture)
        }
    }
}

impl BookDiscoveryPort for CompositeBookDiscovery {
    fn search_books(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError> {
        self.active()?.search_books(query, ctx)
    }

    fn search_books_session(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        self.active()?
            .search_books_session(query, ctx, resume, on_event)
    }

    fn search_books_session_with_limits(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        limits: &SearchSessionLimits,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        self.active()?
            .search_books_session_with_limits(query, ctx, resume, limits, on_event)
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        self.active()?.load_book_detail(detail_key, ctx)
    }

    fn fetch_chapters(
        &self,
        source_key: &str,
        book_url: &str,
        toc_url: Option<&str>,
        ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, ReadingError> {
        self.active()?
            .fetch_chapters(source_key, book_url, toc_url, ctx)
    }

    fn resolve_book_url(
        &self,
        url: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        self.active()?.resolve_book_url(url, ctx)
    }
}

/// 真实书源使用 http(s) 站点地址；`fixture://` 与示例 key 统一归夹具。
pub(crate) fn is_online_source_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("http://") || trimmed.starts_with("https://")
}
