use crate::library::Bookmark;
use crate::ReadingError;

pub trait BookmarkRepository: Send + Sync {
    fn find_by_anchor(
        &self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> Result<Option<Bookmark>, ReadingError>;

    fn insert_bookmark(&self, bookmark: &Bookmark) -> Result<(), ReadingError>;

    fn delete_bookmark(&self, bookmark_id: &str) -> Result<bool, ReadingError>;

    /// `book_id` 为空时返回全局书签（按最近更新排序）；否则返回该书按章节/偏移排序的书签。
    fn list_bookmarks(&self, book_id: Option<&str>) -> Result<Vec<Bookmark>, ReadingError>;
}
