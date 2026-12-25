use xy_reader_model::{Book, Bookmark, Chapter, LocalBookFile, ReadingProgress};

use crate::DataError;

pub trait BookStore: Send + Sync {
    fn list_books(&self) -> Result<Vec<Book>, DataError>;
    fn get_book(&self, book_id: &str) -> Result<Option<Book>, DataError>;
    fn find_book_by_source_url(
        &self,
        source_key: &str,
        book_url: &str,
    ) -> Result<Option<Book>, DataError>;
    fn upsert_book(&self, book: &Book) -> Result<(), DataError>;
    /// 单事务替换整书内容：书籍元数据、目录、本地文件映射、进度与书签。
    fn replace_book_with_chapters(
        &self,
        book: &Book,
        chapters: &[Chapter],
        progress: Option<&ReadingProgress>,
        bookmarks: &[Bookmark],
        local_file: Option<&LocalBookFile>,
        now_ms: i64,
    ) -> Result<(), DataError>;
    fn set_book_manual_order(
        &self,
        book_id: &str,
        manual_order: i64,
        now_ms: i64,
    ) -> Result<bool, DataError>;
    /// 删除书籍；由数据库外键级联清理目录与进度。
    fn delete_book(&self, book_id: &str) -> Result<bool, DataError>;
    fn set_book_pinned(&self, book_id: &str, pinned: bool) -> Result<bool, DataError>;
    fn set_books_manual_order(&self, ordered_book_ids: &[String]) -> Result<bool, DataError>;
    fn delete_books(&self, book_ids: &[String]) -> Result<usize, DataError>;
}
