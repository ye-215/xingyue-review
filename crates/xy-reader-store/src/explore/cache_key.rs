use xy_reader_model::BookSource;

/// GAP-062：缓存键带书源更新时间与 explore 入口指纹；书源更新/导入后自动切键失效。
pub(super) fn category_cache_key(source: &BookSource) -> String {
    format!(
        "explore:categories:{}:{}:{}",
        source.id,
        source.updated_at,
        source.explore_url.trim().len()
    )
}

pub(super) fn books_cache_key(
    source: &BookSource,
    category_key: &str,
    page: u32,
    page_size: u32,
) -> String {
    format!(
        "{}:books:{category_key}:{page}:{page_size}",
        category_cache_key(source)
    )
}
