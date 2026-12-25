use crate::library::{Book, BookSummary, Bookmark, Chapter, LocalBookFile, ReadingProgress};
use crate::ReadingError;

pub trait BookRepository: Send + Sync {
    fn list_bookshelf(&self) -> Result<Vec<BookSummary>, ReadingError>;
    fn get_book(&self, book_id: &str) -> Result<Option<Book>, ReadingError>;
    fn find_by_source_url(
        &self,
        source_key: &str,
        book_url: &str,
    ) -> Result<Option<Book>, ReadingError>;
    fn upsert_book(&self, book: &Book) -> Result<(), ReadingError>;
    /// 单事务替换整书内容：更新书籍元数据、替换目录，并按需写入本地文件映射、
    /// 重定位后的阅读进度与书签。`book_id` 保持不变。
    fn replace_book_with_chapters(
        &self,
        book: &Book,
        chapters: &[Chapter],
        progress: Option<&ReadingProgress>,
        bookmarks: &[Bookmark],
        local_file: Option<&LocalBookFile>,
        now_ms: i64,
    ) -> Result<(), ReadingError>;
    /// 兼容/测试入口：直接写 manual_order；置顶业务改用 `set_book_pinned`。
    fn set_book_manual_order(
        &self,
        book_id: &str,
        manual_order: i64,
        now_ms: i64,
    ) -> Result<bool, ReadingError>;
    /// 新置顶语义：pinned=true 单事务写 `max(BOOK_PIN_BASE, max+1)`；false 写 0；不改 updated_at。
    fn set_book_pinned(&self, book_id: &str, pinned: bool) -> Result<bool, ReadingError>;
    /// 单事务按顺序写普通手动排序 `BOOK_PIN_BASE-1-index`；不更新 updated_at。
    fn set_books_manual_order(&self, ordered_book_ids: &[String]) -> Result<bool, ReadingError>;
    /// 从书架删除书籍；外键级联清理目录、进度、书签与分组成员。
    fn delete_book(&self, book_id: &str) -> Result<bool, ReadingError>;
    fn delete_books(&self, book_ids: &[String]) -> Result<usize, ReadingError>;
}
