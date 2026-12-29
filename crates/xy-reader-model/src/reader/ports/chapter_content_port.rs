use crate::library::{Book, Chapter, ChapterContent};
use crate::ReadingError;

pub trait ChapterContentPort: Send + Sync {
    fn load_content(&self, book: &Book, chapter: &Chapter) -> Result<ChapterContent, ReadingError>;

    /// 强制刷新：绕过正文缓存重新抓取，成功后覆盖当前源缓存（XY-PLAN-025 §4.3）。
    fn load_content_force(
        &self,
        book: &Book,
        chapter: &Chapter,
    ) -> Result<ChapterContent, ReadingError> {
        self.load_content(book, chapter)
    }
}
