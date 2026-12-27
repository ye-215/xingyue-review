use xy_reader_model::BookSourceListItem;

/// 写后列表可能按 `updated_at DESC` 重排；所有重选必须基于稳定 source_id，禁止沿用旧下标。
pub(crate) fn source_index_by_id(items: &[BookSourceListItem], source_id: &str) -> Option<usize> {
    items
        .iter()
        .position(|item| item.source.id == source_id)
}

/// 读取当前编辑项稳定 id；下标无效时返回 None，供写前捕获与写后重定位。
pub(crate) fn source_id_at(items: &[BookSourceListItem], index: i32) -> Option<String> {
    if index < 0 {
        return None;
    }
    items
        .get(index as usize)
        .map(|item| item.source.id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_model::{BookSourceDraft, BookSourceType};

    fn item(id: &str, name: &str) -> BookSourceListItem {
        let source = BookSourceDraft {
            source_url: format!("https://{id}.test"),
            name: name.into(),
            source_type: BookSourceType::Text,
            is_enabled: true,
            is_explore_enabled: false,
            manual_order: 0,
            weight: 0,
            respond_time_ms: 0,
            last_update_at: 0,
            book_url_pattern: String::new(),
            explore_url: String::new(),
            search_url: String::new(),
            rule_search_json: None,
            rule_explore_json: None,
            rule_book_info_json: None,
            rule_toc_json: None,
            rule_content_json: None,
            rule_review_json: None,
            header_json: None,
            extra_json: None,
            js_lib: String::new(),
            js_lib_enabled: false,
            is_cookie_jar_enabled: false,
            concurrent_rate: None,
            comment: String::new(),
            variable_comment: String::new(),
            group_names: Vec::new(),
        }
        .into_source(1);
        BookSourceListItem {
            source: xy_reader_model::BookSource {
                id: id.into(),
                ..source
            },
            group_names: Vec::new(),
        }
    }

    #[test]
    fn finds_stable_id_after_reorder_or_removal() {
        let items = vec![item("b", "乙"), item("a", "甲")];
        assert_eq!(source_index_by_id(&items, "a"), Some(1));
        assert_eq!(source_index_by_id(&items, "b"), Some(0));
        assert_eq!(source_id_at(&items, 1).as_deref(), Some("a"));
        assert_eq!(source_index_by_id(&items, "missing"), None);
        assert_eq!(source_id_at(&items, -1), None);
    }
}
