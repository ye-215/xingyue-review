use crate::library::LocalBookFile;
use crate::ReadingError;

pub trait LocalBookFileRepository: Send + Sync {
    fn save_local_file(&self, file: &LocalBookFile, now_ms: i64) -> Result<(), ReadingError>;
    fn find_local_file(&self, book_id: &str) -> Result<Option<LocalBookFile>, ReadingError>;
}
