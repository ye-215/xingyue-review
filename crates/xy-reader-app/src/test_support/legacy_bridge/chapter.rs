//! 旧 `xy_source::SourceEngine::content` → 新基线 `ChapterSourceAdapter` 的适配器（P2b 起启用 JS）。

use std::sync::Arc;

use xy_net::HttpClient;
use xy_reader_model::{Book, BookSource, BookSourceRepository, Chapter, SourceRequestContext};
use xy_reader_store::{ChapterSourceAdapter, DataError};
use xy_source::SourceEngine;

use super::errors::{
    call_with_timeout, cancelled_failure, timeout_failure, to_data_error, CallFailure,
    DEFAULT_TIMEOUT_MS,
};
use super::mapping::{ensure_text_source, is_fixture_key, to_legacy_source};
use super::production_engine;

/// 在线正文适配器：按 `Book.source_key` 解析启用的文本书源并调用旧引擎正文链。
pub struct LegacyChapterSource {
    sources: Arc<dyn BookSourceRepository>,
    engine: Arc<SourceEngine>,
    default_timeout_ms: u64,
}

impl LegacyChapterSource {
    /// 生产构造：默认 `HttpClient` + `QuickJsEvaluator`（P2b 起支持 `@js:`）。
    pub fn with_default_http(sources: Arc<dyn BookSourceRepository>) -> Result<Self, DataError> {
        let http = HttpClient::new()
            .map_err(|error| DataError::Source(format!("初始化 HTTP 客户端失败：{error}")))?;
        Ok(Self::with_engine(
            sources,
            production_engine(http),
            DEFAULT_TIMEOUT_MS,
        ))
    }

    pub(crate) fn with_engine(
        sources: Arc<dyn BookSourceRepository>,
        engine: SourceEngine,
        default_timeout_ms: u64,
    ) -> Self {
        Self {
            sources,
            engine: Arc::new(engine),
            default_timeout_ms: if default_timeout_ms == 0 {
                DEFAULT_TIMEOUT_MS
            } else {
                default_timeout_ms
            },
        }
    }

    fn find_enabled_source(&self, source_key: &str) -> Result<BookSource, DataError> {
        let key = source_key.trim();
        self.sources
            .list_sources()
            .map_err(|error| DataError::Storage(error.to_string()))?
            .into_iter()
            .map(|item| item.source)
            .find(|source| source.is_enabled && source.source_url == key)
            .ok_or_else(|| DataError::Source(format!("书源不存在或已停用：{key}")))
    }
}

impl ChapterSourceAdapter for LegacyChapterSource {
    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError> {
        if is_fixture_key(&book.source_key) {
            return Err(DataError::Invalid("夹具书源不应交由在线适配器处理".into()));
        }
        let source = self.find_enabled_source(&book.source_key)?;
        ensure_text_source(&source, "content").map_err(DataError::SourceFailure)?;
        let legacy = to_legacy_source(&source).map_err(DataError::SourceFailure)?;

        let engine = self.engine.clone();
        let book_url = book.book_url.clone();
        let chapter_url = chapter.url.clone();
        let chapter_title = chapter.title.clone();
        // 章节 URL 可能带 `,{options}`（目录阶段保留），旧引擎 `content()` 内部拆分并透传。
        let ctx = SourceRequestContext::default();
        let outcome = call_with_timeout(&ctx, self.default_timeout_ms, move |cancel| {
            engine.content(
                &legacy,
                &book_url,
                &chapter_url,
                &chapter_title,
                None,
                cancel,
            )
        })
        .map_err(|failure| match failure {
            CallFailure::Cancelled => DataError::SourceFailure(cancelled_failure(
                "content",
                &source.source_url,
                &source.name,
            )),
            CallFailure::Timeout { timeout_ms } => DataError::SourceFailure(timeout_failure(
                "content",
                &source.source_url,
                &source.name,
                timeout_ms,
            )),
            CallFailure::Xy(error) => {
                to_data_error(error, &source.source_url, &source.name, "content")
            }
        })?;
        Ok(outcome.content)
    }
}
