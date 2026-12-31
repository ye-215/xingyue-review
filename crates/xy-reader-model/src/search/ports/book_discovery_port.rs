use std::sync::atomic::{AtomicUsize, Ordering};

use crate::search::{
    BookDetail, ChapterDraft, SearchBooksResult, SearchEvent, SearchProgressBatch,
    SearchProgressSnapshot, SearchResumeState, SearchSessionLimits, SearchSessionOutcome,
    SearchSessionPhase, SourceRequestContext,
};
use crate::ReadingError;

/// 发现端口（外部网络/切片夹具）：搜索、详情、目录、URL 解析都只走这里。
///
/// 约定：
/// - `source_key` 全链路等于 `BookSource.source_url`；
/// - `detail_key` 是适配器自持的不透明键，Core/UI 不得解析；
/// - `search_books` 固定 `page=1`，部分源失败放在 `SearchBooksResult.failures`，全部源失败也返回 `Ok`；
/// - `timeout_ms == 0` 使用适配器默认预算（旧引擎默认 30s）。
pub trait BookDiscoveryPort: Send + Sync {
    fn search_books(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError>;

    /// 流式多源搜索：默认退化为同步结果单批上报，旧实现无需改动即可兼容。
    fn search_books_streaming(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        on_batch: &(dyn Fn(SearchProgressBatch) + Send + Sync),
    ) -> Result<SearchBooksResult, ReadingError> {
        let result = self.search_books(query, ctx)?;
        let total_sources = if result.items.is_empty() && result.failures.is_empty() {
            0
        } else {
            1
        };
        on_batch(SearchProgressBatch {
            items: result.items.clone(),
            completed_sources: total_sources,
            total_sources,
            final_batch: true,
        });
        Ok(result)
    }

    /// 会话式搜索（`XY-ADR-0020`）：默认退化为旧 `search_books_streaming` 的一次完整运行，
    /// 旧测试/夹具实现无需改动；真实引擎实现支持 `Running/Draining/Paused/Stopped/Completed`、
    /// 立即结果事件与有界背压。
    ///
    /// 默认实现忽略 `resume`（旧实现无暂停/继续能力），按完整新搜索执行；回调在调用线程上同步触发。
    fn search_books_session(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        _resume: Option<&SearchResumeState>,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        let completed = AtomicUsize::new(0);
        let total = AtomicUsize::new(0);
        let result = self.search_books_streaming(query, ctx, &|batch| {
            let total_sources = batch.total_sources;
            completed.store(batch.completed_sources, Ordering::SeqCst);
            total.store(total_sources, Ordering::SeqCst);
            for item in batch.items {
                on_event(SearchEvent::Result { item });
            }
            let phase = if batch.final_batch {
                SearchSessionPhase::Completed
            } else {
                SearchSessionPhase::Running
            };
            on_event(SearchEvent::Progress {
                snapshot: SearchProgressSnapshot {
                    phase,
                    scanned: batch.completed_sources,
                    pending: total_sources.saturating_sub(batch.completed_sources),
                    round2_scanned: 0,
                    round2_total: 0,
                    total_sources,
                    ..SearchProgressSnapshot::default()
                },
            });
        })?;
        let total_sources = total.load(Ordering::SeqCst);
        let mut outcome = SearchSessionOutcome::completed(result, total_sources);
        outcome.snapshot.scanned = completed.load(Ordering::SeqCst);
        on_event(SearchEvent::PhaseChanged {
            phase: SearchSessionPhase::Completed,
            resume: None,
        });
        on_event(SearchEvent::Final {
            result: outcome.result.clone(),
            snapshot: outcome.snapshot.clone(),
            resume: None,
        });
        Ok(outcome)
    }

    /// 带运行限制的会话入口（`XY-PLAN-030` Phase 3）：换源分轮传单源预算/软截止/轮次；
    /// 默认实现忽略限制并退化为 `search_books_session`，旧实现无需改动。
    fn search_books_session_with_limits(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        _limits: &SearchSessionLimits,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        self.search_books_session(query, ctx, resume, on_event)
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError>;
    /// 按来源 + 书 URL 取目录；`toc_url` 为 `None` 时由适配器回退 `book_url`。
    fn fetch_chapters(
        &self,
        source_key: &str,
        book_url: &str,
        toc_url: Option<&str>,
        ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, ReadingError>;
    /// 添加 URL：按书籍页 URL 解析详情与目录；无法解析时返回明确错误。
    fn resolve_book_url(
        &self,
        url: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError>;
}
