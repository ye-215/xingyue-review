use xy_reader_model::{BookSource, ExploreBookPage, ExploreCategory};

use crate::DataError;

/// 发现源能力端口：从书源配置加载分类与分类书单；真实网络/规则实现可替换本端口。
pub trait ExploreSourcePort: Send + Sync {
    fn fetch_categories(&self, source: &BookSource) -> Result<Vec<ExploreCategory>, DataError>;
    fn fetch_books(
        &self,
        source: &BookSource,
        category_key: &str,
        page: u32,
        page_size: u32,
    ) -> Result<ExploreBookPage, DataError>;
}
