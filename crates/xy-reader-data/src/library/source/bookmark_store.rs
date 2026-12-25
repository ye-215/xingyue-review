use xy_reader_model::library::Bookmark;

use crate::DataError;

pub trait BookmarkStore: Send + Sync {
    fn find_bookmark_by_anchor(
        &self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> Result<Option<Bookmark>, DataError>;

    fn insert_bookmark(&self, bookmark: &Bookmark) -> Result<(), DataError>;

    fn delete_bookmark(&self, bookmark_id: &str) -> Result<bool, DataError>;

    fn list_bookmarks(&self, book_id: Option<&str>) -> Result<Vec<Bookmark>, DataError>;
}
