//! OBS-036：发现书单追加去重辅助（按 detail_key），控制 ExploreFeature 旧文件行数。
use std::collections::HashSet;

use crate::ExploreBook;

pub(super) fn append_unique_books(
    existing: Vec<ExploreBook>,
    incoming: Vec<ExploreBook>,
) -> Vec<ExploreBook> {
    let mut items = existing;
    let mut seen: HashSet<String> = items.iter().map(|book| book.detail_key.clone()).collect();
    for book in incoming {
        if seen.insert(book.detail_key.clone()) {
            items.push(book);
        }
    }
    items
}
