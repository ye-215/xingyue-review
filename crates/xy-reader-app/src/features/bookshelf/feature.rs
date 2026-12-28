use std::collections::BTreeSet;

use crate::{
    safe_error_text as se, BatchDeleteBooks, BookGroup, BookGroupSummary, BookSummary,
    CreateBookGroup, DeleteBookGroup, DeleteShelfBook, ListBookGroupSummaries, ListBookGroups,
    LoadBookGroupBooks, LoadBookshelf, LoadShelfBookInfo, MoveBooksToGroup, ReadingError,
    RenameBookGroup, ReorderBookGroups, ReorderShelfBooks, SetBookPinned, ShelfBookInfo,
};

use super::state::{BookshelfState, BookshelfUiSnapshot, ShelfGroupFilter};

pub struct BookshelfFeature {
    load_bookshelf: LoadBookshelf,
    list_groups: ListBookGroups,
    list_summaries: ListBookGroupSummaries,
    load_group_books: LoadBookGroupBooks,
    set_pinned: SetBookPinned,
    delete_book: DeleteShelfBook,
    create_group: CreateBookGroup,
    rename_group: RenameBookGroup,
    reorder_groups: ReorderBookGroups,
    delete_group: DeleteBookGroup,
    move_books: MoveBooksToGroup,
    batch_delete: BatchDeleteBooks,
    reorder_shelf: ReorderShelfBooks,
    load_shelf_info: LoadShelfBookInfo,
    state: BookshelfState,
    summaries: Vec<BookGroupSummary>,
    filter: ShelfGroupFilter,
    selection_mode: bool,
    selected_book_ids: BTreeSet<String>,
    visible_ids: Vec<String>,
    shelf_info: Option<ShelfBookInfo>,
    operation_message: Option<String>,
    operation_error: Option<String>,
}

