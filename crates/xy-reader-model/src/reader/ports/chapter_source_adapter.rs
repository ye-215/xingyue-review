use crate::error::DataError;
use crate::library::{Book, Chapter, FetchedChapterContent};

/// 正文来源适配器：本地书、在线书源或测试夹具都实现此端口。
pub trait ChapterSourceAdapter: Send + Sync {
    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError>;

    /// 兼容旧适配器的默认实现：仅返回正文，不含图片引用。
    fn fetch_content(
        &self,
        book: &Book,
        chapter: &Chapter,
    ) -> Result<FetchedChapterContent, DataError> {
        self.fetch_text(book, chapter)
            .map(|text| FetchedChapterContent {
                text,
                ..Default::default()
            })
    }
}
