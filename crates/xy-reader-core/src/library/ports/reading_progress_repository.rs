use crate::library::{ReadingProgress, SaveProgressOutcome};
use crate::ReadingError;

pub trait ReadingProgressRepository: Send + Sync {
    fn get_progress(&self, book_id: &str) -> Result<Option<ReadingProgress>, ReadingError>;
    fn save_progress(
        &self,
        progress: &ReadingProgress,
    ) -> Result<SaveProgressOutcome, ReadingError>;
}
