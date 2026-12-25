use crate::source::BookSourceImportBatch;
use crate::ReadingError;

pub trait BookSourceImportPort: Send + Sync {
    fn parse_legado_json(&self, json: &str) -> Result<BookSourceImportBatch, ReadingError>;
}
