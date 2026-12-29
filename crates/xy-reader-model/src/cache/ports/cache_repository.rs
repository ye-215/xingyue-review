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

    /// 按同书逻辑章节序号查询 v3 缓存（包含同书旧源回退）；不支持时默认 false。
    fn chapter_cached_by_index(
        &self,
        _book_id: &str,
        _chapter_index: i64,
    ) -> Result<bool, ReadingError> {
        Ok(false)
    }

    /// 仅清理指定书籍当前书源中逻辑章节序号不在 `keep_chapter_indices` 内的 v3 缓存；
    /// 其他 `source_key` 的旧源缓存不受影响。
    fn clear_book_source_stale(
        &self,
        _book_id: &str,
        _source_key: &str,
        _keep_chapter_indices: &[i64],
    ) -> Result<u64, ReadingError> {
        Ok(0)
    }

    /// 登记远程封面等图片缓存（CHAIN-02）：只写元数据行，文件由调用方原子落盘；
    /// 清理 `CacheKind::Image` 时与 blob 一起删除，纳入缓存统计。
    fn record_image_cache(
        &self,
        cache_key: &str,
        relative_path: &str,
        byte_size: u64,
        now_ms: i64,
    ) -> Result<(), ReadingError>;
}
