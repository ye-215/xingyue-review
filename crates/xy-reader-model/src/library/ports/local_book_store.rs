use crate::error::DataError;
use crate::library::LocalBookFile;

/// 本地书文件读写端口（M5-4 由 store 上移 model，使 `xy-reader-local` 仅依赖 model）。
pub trait LocalBookStore: Send + Sync {
    fn save_local_book_file(&self, file: &LocalBookFile, now_ms: i64) -> Result<(), DataError>;
    fn get_local_book_file(&self, book_id: &str) -> Result<Option<LocalBookFile>, DataError>;
}
