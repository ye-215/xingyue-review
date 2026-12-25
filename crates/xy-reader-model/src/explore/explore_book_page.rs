use serde::{Deserialize, Serialize};

use super::ExploreBook;

/// 分页书单结果；`page` 从 1 开始，`has_more` 表示存在下一页。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExploreBookPage {
    pub items: Vec<ExploreBook>,
    pub page: u32,
    pub page_size: u32,
    pub has_more: bool,
}
