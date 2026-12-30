use super::error_text::err_text;
use super::paging::append_unique_books;
use super::state::{ExploreBooksState, ExploreState, ExploreStatus};
use crate::{
    ExploreBookPage, ExploreCategory, ExploreEntry, ExploreRepository, ExploreSourceEdit,
    LoadExploreBooks, LoadExploreCategories, LoadExploreEntries, ReadingError,
    SetExploreSourcePinned, UpdateExploreSource,
};
use std::collections::BTreeSet;
use std::sync::Arc;
/// 发现书单每页固定 20 本（WIN-021）。
pub const BOOK_PAGE_SIZE: u32 = 20;
/// 宽屏发现源列表首屏渲染上限，滚到底部可继续加载，避免一次构建数百个 Slint 行导致卡顿。
const ENTRY_PAGE_SIZE: usize = 36;
mod refresh;
fn book_key(source_id: &str, category_key: &str) -> String {
    format!("{source_id}::{category_key}")
}
/// 发现页状态机：只读发现仓储，写操作走 Core 用例；失败保留旧快照。
pub struct ExploreFeature {
    repository: Arc<dyn ExploreRepository>,
    entry_limit: usize,
    load_entries: LoadExploreEntries,
    load_categories: LoadExploreCategories,
    load_books: LoadExploreBooks,
    set_pinned: SetExploreSourcePinned,
    update_source: UpdateExploreSource,
    pub(super) state: ExploreState,
}
impl ExploreFeature {
    pub fn new(
        repository: Arc<dyn ExploreRepository>,
        load_entries: LoadExploreEntries,
        load_categories: LoadExploreCategories,
        load_books: LoadExploreBooks,
        set_pinned: SetExploreSourcePinned,
        update_source: UpdateExploreSource,
    ) -> Self {
        Self {
            repository,
            entry_limit: ENTRY_PAGE_SIZE,
            load_entries,
            load_categories,
            load_books,
            set_pinned,
            update_source,
            state: ExploreState::default(),
        }
    }
    pub fn state(&self) -> &ExploreState {
        &self.state
    }
    pub fn snapshot(&self) -> ExploreState {
        self.state.clone()
    }
    /// 加载可用发现源；失败时保留旧列表并标记 stale。
    pub fn load(&mut self) -> ExploreState {
        self.state.message = None;
        self.state.entries_status = ExploreStatus::Loading;
        match self.load_entries.execute() {
            Ok(entries) => {
                self.entry_limit = ENTRY_PAGE_SIZE;
                self.apply_entries(entries);
                self.state.error = None;
                self.state.stale = false;
            }
            Err(error) => {
                self.state.error = Some(err_text(&error, "加载发现源失败，请稍后重试"));
                self.state.stale = !self.state.entries.is_empty();
                self.state.entries_status = if self.state.entries.is_empty() {
                    ExploreStatus::Error
                } else {
                    ExploreStatus::Ready
                };
            }
        }
        self.snapshot()
    }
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

    /// 选中分类并加载第一页；已有缓存页也允许通过 `force_refresh` 重取。
    pub fn select_category(
        &mut self,
        source_id: &str,
        category_key: &str,
        force_refresh: bool,
    ) -> ExploreState {
        self.state.message = None;
        if self.state.selected_source_id.as_deref() != Some(source_id) {
            self.state.selected_source_id = Some(source_id.to_string());
        }
        if self.state.selected_category_key.as_deref() != Some(category_key) {
            self.state.error = None;
            self.state.stale = false;
        }
        if self.state.selected_category_key.as_deref() == Some(category_key)
            && !force_refresh
            && self
                .state
                .books_by_category
                .contains_key(&book_key(source_id, category_key))
        {
            self.sync_selected_books_status();
            return self.snapshot();
        }
        self.state.selected_category_key = Some(category_key.to_string());
        let _ = self.load_books_page(source_id, category_key, 1, force_refresh, false);
        self.snapshot()
    }

    /// 重新加载当前选中分类的第一页并替换。
    pub fn refresh_books(&mut self) -> ExploreState {
        self.state.message = None;
        let (Some(source_id), Some(category_key)) = (
            self.state.selected_source_id.clone(),
            self.state.selected_category_key.clone(),
        ) else {
            self.state.error = Some("请先选择发现分类".into());
            return self.snapshot();
        };
        let _ = self.load_books_page(&source_id, &category_key, 1, true, false);
        self.snapshot()
    }

    /// 错误态重试当前分类第一页；失败保留旧书单。
    pub fn retry_books(&mut self) -> ExploreState {
        self.refresh_books()
    }

