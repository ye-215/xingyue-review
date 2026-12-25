use crate::search::{BookDetail, ChapterDraft, SearchBooksResult, SourceRequestContext};
use crate::ReadingError;

/// 发现端口（外部网络/切片夹具）：搜索、详情、目录、URL 解析都只走这里。
///
/// 约定：
/// - `source_key` 全链路等于 `BookSource.source_url`；
/// - `detail_key` 是适配器自持的不透明键，Core/UI 不得解析；
/// - `search_books` 固定 `page=1`，部分源失败放在 `SearchBooksResult.failures`，全部源失败也返回 `Ok`；
/// - `timeout_ms == 0` 使用适配器默认预算（旧引擎默认 30s）。
pub trait BookDiscoveryPort: Send + Sync {
    fn search_books(
        &self,
        query: &str,
        ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError>;
    fn load_book_detail(
        &self,
        detail_key: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError>;
    /// 按来源 + 书 URL 取目录；`toc_url` 为 `None` 时由适配器回退 `book_url`。
    fn fetch_chapters(
        &self,
        source_key: &str,
        book_url: &str,
        toc_url: Option<&str>,
        ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, ReadingError>;
    /// 添加 URL：按书籍页 URL 解析详情与目录；无法解析时返回明确错误。
    fn resolve_book_url(
        &self,
        url: &str,
        ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError>;
}
