//! 搜索投影辅助（XY-PLAN-035 P0）：结果条目转换、筛选索引与分组映射签名缓存。

use std::hash::{Hash, Hasher};

use xy_reader_app::{BookSearchResult, SearchState};

use crate::*;

pub(crate) fn search_result_item(index: usize, result: &BookSearchResult) -> SearchResultItem {
    SearchResultItem {
        index: index as i32,
        title: result.name.clone().into(),
        author: result.author.clone().into(),
        subtitle: format!("{} · {}", result.source_name, result.book_type).into(),
    }
}

pub(crate) fn search_result_items(results: &[BookSearchResult]) -> Vec<SearchResultItem> {
    results
        .iter()
        .enumerate()
        .map(|(index, result)| search_result_item(index, result))
        .collect()
}

/// 搜索结果内容签名（XY-PLAN-035 P0）：用于判断原始结果是否变化、以及追加时旧行前缀是否未变。
pub(crate) fn search_results_hash(results: &[BookSearchResult]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for item in results {
        item.detail_key.hash(&mut hasher);
        item.source_key.hash(&mut hasher);
        item.name.hash(&mut hasher);
        item.author.hash(&mut hasher);
        item.source_name.hash(&mut hasher);
    }
    hasher.finish()
}

pub(crate) fn search_results_prefix_hash(results: &[BookSearchResult], take: usize) -> u64 {
    search_results_hash(&results[..results.len().min(take)])
}

pub(crate) fn shared_strings_hash(items: &[String]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    items.hash(&mut hasher);
    hasher.finish()
}

pub(crate) fn failures_summary(failures: &[xy_reader_app::SourceFailure]) -> String {
    failures
        .iter()
        .map(xy_reader_app::SourceFailure::user_message)
        .collect::<Vec<_>>()
        .join("；")
}

pub(crate) fn state_items_ref(state: &SearchState) -> &[BookSearchResult] {
    match state {
        SearchState::Streaming { items, .. }
        | SearchState::Draining { items, .. }
        | SearchState::Paused { items, .. }
        | SearchState::Stopped { items, .. }
        | SearchState::Ready(items)
        | SearchState::Partial { items, .. } => items,
        _ => &[],
    }
}

pub(crate) fn search_group_options(state: &AppState) -> Vec<String> {
    let mut options = state.host.explore().group_options();
    if !options.iter().any(|group| group == "全部") {
        options.insert(0, "全部".to_string());
    }
    options
}

/// 已知书源分组：`source_key` → 书源所属分组。仅使用当前已加载书源，不伪造分组。
pub(crate) fn source_group_map(state: &AppState) -> std::collections::HashMap<String, Vec<String>> {
    let mut map = std::collections::HashMap::new();
    for item in state.host.sources().items() {
        map.insert(item.source.source_url.clone(), item.group_names.clone());
    }
    map
}

/// 已加载书源列表的签名：书源增删或分组变化时刷新分组映射缓存。
pub(crate) fn source_group_signature(state: &AppState) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for item in state.host.sources().items() {
        item.source.source_url.hash(&mut hasher);
        item.group_names.hash(&mut hasher);
    }
    hasher.finish()
}

pub(crate) fn filter_search_indices(
    items: &[BookSearchResult],
    query: &str,
    exact: bool,
    group: &str,
    group_map: Option<&std::collections::HashMap<String, Vec<String>>>,
) -> (Vec<usize>, Vec<String>) {
    let exact_query = query.trim().to_lowercase();
    let mut indices = Vec::new();
    let mut keys = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if exact {
            let name = item.name.trim().to_lowercase();
            let author = item.author.trim().to_lowercase();
            if name != exact_query && author != exact_query {
                continue;
            }
        }
        if let Some(map) = group_map {
            let matched = map
                .get(&item.source_key)
                .is_some_and(|groups| groups.iter().any(|item| item == group));
            if !matched {
                continue;
            }
        }
        indices.push(index);
        keys.push(item.detail_key.clone());
    }
    (indices, keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_result(key: &str, source: &str, name: &str, author: &str) -> BookSearchResult {
        BookSearchResult {
            detail_key: key.to_string(),
            source_key: source.to_string(),
            name: name.to_string(),
            author: author.to_string(),
            source_name: "源".to_string(),
            book_type: "小说".to_string(),
            cover_url: None,
            intro: None,
            latest_chapter_title: None,
        }
    }

    #[test]
    fn filter_search_indices_applies_exact_and_group_filters_without_cloning_results() {
        let items = vec![
            sample_result("k1", "s1", "苍穹榜", "甲"),
            sample_result("k2", "s2", "别书", "乙"),
            sample_result("k3", "s1", "某书", "苍穹榜"),
        ];
        let mut groups = std::collections::HashMap::new();
        groups.insert("s1".to_string(), vec!["玄幻".to_string()]);
        let (indices, keys) = filter_search_indices(&items, "苍穹榜", true, "全部", None);
        assert_eq!(indices, vec![0, 2]);
        assert_eq!(keys, vec!["k1".to_string(), "k3".to_string()]);
        let (indices, keys) = filter_search_indices(&items, "苍穹榜", true, "玄幻", Some(&groups));
        assert_eq!(indices, vec![0, 2]);
        assert_eq!(keys.len(), 2);
        let (indices, _) = filter_search_indices(&items, "苍穹榜", false, "玄幻", Some(&groups));
        assert_eq!(indices, vec![0, 2]);
        let (indices, keys) = filter_search_indices(&items, "", false, "全部", None);
        assert_eq!(indices, vec![0, 1, 2]);
        assert_eq!(keys.len(), 3);
    }

    #[test]
    fn result_hashes_detect_content_change_and_prefix_stability() {
        let mut items = vec![
            sample_result("k1", "s1", "甲", "作者"),
            sample_result("k2", "s1", "乙", "作者"),
        ];
        let first_hash = search_results_hash(&items);
        let prefix_hash = search_results_prefix_hash(&items, 1);
        items.push(sample_result("k3", "s1", "丙", "作者"));
        assert_eq!(search_results_prefix_hash(&items, 1), prefix_hash);
        assert_ne!(search_results_hash(&items), first_hash);
        items[0].name = "改名".to_string();
        assert_ne!(search_results_prefix_hash(&items, 1), prefix_hash);
        assert_ne!(search_results_hash(&items), first_hash);
    }
}
