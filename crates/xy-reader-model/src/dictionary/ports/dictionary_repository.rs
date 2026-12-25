use crate::{DictionaryLookupResult, ReadingError};

/// 词典查词端口：由 Data 层按启用规则顺序匹配并归并三态/失败。
pub trait DictionaryRepository: Send + Sync {
    fn lookup(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError>;
}
