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
mod books;
mod entries;
mod refresh;
mod selection;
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

    pub fn repository(&self) -> Arc<dyn ExploreRepository> {
        self.repository.clone()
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
}
