use super::*;

impl ExploreFeature {
    pub(super) fn refresh_source_inner(&mut self, source_id: &str) -> ExploreState {
        self.state.message = None;
        if self
            .visible_entries()
            .iter()
            .all(|entry| entry.source_id != source_id)
        {
            self.state.error = Some("发现源不存在或未启用".into());
            return self.snapshot();
        }
        match self.load_categories_for(source_id, true) {
            Ok(()) => {
                let mut books_refresh_failed = false;
                if self.state.selected_source_id.as_deref() == Some(source_id) {
                    if let Some(category_key) = self.state.selected_category_key.clone() {
                        let category_exists =
                            self.state.categories_by_source.get(source_id).is_some_and(
                                |categories| {
                                    categories.iter().any(|c| c.category_key == category_key)
                                },
                            );
                        if !category_exists {
                            self.clear_selected_category();
                        } else if self
                            .load_books_page(source_id, &category_key, 1, true, false)
                            .is_err()
                        {
                            books_refresh_failed = true;
                        }
                    }
                }
                if !books_refresh_failed {
                    self.state.message = Some("已刷新发现源".into());
                    self.state.error = None;
                    self.state.stale = false;
                }
            }
            Err(error) => {
                self.state.error = Some(err_text(&error, "刷新发现源失败，请稍后重试"));
                self.state.stale = true;
            }
        }
        self.snapshot()
    }
}

impl ExploreFeature {
    pub(super) fn set_group_filter_inner(&mut self, group_filter: Option<String>) -> ExploreState {
        let mut filter = group_filter
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty() && value != "全部");
        if let Some(group) = filter.as_deref() {
            if !self
                .state
                .entries
                .iter()
                .any(|entry| entry.group_names.iter().any(|name| name == group))
            {
                filter = None;
            }
        }
        self.state.group_filter = filter;
        self.reset_entry_limit();
        if let Some(selected) = self.state.selected_source_id.clone() {
            if !self
                .visible_entries()
                .iter()
                .any(|entry| entry.source_id == selected)
            {
                self.clear_selection();
            }
        }
        self.snapshot()
    }
}
