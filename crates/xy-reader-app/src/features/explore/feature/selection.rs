use super::*;

impl ExploreFeature {
    pub fn set_group_filter(&mut self, group_filter: Option<String>) -> ExploreState {
        self.set_group_filter_inner(group_filter)
    }

    /// 窄屏手风琴展开/收起；首次展开懒加载分类，并把它设为当前选中源。
    pub fn toggle_source(&mut self, source_id: &str) -> ExploreState {
        self.state.message = None;
        if self.state.expanded_source_ids.contains(source_id) {
            self.state.expanded_source_ids.remove(source_id);
        } else {
            self.state.expanded_source_ids.insert(source_id.to_string());
            self.select_source(source_id);
        }
        self.snapshot()
    }

    /// 宽屏左栏选源：不压路由，只更新右栏所选源；首次选中懒加载分类。
    pub fn select_source(&mut self, source_id: &str) -> ExploreState {
        self.state.message = None;
        if !self
            .visible_entries()
            .iter()
            .any(|entry| entry.source_id == source_id)
        {
            return self.snapshot();
        }
        let changed = self.state.selected_source_id.as_deref() != Some(source_id);
        self.state.selected_source_id = Some(source_id.to_string());
        if changed {
            self.state.error = None;
            self.state.stale = false;
            self.clear_selected_category();
        }
        if !self.state.expanded_source_ids.contains(source_id) {
            self.state.expanded_source_ids.insert(source_id.to_string());
        }
        if !self.state.categories_by_source.contains_key(source_id) {
            let _ = self.load_categories_for(source_id, false);
        }
        self.snapshot()
    }

    /// 刷新指定源分类；若当前选中该源的分类，同时刷新书单第一页。
    pub fn refresh_source(&mut self, source_id: &str) -> ExploreState {
        self.refresh_source_inner(source_id)
    }

    /// 置顶/取消置顶并在成功后重载入口顺序；失败保留旧列表。
    pub fn set_pinned(&mut self, source_id: &str, pinned: bool) -> Result<(), ReadingError> {
        self.state.message = None;
        match self.set_pinned.execute(source_id, pinned) {
            Ok(_) => self.finish_write_reload(
                || {
                    if pinned {
                        "已置顶发现源".into()
                    } else {
                        "已取消置顶".into()
                    }
                },
                "已保存置顶状态，但刷新发现源列表失败，请稍后重试",
            ),
            Err(error) => {
                self.state.error = Some(err_text(&error, "更新置顶状态失败，请稍后重试"));
                Err(error)
            }
        }
    }

    /// 更新发现页可编辑源字段；成功后重载入口并保留展开/筛选。
    pub fn update_source(
        &mut self,
        edit: &ExploreSourceEdit,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.state.message = None;
        match self.update_source.execute(edit, now_ms) {
            Ok(()) => self.finish_write_reload(
                || format!("已保存发现源「{}」", edit.name.trim()),
                "已保存发现源，但刷新发现源列表失败，请稍后重试",
            ),
            Err(error) => {
                self.state.error = Some(err_text(&error, "保存发现源失败，请稍后重试"));
                Err(error)
            }
        }
    }

    /// 只校验搜索词并交给 Host 路由；本 Feature 不直接调用 Search Feature。
    pub fn open_search(&self, query: &str) -> Option<String> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    /// 异步选源第一步：更新选中态并把未缓存分类标记为 Loading，不在 UI 线程触网。
    /// 返回 `(是否需要加载分类, 已缓存时自动选中的首个分类 key)`。
    pub fn begin_select_source(&mut self, source_id: &str) -> (bool, Option<String>) {
        self.state.message = None;
        if self
            .visible_entries()
            .iter()
            .all(|entry| entry.source_id != source_id)
        {
            return (false, None);
        }
        let changed = self.state.selected_source_id.as_deref() != Some(source_id);
        self.state.selected_source_id = Some(source_id.to_string());
        if changed {
            self.state.error = None;
            self.state.stale = false;
            self.clear_selected_category();
        }
        if !self.state.expanded_source_ids.contains(source_id) {
            self.state.expanded_source_ids.insert(source_id.to_string());
        }
        let missing = !self.state.categories_by_source.contains_key(source_id);
        if missing {
            self.state
                .categories_status_by_source
                .insert(source_id.to_string(), ExploreStatus::Loading);
            return (true, None);
        }
        if self.state.selected_category_key.is_none() {
            if let Some(first) = self
                .state
                .categories_by_source
                .get(source_id)
                .and_then(|items| items.first())
                .map(|item| item.category_key.clone())
            {
                self.state.selected_category_key = Some(first.clone());
                self.state.books_status = ExploreStatus::Loading;
                return (false, Some(first));
            }
        }
        (false, None)
    }

    /// 窄屏手风琴展开/收起（异步版）：收起不触网，展开等价于 begin_select_source。
    pub fn begin_toggle_source(&mut self, source_id: &str) -> Option<(bool, Option<String>)> {
        self.state.message = None;
        if self.state.expanded_source_ids.contains(source_id) {
            self.state.expanded_source_ids.remove(source_id);
            return None;
        }
        self.state.expanded_source_ids.insert(source_id.to_string());
        Some(self.begin_select_source(source_id))
    }

    /// 异步刷新发现源第一步：分类与当前书单同时进入 Loading。
    pub fn begin_refresh_source(&mut self, source_id: &str) -> Option<bool> {
        self.state.message = None;
        if self
            .visible_entries()
            .iter()
            .all(|entry| entry.source_id != source_id)
        {
            self.state.error = Some("发现源不存在或未启用".into());
            return None;
        }
        self.state
            .categories_status_by_source
            .insert(source_id.to_string(), ExploreStatus::Loading);
        let books_refresh = self.state.selected_source_id.as_deref() == Some(source_id)
            && self.state.selected_category_key.is_some();
        if books_refresh {
            self.state.books_status = ExploreStatus::Loading;
        }
        Some(books_refresh)
    }
}
