use std::sync::Arc;

use xy_reader_model::{
    ReadingError, ReadingProgress, ReadingProgressRepository, SaveProgressOutcome,
};

use crate::library::source::ReadingProgressStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

pub struct DefaultReadingProgressRepository {
    store: Arc<dyn ReadingProgressStore>,
}

impl DefaultReadingProgressRepository {
    pub fn new(store: Arc<dyn ReadingProgressStore>) -> Self {
        Self { store }
    }
}

impl ReadingProgressRepository for DefaultReadingProgressRepository {
    fn get_progress(&self, book_id: &str) -> Result<Option<ReadingProgress>, ReadingError> {
        self.store.get_progress(book_id).map_err(map_err)
    }

    fn save_progress(
        &self,
        progress: &ReadingProgress,
    ) -> Result<SaveProgressOutcome, ReadingError> {
        self.store.save_progress_if_newer(progress).map_err(map_err)
    }
}