    /// 当前分类有下一页时追加加载；失败保留已有条目。
    pub fn load_more_books(&mut self) -> ExploreState {
        self.state.message = None;
        let (Some(source_id), Some(category_key)) = (
            self.state.selected_source_id.clone(),
            self.state.selected_category_key.clone(),
        ) else {
            return self.snapshot();
        };
        let Some(current) = self
            .state
            .books_by_category
            .get(&book_key(&source_id, &category_key))
        else {
            return self.snapshot();
        };
        if !current.has_more {
            return self.snapshot();
        }
        let next_page = current.loaded_page.saturating_add(1).max(1);
        let _ = self.load_books_page(&source_id, &category_key, next_page, false, true);
        self.snapshot()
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

    pub fn repository(&self) -> Arc<dyn ExploreRepository> {
        self.repository.clone()
    }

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

    /// 异步分类加载完成：写入状态；若当前选中源尚无分类则自动选中第一项并返回其 key。
    pub fn finish_categories(
        &mut self,
        source_id: &str,
        result: Result<Vec<ExploreCategory>, ReadingError>,
    ) -> Option<String> {
        match result {
            Ok(categories) => {
                let status = if categories.is_empty() {
                    ExploreStatus::Empty
                } else {
                    ExploreStatus::Ready
                };
                self.state
                    .categories_by_source
                    .insert(source_id.to_string(), categories);
                self.state
                    .categories_status_by_source
                    .insert(source_id.to_string(), status);
                if self.state.selected_source_id.as_deref() == Some(source_id) {
                    let invalid =
                        self.state
                            .selected_category_key
                            .as_deref()
                            .is_some_and(|key| {
                                !self.state.categories_by_source.get(source_id).is_some_and(
                                    |items| items.iter().any(|item| item.category_key == key),
                                )
                            });
                    if invalid {
                        self.clear_selected_category();
                    }
                }
                if self.state.selected_source_id.as_deref() == Some(source_id)
                    && self.state.selected_category_key.is_none()
                {
                    if let Some(first) = self
                        .state
                        .categories_by_source
                        .get(source_id)
                        .and_then(|items| items.first())
                        .map(|item| item.category_key.clone())
                    {
                        self.state.selected_category_key = Some(first.clone());
                        self.state.books_status = ExploreStatus::Loading;
                        return Some(first);
                    }
                }
                self.state.error = None;
                None
            }
            Err(error) => {
                self.state.error = Some(err_text(&error, "请稍后重试"));
                self.state.stale = true;
                self.state.categories_status_by_source.insert(
                    source_id.to_string(),
                    if self.state.categories_by_source.contains_key(source_id) {
                        ExploreStatus::Ready
                    } else {
                        ExploreStatus::Error
                    },
                );
                None
            }
        }
    }

    /// 异步选分类第一步：更新选中态并标记 Loading；返回需要请求的页码/是否追加。
    pub fn begin_select_category(
        &mut self,
        source_id: &str,
        category_key: &str,
        force_refresh: bool,
    ) -> Option<u32> {
        self.state.message = None;
        if self.state.selected_source_id.as_deref() != Some(source_id) {
            self.state.selected_source_id = Some(source_id.to_string());
        }
        if self.state.selected_category_key.as_deref() == Some(category_key)
            && !force_refresh
            && self
                .state
                .books_by_category
                .contains_key(&book_key(source_id, category_key))
        {
            self.sync_selected_books_status();
            return None;
        }
        self.state.error = None;
        self.state.stale = false;
        self.state.selected_category_key = Some(category_key.to_string());
        self.state.books_status = ExploreStatus::Loading;
        Some(1)
    }

    /// 异步刷新当前书单第一步。
    pub fn begin_refresh_books(&mut self) -> Option<(String, String)> {
        self.state.message = None;
        let Some(source_id) = self.state.selected_source_id.clone() else {
            self.state.error = Some("请先选择发现分类".into());
            return None;
        };
        let Some(category_key) = self.state.selected_category_key.clone() else {
            self.state.error = Some("请先选择发现分类".into());
            return None;
        };
        self.state.books_status = ExploreStatus::Loading;
        Some((source_id, category_key))
    }

    /// 异步加载更多第一步：返回下一页页码。
    pub fn begin_load_more_books(&mut self) -> Option<(String, String, u32)> {
        self.state.message = None;
        let source_id = self.state.selected_source_id.clone()?;
        let category_key = self.state.selected_category_key.clone()?;
        let current = self
            .state
            .books_by_category
            .get(&book_key(&source_id, &category_key))?;
        if !current.has_more {
            return None;
        }
        let page = current.loaded_page.saturating_add(1).max(1);
        self.state.books_status = ExploreStatus::Loading;
        Some((source_id, category_key, page))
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

    /// 异步书单加载完成（首页/追加）。
    pub fn finish_books(
        &mut self,
        source_id: &str,
        category_key: &str,
        page: u32,
        append: bool,
        result: Result<ExploreBookPage, ReadingError>,
    ) {
        let key = book_key(source_id, category_key);
        match result {
            Ok(page_data) => {
                self.apply_books_page(&key, page_data, append);
                self.state.error = None;
                self.state.stale = false;
            }
            Err(error) => {
                self.state.error = Some(err_text(&error, "加载书单失败，请稍后重试"));
                self.state.stale = true;
                self.state.books_status = if self.state.books_by_category.contains_key(&key) {
                    ExploreStatus::Ready
                } else {
                    ExploreStatus::Error
                };
            }
        }
        let _ = page;
    }

    /// 异步刷新完成后的成功提示。
    pub fn finish_refresh_message(&mut self, success: bool) {
        if success {
            self.state.message = Some("已刷新发现源".into());
            self.state.error = None;
            self.state.stale = false;
        }
    }

    /// 分组筛选项：当前可见源分组去重排序，前置「全部」。
    pub fn group_options(&self) -> Vec<String> {
        let mut groups = BTreeSet::new();
        for entry in &self.state.entries {
            for group in &entry.group_names {
                let name = group.trim();
                if !name.is_empty() {
                    groups.insert(name.to_string());
                }
            }
        }
        std::iter::once("全部".to_string())
            .chain(groups.into_iter())
            .collect()
    }

    pub fn selected_books(&self) -> Option<&ExploreBooksState> {
        let source_id = self.state.selected_source_id.as_deref()?;
        let category_key = self.state.selected_category_key.as_deref()?;
        self.state
            .books_by_category
            .get(&book_key(source_id, category_key))
    }

    fn apply_entries(&mut self, entries: Vec<ExploreEntry>) {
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

    pub(super) fn reload_entries_after_write(&mut self) -> Result<(), ReadingError> {
        match self.load_entries.execute() {
            Ok(entries) => {
                self.apply_entries(entries);
                Ok(())
            }
            Err(error) => {
                self.state.error = Some(err_text(&error, "重新加载发现源失败，请稍后重试"));
                self.state.stale = true;
                Err(error)
            }
        }
    }

    fn load_categories_for(
        &mut self,
        source_id: &str,
        force_refresh: bool,
    ) -> Result<(), ReadingError> {
        self.state
            .categories_status_by_source
            .insert(source_id.to_string(), ExploreStatus::Loading);
        match self.load_categories.execute(source_id, force_refresh) {
            Ok(categories) => {
                let status = if categories.is_empty() {
                    ExploreStatus::Empty
                } else {
                    ExploreStatus::Ready
                };
                self.state
                    .categories_by_source
                    .insert(source_id.to_string(), categories);
                self.state
                    .categories_status_by_source
                    .insert(source_id.to_string(), status);
                Ok(())
            }
            Err(error) => {
                self.state.error = Some(err_text(&error, "请稍后重试"));
                self.state.stale = true;
                self.state.categories_status_by_source.insert(
                    source_id.to_string(),
                    if self.state.categories_by_source.contains_key(source_id) {
                        ExploreStatus::Ready
                    } else {
                        ExploreStatus::Error
                    },
                );
                Err(error)
            }
        }
    }

    fn load_books_page(
        &mut self,
        source_id: &str,
        category_key: &str,
        page: u32,
        force_refresh: bool,
        append: bool,
    ) -> Result<(), ReadingError> {
        let key = book_key(source_id, category_key);
        self.state.books_status = ExploreStatus::Loading;
        match self
            .load_books
            .execute(source_id, category_key, page, BOOK_PAGE_SIZE, force_refresh)
        {
            Ok(page_data) => {
                self.apply_books_page(&key, page_data, append);
                self.state.error = None;
                self.state.stale = false;
                Ok(())
            }
            Err(error) => {
                self.state.error = Some(err_text(&error, "加载书单失败，请稍后重试"));
                self.state.stale = true;
                self.state.books_status = if self.state.books_by_category.contains_key(&key) {
                    ExploreStatus::Ready
                } else {
                    ExploreStatus::Error
                };
                Err(error)
            }
        }
    }

    fn apply_books_page(&mut self, key: &str, page_data: ExploreBookPage, append: bool) {
        let status = if append {
            let current = self
                .state
                .books_by_category
                .get(key)
                .cloned()
                .unwrap_or_default();
            let items = append_unique_books(current.items, page_data.items);
            ExploreBooksState {
                items,
                loaded_page: page_data.page,
                has_more: page_data.has_more,
            }
        } else {
            ExploreBooksState {
                items: page_data.items,
                loaded_page: page_data.page,
                has_more: page_data.has_more,
            }
        };
        self.state.books_status = if status.items.is_empty() {
            ExploreStatus::Empty
        } else {
            ExploreStatus::Ready
        };
        self.state.books_by_category.insert(key.to_string(), status);
    }

    fn sync_selected_books_status(&mut self) {
        self.state.books_status = self
            .selected_books()
            .map(|books| {
                if books.items.is_empty() {
                    ExploreStatus::Empty
                } else {
                    ExploreStatus::Ready
                }
            })
            .unwrap_or(ExploreStatus::Idle);
    }

    fn clear_selected_category(&mut self) {
        self.state.selected_category_key = None;
        self.state.books_status = ExploreStatus::Idle;
    }

    fn clear_selection(&mut self) {
        self.state.selected_source_id = None;
        self.clear_selected_category();
    }
}
