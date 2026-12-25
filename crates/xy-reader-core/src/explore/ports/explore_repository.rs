use crate::explore::{ExploreBookPage, ExploreCategory, ExploreEntry};
use crate::ReadingError;

/// 发现读端口：只返回可用源，分类/书单可走可过期的派生缓存。
pub trait ExploreRepository: Send + Sync {
    fn list_entries(&self) -> Result<Vec<ExploreEntry>, ReadingError>;
    fn load_categories(
        &self,
        source_id: &str,
        force_refresh: bool,
    ) -> Result<Vec<ExploreCategory>, ReadingError>;
    fn load_books(
        &self,
        source_id: &str,
        category_key: &str,
        page: u32,
        page_size: u32,
        force_refresh: bool,
    ) -> Result<ExploreBookPage, ReadingError>;
}
