use crate::cache::{CacheClearResult, CacheKind, CacheOverview};
use crate::ReadingError;

/// 内容缓存统计与清理入口；只操作 `content_cache_entries` 与缓存 Blob，不触碰用户表或 `cache_entries`。
pub trait CacheRepository: Send + Sync {
    fn overview(&self) -> Result<CacheOverview, ReadingError>;

    /// `None` 清全部；`Some(Other)` 不支持单独清理，返回 `InvalidInput`。
    fn clear(&self, kind: Option<CacheKind>) -> Result<CacheClearResult, ReadingError>;

    /// 按章节缓存键查询 `book_id + chapter_id` 是否仍存在（GAP-068 阅读缓存浮层状态）。
    fn chapter_cached(&self, book_id: &str, chapter_id: &str) -> Result<bool, ReadingError>;

    /// 清理指定书籍的全部内容缓存（blob 与索引行）；删除书籍时级联调用。
    fn clear_book(&self, book_id: &str) -> Result<u64, ReadingError>;
}
