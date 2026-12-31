//! `NativeBookDiscovery`：新源引擎 → `BookDiscoveryPort`（搜索/详情/目录/URL 解析），
//! 行为口径对齐旧 `LegacySourceDiscovery`：仅启用文本书源、真实源失败不回落夹具、`detail_key` 同编码。

use std::collections::HashSet;
use std::sync::Arc;

use xy_reader_app::{
    BookDetail, BookDiscoveryPort, BookSearchResult, BookSource, BookSourceRepository,
    BookSourceType, ChapterDraft, ReadingError, SearchBooksResult, SearchEvent, SearchResumeState,
    SearchSessionLimits, SearchSessionOutcome, SourceErrorKind, SourceFailure,
    SourceRequestContext,
};
use xy_reader_source::{
    decode_detail_key, ensure_text_source, SearchBatchOptions, SourceEngine, SyncSource,
};

const FIXTURE_PREFIX: &str = "fixture://";

fn is_fixture(key: &str) -> bool {
    key.trim().starts_with(FIXTURE_PREFIX)
}

pub struct NativeBookDiscovery {
    sources: Arc<dyn BookSourceRepository>,
    engine: Arc<SourceEngine>,
    sync: Arc<SyncSource>,
}

impl NativeBookDiscovery {
    pub fn new(
        sources: Arc<dyn BookSourceRepository>,
        engine: Arc<SourceEngine>,
        sync: Arc<SyncSource>,
    ) -> Self {
        Self {
            sources,
            engine,
            sync,
        }
    }

    fn list_enabled_text_sources(&self) -> Result<Vec<BookSource>, ReadingError> {
        Ok(self
            .sources
            .list_sources()
            .map_err(|error| ReadingError::Storage(error.to_string()))?
            .into_iter()
            .map(|item| item.source)
            .filter(|source| {
                source.is_enabled
                    && source.source_type == BookSourceType::Text
                    && !is_fixture(&source.source_url)
            })
            .collect())
    }

    fn find_source_by_id(&self, source_id: &str) -> Result<BookSource, ReadingError> {
        let key = source_id.trim();
        let found = self
            .sources
            .list_sources()
            .map_err(|error| ReadingError::Storage(error.to_string()))?
            .into_iter()
            .map(|item| item.source)
            .find(|source| {
                source.is_enabled
                    && !is_fixture(&source.source_url)
                    && (source.id == key || source.source_url == key)
            });
        found.ok_or_else(|| ReadingError::BookNotFound(format!("书源不存在：{key}")))
    }

    fn find_source_by_key(&self, source_key: &str) -> Result<BookSource, ReadingError> {
        let key = source_key.trim();
        self.sources
            .list_sources()
            .map_err(|error| ReadingError::Storage(error.to_string()))?
            .into_iter()
            .map(|item| item.source)
            .find(|source| {
                source.is_enabled && source.source_url == key && !is_fixture(&source.source_url)
            })
            .ok_or_else(|| ReadingError::BookNotFound(format!("书源不存在或已停用：{key}")))
    }

    fn validate_source(source: &BookSource, stage: &str) -> Result<(), SourceFailure> {
        ensure_text_source(source, stage)?;
        let url = source.source_url.trim();
        let name = source.name.trim();
        if url.is_empty() || name.is_empty() {
            return Err(SourceFailure::new(
                SourceErrorKind::Unsupported,
                stage,
                source.source_url.clone(),
                source.name.clone(),
                "书源地址或名称不能为空",
            )
            .with_field(Some(if url.is_empty() {
                "sourceUrl".to_string()
            } else {
                "name".to_string()
            })));
        }
        Ok(())
    }