impl BookshelfFeature {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        load_bookshelf: LoadBookshelf,
        list_groups: ListBookGroups,
        list_summaries: ListBookGroupSummaries,
        load_group_books: LoadBookGroupBooks,
        set_pinned: SetBookPinned,
        delete_book: DeleteShelfBook,
        create_group: CreateBookGroup,
        rename_group: RenameBookGroup,
        reorder_groups: ReorderBookGroups,
        delete_group: DeleteBookGroup,
        move_books: MoveBooksToGroup,
        batch_delete: BatchDeleteBooks,
        reorder_shelf: ReorderShelfBooks,
        load_shelf_info: LoadShelfBookInfo,
    ) -> Self {
        Self {
            load_bookshelf,
            list_groups,
            list_summaries,
            load_group_books,
            set_pinned,
            delete_book,
            create_group,
            rename_group,
            reorder_groups,
            delete_group,
            move_books,
            batch_delete,
            reorder_shelf,
            load_shelf_info,
            state: BookshelfState::Idle,
            summaries: Vec::new(),
            filter: ShelfGroupFilter::All,
            selection_mode: false,
            selected_book_ids: BTreeSet::new(),
            visible_ids: Vec::new(),
            shelf_info: None,
            operation_message: None,
            operation_error: None,
        }
    }

    pub fn set_pinned(
        &mut self,
        book_id: &str,
        pinned: bool,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.set_pinned.execute(book_id, pinned, now_ms)
    }

    pub fn delete_book(&mut self, book_id: &str) -> Result<bool, ReadingError> {
        self.delete_book.execute(book_id)
    }

    pub fn groups(&self) -> Result<Vec<BookGroup>, String> {
        self.list_groups
            .execute()
            .map_err(|error| se(&error, "加载分组失败，请稍后重试"))
    }

    pub fn state(&self) -> &BookshelfState {
        &self.state
    }

    pub fn summaries(&self) -> &[BookGroupSummary] {
        &self.summaries
    }

    pub fn refresh_summaries(&mut self) -> Result<Vec<BookGroupSummary>, ReadingError> {
        match self.list_summaries.execute() {
            Ok(summaries) => {
                let active_exists = match &self.filter {
                    ShelfGroupFilter::Custom(id) => summaries
                        .iter()
                        .any(|summary| summary.id.as_deref() == Some(id.as_str())),
                    ShelfGroupFilter::Default | ShelfGroupFilter::All => true,
                };
                if !active_exists {
                    self.filter = ShelfGroupFilter::All;
                }
                self.summaries = summaries;
                Ok(self.summaries.clone())
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn filter(&self) -> &ShelfGroupFilter {
        &self.filter
    }

    pub fn selection_mode(&self) -> bool {
        self.selection_mode
    }

    pub fn selected_book_ids(&self) -> &BTreeSet<String> {
        &self.selected_book_ids
    }

    pub fn selected_count(&self) -> usize {
        self.selected_book_ids.len()
    }

    pub fn shelf_info(&self) -> Option<&ShelfBookInfo> {
        self.shelf_info.as_ref()
    }

    pub fn operation_message(&self) -> Option<&str> {
        self.operation_message.as_deref()
    }

    pub fn operation_error(&self) -> Option<&str> {
        self.operation_error.as_deref()
    }

    pub fn clear_operation_feedback(&mut self) {
        self.operation_message = None;
        self.operation_error = None;
    }

    pub fn snapshot(&self) -> BookshelfUiSnapshot {
        BookshelfUiSnapshot {
            summaries: self.summaries.clone(),
            filter: self.filter.clone(),
            selection_mode: self.selection_mode,
            selected_book_ids: self.selected_book_ids.clone(),
            shelf_info: self.shelf_info.clone(),
            message: self.operation_message.clone(),
            error: self.operation_error.clone(),
        }
    }

    pub fn load(&mut self) -> &BookshelfState {
        self.load_with_query("")
    }

    /// B 主路径：书架内搜索/筛选只过滤已加载的权威书架数据，不修改持久化数据。
    pub fn load_with_query(&mut self, query: &str) -> &BookshelfState {
        self.filter = ShelfGroupFilter::All;
        self.load_filtered(query)
    }

    /// B 主路径：按分组定位书架书籍，同样支持组内搜索过滤。
    pub fn load_group_with_query(&mut self, group_id: &str, query: &str) -> &BookshelfState {
        self.filter = ShelfGroupFilter::Custom(group_id.to_string());
        self.load_filtered(query)
    }

    pub fn load_default_with_query(&mut self, query: &str) -> &BookshelfState {
        self.filter = ShelfGroupFilter::Default;
        self.load_filtered(query)
    }

    pub fn load_filter_with_query(
        &mut self,
        filter: ShelfGroupFilter,
        query: &str,
    ) -> &BookshelfState {
        self.filter = filter;
        self.load_filtered(query)
    }

    fn load_filtered(&mut self, query: &str) -> &BookshelfState {
        self.state = BookshelfState::Loading;
        let result = match &self.filter {
            ShelfGroupFilter::All => self.load_bookshelf.execute(),
            ShelfGroupFilter::Default => self.load_group_books.execute_default(),
            ShelfGroupFilter::Custom(group_id) => {
                self.load_group_books.execute(group_id.clone().as_str())
            }
        };
        match result {
            Ok(books) => self.set_filtered(books, query),
            Err(error) => {
                self.visible_ids.clear();
                self.state = BookshelfState::Error(se(&error, "加载书架失败，请稍后重试"));
            }
        }
        &self.state
    }

    fn set_filtered(&mut self, books: Vec<BookSummary>, query: &str) {
        let keyword = query.trim().to_lowercase();
        let filtered: Vec<BookSummary> = if keyword.is_empty() {
            books
        } else {
            books
                .into_iter()
                .filter(|book| {
                    book.name.to_lowercase().contains(&keyword)
                        || book.author.to_lowercase().contains(&keyword)
                        || book.source_name.to_lowercase().contains(&keyword)
                })
                .collect()
        };
        self.visible_ids = filtered.iter().map(|book| book.id.clone()).collect();
        // 已选中但不再可见的书不再保留，避免隐式批量操作。
        self.selected_book_ids
            .retain(|id| self.visible_ids.contains(id));
        if filtered.is_empty() {
            self.state = BookshelfState::Empty;
        } else {
            self.state = BookshelfState::Ready(filtered);
        }
    }

    // ---- 分组管理 ----
    pub fn create_group(&mut self, name: &str, now_ms: i64) -> Result<BookGroup, ReadingError> {
        self.clear_operation_feedback();
        match self.create_group.execute(name, now_ms) {
            Ok(group) => {
                if let Err(error) = self.refresh_summaries() {
                    self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                }
                self.operation_message = Some(format!("已新建分组「{}」", group.name));
                Ok(group)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn rename_group(
        &mut self,
        group_id: &str,
        name: &str,
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        self.clear_operation_feedback();
        match self.rename_group.execute(group_id, name, now_ms) {
            Ok(changed) => {
                if changed {
                    if let Err(error) = self.refresh_summaries() {
                        self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                    }
                    self.operation_message = Some("已更新分组名称".into());
                }
                Ok(changed)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    /// 将自定义分组上移/下移一位；仅允许移动自定义分组。
    pub fn move_group(
        &mut self,
        group_id: &str,
        offset: i32,
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        self.clear_operation_feedback();
        let custom_ids: Vec<String> = self
            .summaries
            .iter()
            .filter(|summary| !summary.is_builtin)
            .filter_map(|summary| summary.id.clone())
            .collect();
        let Some(index) = custom_ids.iter().position(|id| id == group_id) else {
            let error = ReadingError::InvalidInput("分组不存在".into());
            self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
            return Err(error);
        };
        let target = index as i32 + offset;
        if target < 0 || target >= custom_ids.len() as i32 {
            self.operation_message = Some("已到分组顺序边界".into());
            return Ok(false);
        }
        let mut reordered = custom_ids.clone();
        reordered.swap(index, target as usize);
        match self.reorder_group_ids(&reordered, now_ms) {
            Ok(changed) => {
                if changed {
                    self.operation_message = Some("已调整分组顺序".into());
                }
                Ok(changed)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn reorder_group_ids(
        &mut self,
        ordered_group_ids: &[String],
        now_ms: i64,
    ) -> Result<bool, ReadingError> {
        self.clear_operation_feedback();
        match self.reorder_groups.execute(ordered_group_ids, now_ms) {
            Ok(changed) => {
                if changed {
                    if let Err(error) = self.refresh_summaries() {
                        self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                    }
                }
                Ok(changed)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn delete_group(&mut self, group_id: &str) -> Result<bool, ReadingError> {
        self.clear_operation_feedback();
        match self.delete_group.execute(group_id) {
            Ok(changed) => {
                if changed {
                    if self.filter.group_id() == Some(group_id) {
                        self.filter = ShelfGroupFilter::All;
                    }
                    if let Err(error) = self.refresh_summaries() {
                        self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                    }
                    self.operation_message = Some("已删除分组，书籍已保留在书架".into());
                }
                Ok(changed)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    // ---- 选择模式与批量操作 ----
    pub fn enter_selection(&mut self) {
        self.clear_operation_feedback();
        self.selection_mode = true;
        self.selected_book_ids.clear();
    }

    pub fn exit_selection(&mut self) {
        self.selection_mode = false;
        self.selected_book_ids.clear();
    }

    pub fn toggle_select(&mut self, book_id: &str) {
        if !self.selection_mode || !self.visible_ids.iter().any(|id| id == book_id) {
            return;
        }
        if !self.selected_book_ids.remove(book_id) {
            self.selected_book_ids.insert(book_id.to_string());
        }
    }

    pub fn select_all(&mut self) {
        if !self.selection_mode {
            return;
        }
        self.selected_book_ids = self.visible_ids.iter().cloned().collect();
    }

    pub fn clear_selection(&mut self) {
        self.selected_book_ids.clear();
    }

    pub fn move_selected(
        &mut self,
        target_group_id: Option<&str>,
        now_ms: i64,
    ) -> Result<usize, ReadingError> {
        self.clear_operation_feedback();
        let ids: Vec<String> = self.selected_book_ids.iter().cloned().collect();
        match self.move_books.execute(&ids, target_group_id, now_ms) {
            Ok(count) => {
                self.selection_mode = false;
                self.selected_book_ids.clear();
                self.operation_message = Some(format!("已移动 {count} 本书"));
                if let Err(error) = self.refresh_summaries() {
                    self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                }
                Ok(count)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn delete_selected(&mut self) -> Result<usize, ReadingError> {
        self.clear_operation_feedback();
        let ids: Vec<String> = self.selected_book_ids.iter().cloned().collect();
        match self.batch_delete.execute(&ids) {
            Ok(count) => {
                self.selection_mode = false;
                self.selected_book_ids.clear();
                self.operation_message = Some(format!("已删除 {count} 本书"));
                if let Err(error) = self.refresh_summaries() {
                    self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                }
                Ok(count)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    /// 仅「全部」筛选、非选择模式可用；失败保留旧书架顺序。
    pub fn drag_reorder(&mut self, source_id: &str, target_id: &str) -> Result<bool, ReadingError> {
        self.clear_operation_feedback();
        if !self.filter.is_all() || self.selection_mode {
            let error = ReadingError::InvalidInput("仅「全部」分组且非选择模式可拖拽排序".into());
            self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
            return Err(error);
        }
        if source_id == target_id {
            return Ok(false);
        }
        let BookshelfState::Ready(books) = &self.state else {
            let error = ReadingError::InvalidInput("当前书架没有可排序的书籍".into());
            self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
            return Err(error);
        };
        let mut ordered: Vec<String> = books
            .iter()
            .filter(|book| book.manual_order < crate::BOOK_PIN_BASE)
            .map(|book| book.id.clone())
            .collect();
        let Some(source_index) = ordered.iter().position(|id| id == source_id) else {
            let error = ReadingError::InvalidInput("置顶书籍不可拖拽跨区排序".into());
            self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
            return Err(error);
        };
        let Some(target_index) = ordered.iter().position(|id| id == target_id) else {
            let error = ReadingError::InvalidInput("拖拽目标不可为置顶书籍".into());
            self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
            return Err(error);
        };
        ordered.remove(source_index);
        // 拖到目标位置：源书占据目标书原槽位（向后拖时移除源书后目标左移一位，因此仍插在 target_index）。
        let insert_at = target_index.min(ordered.len());
        ordered.insert(insert_at, source_id.to_string());
        match self.reorder_shelf.execute(&ordered) {
            Ok(changed) => {
                if changed {
                    self.operation_message = Some("已保存书架顺序".into());
                }
                Ok(changed)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    // ---- 书籍信息 ----
    pub fn load_shelf_book_info(&mut self, book_id: &str) -> Result<ShelfBookInfo, ReadingError> {
        self.clear_operation_feedback();
        match self.load_shelf_info.execute(book_id) {
            Ok(info) => {
                self.shelf_info = Some(info.clone());
                Ok(info)
            }
            Err(error) => {
                self.operation_error = Some(se(&error, "书架操作失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn clear_shelf_info(&mut self) {
        self.shelf_info = None;
    }
}
