use crate::search::SourceCancel;
use crate::{DictionaryLookupResult, ReadingError};

/// 词典查词端口：由 Data 层按启用规则顺序匹配并归并三态/失败。
pub trait DictionaryRepository: Send + Sync {
    fn lookup(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError>;

    /// 可取消查词（GAP-078）：默认实现委托 `lookup` 保持既有夹具兼容；
    /// 真实仓储/执行器应检查 `cancel` 并在网络请求中传递。
    fn lookup_with_cancel(
        &self,
        query: &str,
        cancel: &SourceCancel,
    ) -> Result<DictionaryLookupResult, ReadingError> {
        let _ = cancel;
        self.lookup(query)
    }
}
