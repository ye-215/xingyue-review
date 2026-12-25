use xy_reader_model::{ReadingProgress, SaveProgressOutcome};

use crate::DataError;

pub trait ReadingProgressStore: Send + Sync {
    fn get_progress(&self, book_id: &str) -> Result<Option<ReadingProgress>, DataError>;
    /// 仅当新进度时间戳不早于旧值时写入；旧时间戳返回 `IgnoredStale`。
    fn save_progress_if_newer(
        &self,
        progress: &ReadingProgress,
    ) -> Result<SaveProgressOutcome, DataError>;
}
