use super::*;

impl ExploreFeature {
    /// 分组过滤后的完整入口数（含尚未渲染的后续页）。
    pub fn visible_entry_total(&self) -> usize {
        match self.state.group_filter.as_deref() {
            Some(group) => self
                .state
                .entries
                .iter()
                .filter(|entry| entry.group_names.iter().any(|name| name == group))
                .count(),
            None => self.state.entries.len(),
        }
    }

    /// 借用版可见入口（XY-PLAN-035 P0）：投影层签名计算/构建行时避免整表深克隆。
    pub fn visible_entry_refs(&self) -> Vec<&ExploreEntry> {
        self.state
            .entries
            .iter()
            .filter(|entry| match self.state.group_filter.as_deref() {
                Some(group) => entry.group_names.iter().any(|name| name == group),
                None => true,
            })
            .take(self.entry_limit)
            .collect()
    }

    pub fn visible_entries(&self) -> Vec<ExploreEntry> {
        let all = match self.state.group_filter.as_deref() {
            Some(group) => self
                .state
                .entries
                .iter()
                .filter(|entry| entry.group_names.iter().any(|name| name == group))
                .cloned()
                .collect(),
            None => self.state.entries.clone(),
        };
        all.into_iter().take(self.entry_limit).collect()
    }

    /// 发现源列表加载更多（每次追加一页 36 个），用于避免一次性构建全部行造成卡顿。
    pub fn load_more_entries(&mut self) -> ExploreState {
        let total = self.visible_entry_total();
        if self.entry_limit < total {
            self.entry_limit = (self.entry_limit + ENTRY_PAGE_SIZE).min(total);
        }
        self.snapshot()
    }

    /// 重载/切换分组后恢复首屏渲染上限。
    pub fn reset_entry_limit(&mut self) {
        self.entry_limit = ENTRY_PAGE_SIZE;
    }

    pub(super) fn apply_entries(&mut self, entries: Vec<ExploreEntry>) {
        let visible_ids: BTreeSet<String> = entries
            .iter()
            .map(|entry| entry.source_id.clone())
            .collect();
        self.state.entries = entries;
        if let Some(group) = self.state.group_filter.as_deref() {
            if !self
                .state
                .entries
                .iter()
                .any(|entry| entry.group_names.iter().any(|name| name == group))
            {
                self.state.group_filter = None;
            }
        }
        self.state
            .expanded_source_ids
            .retain(|source_id| visible_ids.contains(source_id));
        self.state
            .categories_by_source
            .retain(|source_id, _| visible_ids.contains(source_id));
        self.state
            .categories_status_by_source
            .retain(|source_id, _| visible_ids.contains(source_id));
        self.state.books_by_category.retain(|key, _| {
            key.split_once("::")
                .is_some_and(|(source_id, _)| visible_ids.contains(source_id))
        });
        if let Some(selected) = self.state.selected_source_id.clone() {
            let selected_visible = self
                .visible_entries()
                .iter()
                .any(|entry| entry.source_id == selected);
            if !selected_visible {
                self.clear_selection();
            }
        }
        self.entry_limit = self.entry_limit.clamp(
            ENTRY_PAGE_SIZE,
            self.state.entries.len().max(ENTRY_PAGE_SIZE),
        );
        self.state.entries_status = if self.state.entries.is_empty() {
            ExploreStatus::Empty
        } else {
            ExploreStatus::Ready
        };
    }
}
