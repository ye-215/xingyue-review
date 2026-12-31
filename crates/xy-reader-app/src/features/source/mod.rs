mod check;
use crate::{
    BookSourceEdit, BookSourceImportSummary, BookSourceListItem, BookSourceRuleEdit,
    ImportBookSources, ListBookSources, ReadingError, UpdateBookSource,
};
pub use check::{SourceCheckFeature, SourceCheckLimits, SourceCheckState, SourceCheckTask};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookSourceStatus {
    Idle,
    Loading,
    Ready,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceUiItem {
    pub index: i32,
    pub name: String,
    pub source_type_label: String,
    pub source_url: String,
    pub is_enabled: bool,
    pub is_explore_enabled: bool,
    pub group_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSourceState {
    pub status: BookSourceStatus,
    pub items: Vec<BookSourceUiItem>,
    pub summary_text: Option<String>,
    pub error: Option<String>,
}

pub struct BookSourceFeature {
    list_sources: ListBookSources,
    import_sources: ImportBookSources,
    update_source: UpdateBookSource,
    items: Vec<BookSourceListItem>,
    status: BookSourceStatus,
    summary_text: Option<String>,
    last_error: Option<String>,
}

impl BookSourceFeature {
    pub fn new(
        list_sources: ListBookSources,
        import_sources: ImportBookSources,
        update_source: UpdateBookSource,
    ) -> Self {
        Self {
            list_sources,
            import_sources,
            update_source,
            items: Vec::new(),
            status: BookSourceStatus::Idle,
            summary_text: None,
            last_error: None,
        }
    }

    pub fn status(&self) -> &BookSourceStatus {
        &self.status
    }

    pub fn items(&self) -> &[BookSourceListItem] {
        &self.items
    }

    pub fn summary_text(&self) -> Option<&str> {
        self.summary_text.as_deref()
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    /// 清除上一次导入/写入失败留下的错误，避免关闭弹窗或切换书源后被旧错误重新投影。
    pub fn clear_error(&mut self) {
        self.last_error = None;
        if self.status == BookSourceStatus::Error {
            self.status = BookSourceStatus::Ready;
        }
    }

    pub fn load(&mut self) -> BookSourceState {
        self.status = BookSourceStatus::Loading;
        match self.list_sources.execute() {
            Ok(items) => {
                self.items = items;
                self.status = BookSourceStatus::Ready;
                self.last_error = None;
            }
            Err(error) => {
                self.status = BookSourceStatus::Error;
                self.last_error = Some(load_error_message(&error));
            }
        }
        self.snapshot()
    }

    pub fn import_json(
        &mut self,
        json: &str,
        now_ms: i64,
    ) -> Result<BookSourceImportSummary, ReadingError> {
        let outcome = self.import_sources.execute(json, now_ms);
        self.apply_import_result(outcome)
    }

    /// XY-PLAN-023 Wave 1：克隆可后台执行的导入用例（只持 Arc 端口，不持 Feature/Host）。
    pub fn import_task(&self) -> ImportBookSources {
        self.import_sources.clone()
    }

    /// UI 线程应用后台导入结果：成功刷新列表，失败记录安全中文错误并保留原输入。
    pub fn apply_import_result(
        &mut self,
        outcome: Result<BookSourceImportSummary, ReadingError>,
    ) -> Result<BookSourceImportSummary, ReadingError> {
        match outcome {
            Ok(summary) => {
                self.summary_text = Some(summary.message());
                self.last_error = None;
                self.reload_after_write();
                Ok(summary)
            }
            Err(error) => {
                self.status = BookSourceStatus::Error;
                self.last_error = Some(import_error_message(&error));
                Err(error)
            }
        }
    }

    pub fn update_source(
        &mut self,
        edit: &BookSourceEdit,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        match self.update_source.execute(edit, now_ms) {
            Ok(()) => {
                self.summary_text = Some(format!("已保存书源「{}」", edit.name.trim()));
                self.last_error = None;
                self.reload_after_write();
                Ok(())
            }
            Err(error) => {
                self.status = BookSourceStatus::Error;
                self.last_error = Some(update_error_message(&error));
                Err(error)
            }
        }
    }

    pub fn update_source_with_rules(
        &mut self,
        edit: &BookSourceEdit,
        rules: &BookSourceRuleEdit,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        match self.update_source.execute_with_rules(edit, rules, now_ms) {
            Ok(()) => {
                self.summary_text = Some(format!("已保存书源「{}」", edit.name.trim()));
                self.last_error = None;
                self.reload_after_write();
                Ok(())
            }
            Err(error) => {
                self.status = BookSourceStatus::Error;
                self.last_error = Some(update_error_message(&error));
                Err(error)
            }
        }
    }

    fn reload_after_write(&mut self) {
        match self.list_sources.execute() {
            Ok(items) => {
                self.items = items;
                self.status = BookSourceStatus::Ready;
            }
            Err(error) => {
                self.status = BookSourceStatus::Error;
                self.last_error = Some(load_error_message(&error));
            }
        }
    }

    pub fn snapshot(&self) -> BookSourceState {
        let items = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| BookSourceUiItem {
                index: index as i32,
                name: item.source.name.clone(),
                source_type_label: item.source.source_type.label().to_string(),
                source_url: item.source.source_url.clone(),
                is_enabled: item.source.is_enabled,
                is_explore_enabled: item.source.is_explore_enabled,
                group_text: item.group_names.join(" / "),
            })
            .collect();
        BookSourceState {
            status: self.status,
            items,
            summary_text: self.summary_text.clone(),
            error: self.last_error.clone(),
        }
    }
}

/// 加载/写后重载失败：UI 只显示通用中文提示，原始错误写日志便于诊断。
fn load_error_message(error: &ReadingError) -> String {
    eprintln!("book source load failed: {error}");
    "加载书源失败，请稍后重试".into()
}

/// 导入失败：领域校验保留中文原因；存储/未知错误统一安全提示，不暴露内部前缀或 SQL。
fn import_error_message(error: &ReadingError) -> String {
    match error {
        ReadingError::InvalidInput(detail) => detail.clone(),
        _ => "导入书源失败，请稍后重试".into(),
    }
}

/// 保存失败：领域校验保留中文原因；存储/未知错误统一安全提示，SQLite 细节只在 Binder 日志中记录。
fn update_error_message(error: &ReadingError) -> String {
    match error {
        ReadingError::InvalidInput(detail) => detail.clone(),
        _ => "保存书源失败，请稍后重试".into(),
    }
}