    fn detail_and_chapters(
        &self,
        source: &BookSource,
        book_url: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        let url = book_url.trim();
        if url.is_empty() {
            return Err(ReadingError::InvalidInput("书籍 URL 不能为空".into()));
        }
        Self::validate_source(source, "detail")
            .map_err(|failure| ReadingError::SourceFailed { failure })?;
        let entry = self.engine.compiled_for(source);
        let mut detail = self
            .sync
            .load_detail(entry, url, ctx)
            .map_err(|failure| ReadingError::SourceFailed { failure })?;
        if detail.source_name.trim().is_empty() && !detail.name.trim().is_empty() {
            detail.source_name = detail.name.clone();
        }
        if detail.source_id.is_none() {
            detail.source_id = Some(source.id.clone());
        }
        Ok(detail)
    }
}

impl NativeBookDiscovery {
    fn search_session_with_options(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        options: xy_reader_source::SearchSessionOptions,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        let sources = self.list_enabled_text_sources()?;
        let fill_name = |items: &mut [BookSearchResult]| {
            for item in items.iter_mut() {
                if item.source_name.trim().is_empty() {
                    item.source_name = sources
                        .iter()
                        .find(|s| s.source_url == item.source_key)
                        .map(|s| s.name.clone())
                        .unwrap_or_default();
                }
            }
        };
        let mut outcome = self.sync.search_session(
            &sources,
            query,
            options,
            ctx,
            resume,
            &|event| match event {
                SearchEvent::Result { mut item } => {
                    fill_name(std::slice::from_mut(&mut item));
                    on_event(SearchEvent::Result { item });
                }
                SearchEvent::Final {
                    mut result,
                    snapshot,
                    resume,
                } => {
                    fill_name(&mut result.items);
                    on_event(SearchEvent::Final {
                        result,
                        snapshot,
                        resume,
                    });
                }
                other => on_event(other),
            },
        );
        fill_name(&mut outcome.result.items);
        Ok(outcome)
    }
}

