use xy_reader_model::LocalBookFile;

use crate::DataError;

pub trait LocalBookStore: Send + Sync {
    fn save_local_book_file(&self, file: &LocalBookFile, now_ms: i64) -> Result<(), DataError>;
    fn get_local_book_file(&self, book_id: &str) -> Result<Option<LocalBookFile>, DataError>;
}
