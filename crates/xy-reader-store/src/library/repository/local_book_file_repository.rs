use std::sync::Arc;

use xy_reader_model::{LocalBookFile, LocalBookFileRepository, ReadingError};

use crate::library::source::LocalBookStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

pub struct DefaultLocalBookFileRepository {
    store: Arc<dyn LocalBookStore>,
}

impl DefaultLocalBookFileRepository {
    pub fn new(store: Arc<dyn LocalBookStore>) -> Self {
        Self { store }
    }
}

impl LocalBookFileRepository for DefaultLocalBookFileRepository {
    fn save_local_file(&self, file: &LocalBookFile, now_ms: i64) -> Result<(), ReadingError> {
        self.store
            .save_local_book_file(file, now_ms)
            .map_err(map_err)
    }

    fn find_local_file(&self, book_id: &str) -> Result<Option<LocalBookFile>, ReadingError> {
        self.store.get_local_book_file(book_id).map_err(map_err)
    }
}
