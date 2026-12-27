use crate::{
    safe_error_text, AddBookResult, AddBookToShelf, BookDetail, LoadBookDetail,
    LoadBookDetailForBook, ReadingError, UpdateCatalog, UpdateCatalogResult,
};

/// 在线详情加载任务（只持有 Core 用例与详情键）。
pub struct DetailLoadTask {
    load_detail: LoadBookDetail,
    detail_key: String,
}

impl DetailLoadTask {
    pub fn run(self) -> Result<BookDetail, ReadingError> {
        self.load_detail.execute(&self.detail_key)
    }
}

/// 在线目录刷新任务（写库与发现源抓取都在后台线程完成）。
pub struct DetailCatalogTask {
    update_catalog: UpdateCatalog,
    book_id: String,
    now_ms: i64,
}

impl DetailCatalogTask {
    pub fn run(self) -> Result<UpdateCatalogResult, ReadingError> {
        self.update_catalog.execute(&self.book_id, self.now_ms)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum BookDetailState {
    Idle,
    Loading,
    Ready(BookDetail),
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookDetailActionState {
    Idle,
    Adding,
    Added(AddBookResult),
    Updating,
    Updated(UpdateCatalogResult),
    Error(String),
}

pub struct BookDetailFeature {
    load_detail: LoadBookDetail,
    load_for_book: LoadBookDetailForBook,
    add_book: AddBookToShelf,
    update_catalog: UpdateCatalog,
    state: BookDetailState,
    action: BookDetailActionState,
}

impl BookDetailFeature {
    pub fn new(
        load_detail: LoadBookDetail,
        load_for_book: LoadBookDetailForBook,
        add_book: AddBookToShelf,
        update_catalog: UpdateCatalog,
    ) -> Self {
        Self {
            load_detail,
            load_for_book,
            add_book,
            update_catalog,
            state: BookDetailState::Idle,
            action: BookDetailActionState::Idle,
        }
    }

    pub fn state(&self) -> &BookDetailState {
        &self.state
    }

    pub fn action(&self) -> &BookDetailActionState {
        &self.action
    }

    pub fn prepare_load(&mut self, detail_key: &str) -> DetailLoadTask {
        self.state = BookDetailState::Loading;
        self.action = BookDetailActionState::Idle;
        DetailLoadTask {
            load_detail: self.load_detail.clone(),
            detail_key: detail_key.to_string(),
        }
    }

    pub fn apply_load_result(
        &mut self,
        result: Result<BookDetail, ReadingError>,
    ) -> &BookDetailState {
        match result {
            Ok(detail) => self.state = BookDetailState::Ready(detail),
            Err(error) => {
                self.state = BookDetailState::Error(safe_error_text(&error, "请稍后重试"))
            }
        }
        &self.state
    }

    pub fn load(&mut self, detail_key: &str) -> &BookDetailState {
        let task = self.prepare_load(detail_key);
        let result = task.run();
        self.apply_load_result(result)
    }

    /// 从书架权威数据加载详情（首页/最近阅读入口，不依赖网络发现源）。
    pub fn load_for_book(&mut self, book_id: &str) -> &BookDetailState {
        self.state = BookDetailState::Loading;
        self.action = BookDetailActionState::Idle;
        match self.load_for_book.execute(book_id) {
            Ok(detail) => self.state = BookDetailState::Ready(detail),
            Err(error) => {
                self.state = BookDetailState::Error(safe_error_text(&error, "请稍后重试"))
            }
        }
        &self.state
    }

    pub fn add_to_shelf(&mut self, now_ms: i64) -> &BookDetailActionState {
        self.add_to_shelf_in_group("", now_ms)
    }

    pub fn add_to_shelf_in_group(
        &mut self,
        group_name: &str,
        now_ms: i64,
    ) -> &BookDetailActionState {
        let BookDetailState::Ready(detail) = &self.state else {
            return self.fail("请先加载书籍详情");
        };
        self.action = BookDetailActionState::Adding;
        let group = Some(group_name).filter(|name| !name.trim().is_empty());
        match self.add_book.execute_with_group(detail, group, now_ms) {
            Ok(result) => self.action = BookDetailActionState::Added(result),
            Err(error) => {
                self.action = BookDetailActionState::Error(safe_error_text(&error, "请稍后重试"))
            }
        }
        &self.action
    }

    pub fn prepare_update_catalog(&mut self, book_id: &str, now_ms: i64) -> DetailCatalogTask {
        self.action = BookDetailActionState::Updating;
        DetailCatalogTask {
            update_catalog: self.update_catalog.clone(),
            book_id: book_id.to_string(),
            now_ms,
        }
    }

    pub fn apply_update_catalog_result(
        &mut self,
        result: Result<UpdateCatalogResult, ReadingError>,
    ) -> &BookDetailActionState {
        match result {
            Ok(result) => self.action = BookDetailActionState::Updated(result),
            Err(error) => {
                self.action = BookDetailActionState::Error(safe_error_text(&error, "请稍后重试"))
            }
        }
        &self.action
    }

    pub fn update_catalog(&mut self, book_id: &str, now_ms: i64) -> &BookDetailActionState {
        let task = self.prepare_update_catalog(book_id, now_ms);
        let result = task.run();
        self.apply_update_catalog_result(result)
    }

    fn fail(&mut self, message: &str) -> &BookDetailActionState {
        self.action = BookDetailActionState::Error(message.to_string());
        &self.action
    }
}
