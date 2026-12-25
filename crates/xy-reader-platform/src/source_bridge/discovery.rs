//! 旧 `xy_source::SourceEngine` → 新基线 `BookDiscoveryPort` 的适配器（P2b 起启用 JS）。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use xy_domain::CancelToken;
use xy_net::HttpClient;
use xy_reader_model::{
    BookDetail, BookDiscoveryPort, BookSearchResult, BookSource, BookSourceRepository,
    BookSourceType, ChapterDraft, ReadingError, SearchBooksResult, SourceErrorKind, SourceFailure,
    SourceRequestContext,
};
use xy_source::{SearchBatchOptions, SourceEngine, TocOutcome, DEFAULT_SEARCH_CONCURRENCY};

use super::production_engine;

use super::errors::{
    call_with_timeout, cancelled_failure, effective_timeout_ms, legacy_cancel, map_xy_error,
    timeout_failure, to_reading_error, CallFailure, DEFAULT_TIMEOUT_MS,
};
use super::mapping::{
    chapter_url_with_options, decode_detail_key, encode_detail_key, ensure_text_source,
    is_fixture_key, to_legacy_source,
};

/// 真实在线源发现适配器：聚合启用文本书源，复用旧引擎搜索/详情/目录主链。
pub struct LegacySourceDiscovery {
    sources: Arc<dyn BookSourceRepository>,
    engine: Arc<SourceEngine>,
    max_concurrency: usize,
    default_timeout_ms: u64,
}

impl LegacySourceDiscovery {
    /// 生产构造：默认 `HttpClient` + `QuickJsEvaluator`（P2b 起支持 `@js:`）。
    pub fn with_default_http(sources: Arc<dyn BookSourceRepository>) -> Result<Self, ReadingError> {
        let http = HttpClient::new()
            .map_err(|error| ReadingError::Storage(format!("初始化 HTTP 客户端失败：{error}")))?;
        Ok(Self::with_engine(
            sources,
            production_engine(http),
            DEFAULT_SEARCH_CONCURRENCY,
            DEFAULT_TIMEOUT_MS,
        ))
    }

    pub(crate) fn with_engine(
        sources: Arc<dyn BookSourceRepository>,
        engine: SourceEngine,
        max_concurrency: usize,
        default_timeout_ms: u64,
    ) -> Self {
        Self {
            sources,
            engine: Arc::new(engine),
            max_concurrency: max_concurrency.max(1),
            default_timeout_ms: if default_timeout_ms == 0 {
                DEFAULT_TIMEOUT_MS
            } else {
                default_timeout_ms
            },
        }
    }

    fn list_enabled_text_sources(&self) -> Result<Vec<BookSource>, ReadingError> {
        Ok(self
            .sources
            .list_sources()?
            .into_iter()
            .map(|item| item.source)
            .filter(|source| {
                source.is_enabled
                    && source.source_type == BookSourceType::Text
                    && !is_fixture_key(&source.source_url)
            })
            .collect())
    }

    fn find_enabled_source_by_id(&self, source_id: &str) -> Result<BookSource, ReadingError> {
        let source = self
            .sources
            .get_source(source_id)?
            .ok_or_else(|| ReadingError::BookNotFound(format!("书源不存在：{source_id}")))?;
        if !source.is_enabled {
            return Err(ReadingError::InvalidInput("书源已停用".into()));
        }
        if is_fixture_key(&source.source_url) {
            return Err(ReadingError::InvalidInput(
                "夹具书源请由 Host 夹具路由处理".into(),
            ));
        }
        Ok(source)
    }

    fn find_enabled_source_by_key(&self, source_key: &str) -> Result<BookSource, ReadingError> {
        let key = source_key.trim();
        self.sources
            .list_sources()?
            .into_iter()
            .map(|item| item.source)
            .find(|source| {
                source.is_enabled && source.source_url == key && !is_fixture_key(&source.source_url)
            })
            .ok_or_else(|| ReadingError::BookNotFound(format!("书源不存在或已停用：{key}")))
    }

    fn prepare_source(
        &self,
        source: &BookSource,
        stage: &str,
    ) -> Result<xy_domain::BookSource, ReadingError> {
        ensure_text_source(source, stage)
            .map_err(|failure| ReadingError::SourceFailed { failure })?;
        to_legacy_source(source).map_err(|failure| ReadingError::SourceFailed { failure })
    }

    fn call<T, F>(
        &self,
        source: &BookSource,
        stage: &str,
        ctx: &SourceRequestContext,
        task: F,
    ) -> Result<T, ReadingError>
    where
        T: Send + 'static,
        F: FnOnce(CancelToken) -> Result<T, xy_domain::XyError> + Send + 'static,
    {
        match call_with_timeout(ctx, self.default_timeout_ms, task) {
            Ok(value) => Ok(value),
            Err(CallFailure::Cancelled) => Err(ReadingError::SourceFailed {
                failure: cancelled_failure(stage, &source.source_url, &source.name),
            }),
            Err(CallFailure::Timeout { timeout_ms }) => Err(ReadingError::SourceFailed {
                failure: timeout_failure(stage, &source.source_url, &source.name, timeout_ms),
            }),
            Err(CallFailure::Xy(error)) => Err(to_reading_error(
                error,
                &source.source_url,
                &source.name,
                stage,
            )),
        }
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
        let legacy = self.prepare_source(source, "detail")?;

        let engine = self.engine.clone();
        let legacy_detail = legacy.clone();
        let requested_url = url.to_string();
        let detail = self.call(source, "detail", ctx, move |cancel| {
            engine.detail(&legacy_detail, &requested_url, cancel)
        })?;

        let resolved_book_url = detail.book.book_url.clone();
        let requested_toc_url = detail.toc_url.clone();
        let engine = self.engine.clone();
        let legacy_toc = legacy.clone();
        let toc = self.call(source, "toc", ctx, move |cancel| {
            engine.toc(
                &legacy_toc,
                &resolved_book_url,
                Some(&requested_toc_url),
                cancel,
            )
        })?;

        let toc_url = toc.toc_url.clone();
        let chapters = chapters_from_toc(toc);
        let source_name = if source.name.trim().is_empty() {
            detail.book.name.clone()
        } else {
            source.name.clone()
        };
        Ok(BookDetail {
            detail_key: encode_detail_key(&source.id, &detail.book.book_url),
            source_id: Some(source.id.clone()),
            source_key: source.source_url.clone(),
            source_name,
            book_url: detail.book.book_url,
            toc_url,
            name: detail.book.name,
            author: detail.book.author,
            book_type: "text".to_string(),
            cover_url: detail.cover_url,
            intro: detail.book.intro,
            chapters,
        })
    }
}

