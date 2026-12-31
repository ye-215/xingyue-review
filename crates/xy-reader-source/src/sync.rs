//! 同步桥：Host 的同步端口（Slint 主线程/旧适配器接口）通过独立 tokio runtime `block_on` 源引擎 async API。
//! 不得在 tokio worker 上调用 `block_on`；Host 同步线程与测试普通线程均不属于 tokio 上下文。

use std::future::Future;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use xy_reader_model::{
    BookDetail, BookSource, ChapterDraft, SearchEvent, SearchResumeState, SearchSessionOutcome,
    SourceCheckEvent, SourceCheckOutcome, SourceCheckResumeState, SourceCheckSessionLimits,
    SourceRequestContext,
};

use crate::cache::CompiledSourceEntry;
use crate::engine::SourceEngine;
use crate::pipeline::content::ContentOutcome;
use crate::search_batch::{SearchBatchOptions, SearchBatchOutcome, SearchBatchUpdate};
use crate::search_session::SearchSessionOptions;

pub struct SyncSource {
    rt: tokio::runtime::Runtime,
    engine: Arc<SourceEngine>,
}

impl SyncSource {
    pub fn new(engine: Arc<SourceEngine>) -> io::Result<Self> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .thread_name("xy-source-sync")
            .build()?;
        Ok(Self { rt, engine })
    }

    pub fn engine(&self) -> &Arc<SourceEngine> {
        &self.engine
    }

    pub fn block_on<F: Future>(&self, fut: F) -> F::Output {
        self.rt.block_on(fut)
    }

    fn timeout_ms(engine: &SourceEngine, ctx: &SourceRequestContext) -> u64 {
        if ctx.timeout_ms > 0 {
            ctx.timeout_ms
        } else {
            engine.config().default_timeout_ms
        }
    }

    pub fn search_batch(
        &self,
        sources: &[BookSource],
        query: &str,
        options: SearchBatchOptions,
        ctx: &SourceRequestContext,
    ) -> Result<SearchBatchOutcome, xy_reader_model::SourceFailure> {
        let timeout = Self::timeout_ms(&self.engine, ctx);
        let opts = SearchBatchOptions {
            timeout_ms: Some(timeout),
            ..options
        };
        self.rt
            .block_on(self.engine.search_batch(sources, query, opts, &ctx.cancel))
    }

    /// 流式多源搜索：复用 `search_batch_with_updates`，每个批次通过同步回调上报；返回最终聚合结果。
    pub fn search_batch_streaming(
        &self,
        sources: &[BookSource],
        query: &str,
        options: SearchBatchOptions,
        ctx: &SourceRequestContext,
        on_update: &(dyn Fn(SearchBatchUpdate) + Send + Sync),
    ) -> Result<SearchBatchOutcome, xy_reader_model::SourceFailure> {
        let timeout = Self::timeout_ms(&self.engine, ctx);
        let opts = SearchBatchOptions {
            timeout_ms: Some(timeout),
            ..options
        };
        let engine = self.engine.clone();
        let sources_owned = sources.to_vec();
        let query_owned = query.to_string();
        let cancel = ctx.cancel.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<SearchBatchUpdate>();
        let (done_tx, mut done_rx) = tokio::sync::oneshot::channel();
        self.rt.spawn(async move {
            let result = engine
                .search_batch_with_updates(&sources_owned, &query_owned, opts, &cancel, Some(tx))
                .await;
            let _ = done_tx.send(result);
        });
        self.rt.block_on(async move {
            let mut rx_open = true;
            let mut result = None;
            while result.is_none() {
                tokio::select! {
                    maybe = rx.recv(), if rx_open => {
                        match maybe {
                            Some(update) => on_update(update),
                            None => rx_open = false,
                        }
                    }
                    done = &mut done_rx => {
                        result = Some(done);
                    }
                }
            }
            while let Ok(update) = rx.try_recv() {
                on_update(update);
            }
            match result {
                Some(Ok(inner)) => inner,
                _ => Err(crate::failure::cancelled_failure("search_batch", "", "")),
            }
        })
    }

    /// 新会话入口（Phase 1）：由同步桥线程 `block_on` 会话执行器；事件在调用线程同步回调。
    pub fn search_session(
        &self,
        sources: &[BookSource],
        query: &str,
        options: SearchSessionOptions,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> SearchSessionOutcome {
        // Phase 2：ctx.timeout_ms == 0 时保留会话选项默认（策略 60s），不再用适配器默认 15s 覆盖。
        let opts = if ctx.timeout_ms > 0 {
            SearchSessionOptions {
                timeout_ms: Some(ctx.timeout_ms),
                ..options
            }
        } else {
            options
        };
        self.rt.block_on(self.engine.search_session(
            sources,
            query,
            &opts,
            resume,
            &ctx.cancel,
            on_event,
        ))
    }

    /// 书源校验会话（Phase 4）：在现有 runtime 上运行 `check_sources_session`，不新建线程池。
    #[allow(clippy::too_many_arguments)]
    pub fn check_sources_session(
        &self,
        sources: &[BookSource],
        ctx: &SourceRequestContext,
        resume: Option<&SourceCheckResumeState>,
        limits: &SourceCheckSessionLimits,
        on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> SourceCheckOutcome {
        self.rt.block_on(self.engine.check_sources_session(
            sources,
            limits,
            resume,
            &ctx.cancel,
            on_event,
        ))
    }

    pub fn load_detail(
        &self,
        entry: Arc<CompiledSourceEntry>,
        book_url: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, xy_reader_model::SourceFailure> {
        let timeout = Self::timeout_ms(&self.engine, ctx);
        self.rt.block_on(
            self.engine
                .load_detail(entry, book_url, &ctx.cancel, timeout),
        )
    }

    pub fn fetch_chapters(
        &self,
        entry: Arc<CompiledSourceEntry>,
        book_url: &str,
        toc_url: Option<&str>,
        ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, xy_reader_model::SourceFailure> {
        let timeout = Self::timeout_ms(&self.engine, ctx);
        self.rt.block_on(
            self.engine
                .fetch_chapters(entry, book_url, toc_url, &ctx.cancel, timeout),
        )
    }

    pub fn load_content(
        &self,
        entry: Arc<CompiledSourceEntry>,
        book_url: &str,
        chapter_title: &str,
        chapter_url: &str,
        ctx: &SourceRequestContext,
    ) -> Result<ContentOutcome, xy_reader_model::SourceFailure> {
        let timeout = Self::timeout_ms(&self.engine, ctx);
        self.rt.block_on(self.engine.load_content(
            entry,
            book_url,
            chapter_title,
            chapter_url,
            &ctx.cancel,
            timeout,
        ))
    }

    /// 解析发现分类（WIN-005）：真实源发现页入口，复用 pipeline::explore_categories。
    pub fn explore_categories(
        &self,
        entry: Arc<CompiledSourceEntry>,
        ctx: &SourceRequestContext,
    ) -> Result<Vec<crate::ExploreCategory>, xy_reader_model::SourceFailure> {
        let timeout = Self::timeout_ms(&self.engine, ctx);
        self.rt.block_on(
            self.engine
                .explore_categories(entry, 1, &ctx.cancel, timeout),
        )
    }

    pub fn explore_books(
        &self,
        entry: Arc<CompiledSourceEntry>,
        entry_index: usize,
        page: i64,
        ctx: &SourceRequestContext,
    ) -> Result<Vec<xy_reader_model::BookSearchResult>, xy_reader_model::SourceFailure> {
        let timeout = Self::timeout_ms(&self.engine, ctx);
        self.rt.block_on(
            self.engine
                .explore_books(entry, entry_index, page, &ctx.cancel, timeout),
        )
    }

    pub fn invalidate_compilation(&self) {
        self.engine.invalidate_compilation();
    }
}

impl Drop for SyncSource {
    fn drop(&mut self) {
        // 先停调度/阻塞任务，再等 runtime 收尾，避免 Drop 时仍有任务引用端口。
        self.engine.scheduler().request_count("");
        let rt = std::mem::replace(
            &mut self.rt,
            tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("dummy runtime"),
        );
        rt.shutdown_timeout(Duration::from_millis(500));
    }
}
