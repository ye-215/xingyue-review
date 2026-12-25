use xy_reader_model::{Book, Chapter};

use crate::reader::source::ChapterSourceAdapter;
use crate::DataError;

/// 按 `Book.source_key` 路由正文适配器：本地书走本地文件，其余走在线/夹具源。
pub struct RoutingChapterSourceAdapter {
    source_key: String,
    primary: std::sync::Arc<dyn ChapterSourceAdapter>,
    fallback: std::sync::Arc<dyn ChapterSourceAdapter>,
}

impl RoutingChapterSourceAdapter {
    pub fn new(
        source_key: impl Into<String>,
        primary: std::sync::Arc<dyn ChapterSourceAdapter>,
        fallback: std::sync::Arc<dyn ChapterSourceAdapter>,
    ) -> Self {
        Self {
            source_key: source_key.into(),
            primary,
            fallback,
        }
    }
}

impl ChapterSourceAdapter for RoutingChapterSourceAdapter {
    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError> {
        if book.source_key == self.source_key {
            self.primary.fetch_text(book, chapter)
        } else {
            self.fallback.fetch_text(book, chapter)
        }
    }
}
