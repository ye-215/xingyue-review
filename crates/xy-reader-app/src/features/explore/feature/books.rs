use super::*;

impl ExploreFeature {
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

    pub(super) fn load_categories_for(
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

    pub(super) fn load_books_page(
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

    pub(super) fn apply_books_page(&mut self, key: &str, page_data: ExploreBookPage, append: bool) {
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

    pub(super) fn sync_selected_books_status(&mut self) {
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

    pub(super) fn clear_selected_category(&mut self) {
        self.state.selected_category_key = None;
        self.state.books_status = ExploreStatus::Idle;
    }

    pub(super) fn clear_selection(&mut self) {
        self.state.selected_source_id = None;
        self.clear_selected_category();
    }
}
