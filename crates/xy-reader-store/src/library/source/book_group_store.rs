use xy_reader_model::{Book, BookGroup, BookGroupSummary};

use crate::DataError;

pub trait BookGroupStore: Send + Sync {
    fn list_book_groups(&self) -> Result<Vec<BookGroup>, DataError>;
    fn list_group_summaries(&self) -> Result<Vec<BookGroupSummary>, DataError>;
    fn ensure_book_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, DataError>;
    fn create_book_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, DataError>;
    fn rename_book_group(&self, group_id: &str, name: &str, now_ms: i64)
        -> Result<bool, DataError>;
    fn reorder_book_groups(
        &self,
        ordered_group_ids: &[String],
        now_ms: i64,
    ) -> Result<bool, DataError>;
    fn delete_book_group(&self, group_id: &str) -> Result<bool, DataError>;
    fn move_books_to_group(
        &self,
        book_ids: &[String],
        target_group_id: Option<&str>,
        now_ms: i64,
    ) -> Result<usize, DataError>;
    fn assign_book_to_group(
        &self,
        book_id: &str,
        group_id: &str,
        now_ms: i64,
    ) -> Result<(), DataError>;
    fn list_books_in_group(&self, group_id: &str) -> Result<Vec<Book>, DataError>;
    fn list_default_group_books(&self) -> Result<Vec<Book>, DataError>;
}