fn chapters_from_toc(toc: TocOutcome) -> Vec<ChapterDraft> {
    toc.chapters
        .into_iter()
        .enumerate()
        .map(|(index, chapter)| {
            let options = toc.chapter_options.get(index);
            ChapterDraft {
                url: chapter_url_with_options(&chapter.url, options),
                title: chapter.title,
                is_volume: chapter.is_volume,
            }
        })
        .collect()
}

impl BookDiscoveryPort for LegacySourceDiscovery {
    fn search_books(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError> {
        let sources = self.list_enabled_text_sources()?;
        if sources.is_empty() {
            return Ok(SearchBooksResult::default());
        }

        let mut source_info: HashMap<String, (String, String)> = HashMap::new();
        let mut legacy_sources = Vec::new();
        let mut failures: Vec<SourceFailure> = Vec::new();
        for source in &sources {
            if let Err(failure) = ensure_text_source(source, "search") {
                failures.push(failure);
                continue;
            }
            match to_legacy_source(source) {
                Ok(legacy) => {
                    let id = if source.id.trim().is_empty() {
                        source.source_url.clone()
                    } else {
                        source.id.clone()
                    };
                    source_info.insert(source.source_url.clone(), (id, source.name.clone()));
                    legacy_sources.push(legacy);
                }
                Err(failure) => failures.push(failure),
            }
        }
        if legacy_sources.is_empty() {
            return Ok(SearchBooksResult {
                items: Vec::new(),
                failures,
            });
        }

        let timeout_ms = effective_timeout_ms(ctx.timeout_ms, self.default_timeout_ms);
        let options = SearchBatchOptions {
            max_concurrency: self.max_concurrency,
            per_source_timeout: Duration::from_millis(timeout_ms),
            fallback_keys: Vec::new(),
            explore_fallback: true,
        };
        let cancel = legacy_cancel(ctx);
        let outcome = match self
            .engine
            .search_batch(&legacy_sources, query, 1, &options, cancel)
        {
            Ok(outcome) => outcome,
            Err(xy_domain::XyError::Cancelled) => {
                return Err(ReadingError::SourceFailed {
                    failure: cancelled_failure("search", "", ""),
                })
            }
            Err(error) => return Err(to_reading_error(error, "", "", "search")),
        };

        let mut items = Vec::with_capacity(outcome.items.len());
        for item in outcome.items {
            let (source_id, source_name) = source_info
                .get(&item.source_key)
                .cloned()
                .unwrap_or_else(|| (item.source_key.clone(), String::new()));
            items.push(BookSearchResult {
                detail_key: encode_detail_key(&source_id, &item.book_url),
                source_key: item.source_key,
                name: item.name,
                author: item.author,
                source_name,
                book_type: "text".to_string(),
                cover_url: None,
                intro: item.intro,
            });
        }
        for report in &outcome.sources {
            if report.ok {
                continue;
            }
            let failure = match &report.error {
                Some(error) => map_xy_error(
                    error,
                    &report.source_url,
                    &report.source_name,
                    "search",
                    report.timed_out,
                ),
                None => SourceFailure::new(
                    SourceErrorKind::Platform,
                    "search",
                    &report.source_url,
                    &report.source_name,
                    "搜索未返回错误详情",
                )
                .with_timed_out(report.timed_out),
            };
            // 时间字段只取成功/失败计数之外的诊断：不覆盖带 stage/field 的错误映射。
            failures.push(failure);
        }
        Ok(SearchBooksResult { items, failures })
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        let (source_id, book_url) = decode_detail_key(detail_key)
            .ok_or_else(|| ReadingError::InvalidInput("detail_key 无效".into()))?;
        let source = self.find_enabled_source_by_id(&source_id)?;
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
        let source = self.find_enabled_source_by_key(source_key)?;
        let legacy = self.prepare_source(&source, "toc")?;
        let engine = self.engine.clone();
        let source_legacy = legacy.clone();
        let book_url_owned = book_url.trim().to_string();
        let toc_url_owned = toc_url
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let toc = self.call(&source, "toc", ctx, move |cancel| {
            engine.toc(
                &source_legacy,
                &book_url_owned,
                toc_url_owned.as_deref(),
                cancel,
            )
        })?;
        Ok(chapters_from_toc(toc))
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
                    // 非法 bookUrlPattern 视为该源配置错误：记录 Rule 失败并跳过该源。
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
