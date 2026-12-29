//! `NativeChapterSource`：新源引擎 → `ChapterSourceAdapter`，按 `Book.source_key` 解析启用文本书源并抓正文。

use std::sync::Arc;

use xy_reader_app::{
    Book, BookSourceRepository, Chapter, FetchedChapterContent, SourceRequestContext,
};
use xy_reader_source::{ensure_text_source, SourceEngine, SyncSource};
use xy_reader_store::{ChapterSourceAdapter, DataError};

const FIXTURE_PREFIX: &str = "fixture://";

pub struct NativeChapterSource {
    sources: Arc<dyn BookSourceRepository>,
    engine: Arc<SourceEngine>,
    sync: Arc<SyncSource>,
}

impl NativeChapterSource {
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

    fn find_enabled_source(
        &self,
        source_key: &str,
    ) -> Result<xy_reader_app::BookSource, DataError> {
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

impl NativeChapterSource {
    fn load(
        &self,
        book: &Book,
        chapter: &Chapter,
    ) -> Result<xy_reader_source::ContentOutcome, DataError> {
        if book.source_key.trim().starts_with(FIXTURE_PREFIX) {
            return Err(DataError::Invalid("夹具书源不应交由在线适配器处理".into()));
        }
        let source = self.find_enabled_source(&book.source_key)?;
        ensure_text_source(&source, "content").map_err(DataError::SourceFailure)?;
        let entry = self.engine.compiled_for(&source);
        let ctx = SourceRequestContext::default();
        self.sync
            .load_content(entry, &book.book_url, &chapter.title, &chapter.url, &ctx)
            .map_err(DataError::SourceFailure)
    }
}

impl ChapterSourceAdapter for NativeChapterSource {
    fn fetch_content(
        &self,
        book: &Book,
        chapter: &Chapter,
    ) -> Result<FetchedChapterContent, DataError> {
        let outcome = self.load(book, chapter)?;
        Ok(FetchedChapterContent {
            text: outcome.content,
            images: outcome.images,
            diagnostics: outcome.diagnostics,
        })
    }

    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError> {
        Ok(self.load(book, chapter)?.content)
    }
}