impl BookDiscoveryPort for NativeBookDiscovery {
    fn search_books(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError> {
        let sources = self.list_enabled_text_sources()?;
        let mut eligible: Vec<BookSource> = Vec::new();
        let mut failures: Vec<SourceFailure> = Vec::new();
        for source in sources {
            match Self::validate_source(&source, "search") {
                Ok(()) => eligible.push(source),
                Err(failure) => failures.push(failure),
            }
        }
        if eligible.is_empty() {
            return Ok(SearchBooksResult {
                items: Vec::new(),
                failures,
            });
        }
        let options = SearchBatchOptions {
            page: 1,
            fallback_keys: Vec::new(),
            explore_fallback: true,
            timeout_ms: Some(if ctx.timeout_ms > 0 {
                ctx.timeout_ms
            } else {
                xy_reader_source::policy::NORMAL_SEARCH_SOURCE_TIMEOUT_MS
            }),
            overall_timeout_ms: None,
        };
        let outcome = self
            .sync
            .search_batch(&eligible, query, options, ctx)
            .map_err(|failure| ReadingError::SourceFailed { failure })?;
        let mut items: Vec<BookSearchResult> = outcome.items;
        // 保持失败列表按输入源顺序（引擎已按输入顺序返回），并追加校验阶段失败。
        failures.extend(outcome.failures);
        for item in &mut items {
            if item.source_name.trim().is_empty() {
                item.source_name = eligible
                    .iter()
                    .find(|s| s.source_url == item.source_key)
                    .map(|s| s.name.clone())
                    .unwrap_or_default();
            }
        }
        Ok(SearchBooksResult { items, failures })
    }

    fn search_books_session(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        let options = xy_reader_source::SearchSessionOptions {
            timeout_ms: (ctx.timeout_ms > 0).then_some(ctx.timeout_ms),
            ..Default::default()
        };
        self.search_session_with_options(query, ctx, resume, options, on_event)
    }

    fn search_books_session_with_limits(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        limits: &SearchSessionLimits,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        let options = xy_reader_source::SearchSessionOptions {
            timeout_ms: limits
                .timeout_ms
                .filter(|ms| *ms > 0)
                .or((ctx.timeout_ms > 0).then_some(ctx.timeout_ms)),
            soft_deadline_ms: limits.soft_deadline_ms.filter(|ms| *ms > 0),
            round: limits.round,
            deferred_source_keys: limits.deferred_source_keys.clone(),
            round2_scanned: limits.round2_scanned,
            round2_total: limits.round2_total,
            ..Default::default()
        };
        self.search_session_with_options(query, ctx, resume, options, on_event)
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        let (source_id, book_url) = decode_detail_key(detail_key)
            .ok_or_else(|| ReadingError::InvalidInput("detail_key 无效".into()))?;
        let source = self.find_source_by_id(&source_id)?;
        self.detail_and_chapters(&source, &book_url, ctx)
    }

    fn fetch_chapters(
        &self,
        source_key: &str,
        book_url: &str,
        toc_url: Option<&str>,
        ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, ReadingError> {
        if book_url.trim().is_empty() {
            return Err(ReadingError::InvalidInput("书籍 URL 不能为空".into()));
        }
        let source = self.find_source_by_key(source_key)?;
        Self::validate_source(&source, "toc")
            .map_err(|failure| ReadingError::SourceFailed { failure })?;
        let entry = self.engine.compiled_for(&source);
        self.sync
            .fetch_chapters(entry, book_url.trim(), toc_url, ctx)
            .map_err(|failure| ReadingError::SourceFailed { failure })
    }

    fn resolve_book_url(
        &self,
        url: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        let target = url.trim();
        if target.is_empty() {
            return Err(ReadingError::InvalidInput("书籍 URL 不能为空".into()));
        }
        let sources = self.list_enabled_text_sources()?;
        if sources.is_empty() {
            return Err(ReadingError::BookNotFound("没有可用的文本书源".into()));
        }
        let mut ordered: Vec<BookSource> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut invalid_ids: HashSet<String> = HashSet::new();
        let mut pattern_failures: Vec<SourceFailure> = Vec::new();
        for source in &sources {
            let pattern = source.book_url_pattern.trim();
            if pattern.is_empty() {
                continue;
            }
            match regex::Regex::new(pattern) {
                Ok(regex) => {
                    if regex.is_match(target) && seen.insert(source.id.clone()) {
                        ordered.push(source.clone());
                    }
                }
                Err(error) => {
                    invalid_ids.insert(source.id.clone());
                    pattern_failures.push(
                        SourceFailure::new(
                            SourceErrorKind::Rule,
                            "resolve",
                            &source.source_url,
                            &source.name,
                            format!("bookUrlPattern 正则无效：{error}"),
                        )
                        .with_field(Some("bookUrlPattern".to_string()))
                        .with_rule(Some(pattern.to_string()))
                        .with_retryable(false)
                        .with_timed_out(false),
                    );
                }
            }
        }
        for source in &sources {
            if invalid_ids.contains(&source.id) {
                continue;
            }
            if seen.insert(source.id.clone()) {
                ordered.push(source.clone());
            }
        }
        let mut last_failure: Option<SourceFailure> = None;
        for source in ordered {
            match self.detail_and_chapters(&source, target, ctx) {
                Ok(detail) => return Ok(detail),
                Err(ReadingError::SourceFailed { failure }) => last_failure = Some(failure),
                Err(other) => {
                    last_failure = Some(SourceFailure::new(
                        SourceErrorKind::Platform,
                        "resolve",
                        &source.source_url,
                        &source.name,
                        other.to_string(),
                    ));
                }
            }
        }
        if let Some(failure) = last_failure {
            return Err(ReadingError::SourceFailed { failure });
        }
        Err(ReadingError::SourceFailed {
            failure: pattern_failures.into_iter().next().unwrap_or_else(|| {
                SourceFailure::new(
                    SourceErrorKind::Rule,
                    "resolve",
                    "",
                    "",
                    "没有可匹配该 URL 的书源",
                )
            }),
        })
    }
}
