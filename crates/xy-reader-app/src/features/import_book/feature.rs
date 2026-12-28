use crate::{
    AddBookByUrl, AddBookByUrlResult, ImportLocalTxtBook, ImportLocalTxtResult, ReadingError,
};

use super::state::BookImportState;

/// 后台本地 TXT 导入任务：只复制 UseCase 并行执行，不读写 Feature/UI 状态。
pub struct ImportLocalTxtTask {
    import: ImportLocalTxtBook,
    file_path: String,
    now_ms: i64,
}

impl ImportLocalTxtTask {
    pub fn run(self) -> Result<ImportLocalTxtResult, ReadingError> {
        self.import.execute(&self.file_path, self.now_ms)
    }
}

/// 后台 URL 添加任务：解析书籍页/目录（可能网络 IO）并加入书架。
pub struct AddBookByUrlTask {
    add: AddBookByUrl,
    url: String,
    now_ms: i64,
}

impl AddBookByUrlTask {
    pub fn run(self) -> Result<AddBookByUrlResult, ReadingError> {
        self.add.execute(&self.url, self.now_ms)
    }
}

/// 书籍导入状态机：本地 TXT 导入与按 URL 添加共用提示/错误出口。
pub struct BookImportFeature {
    import_txt: ImportLocalTxtBook,
    add_by_url: AddBookByUrl,
    message: Option<String>,
    last_error: Option<String>,
}

impl BookImportFeature {
    pub fn new(import_txt: ImportLocalTxtBook, add_by_url: AddBookByUrl) -> Self {
        Self {
            import_txt,
            add_by_url,
            message: None,
            last_error: None,
        }
    }

    /// 开始本地导入前清旧反馈并返回后台任务（Binder 负责 busy/防重/代次）。
    pub fn prepare_import_txt(&mut self, file_path: &str, now_ms: i64) -> ImportLocalTxtTask {
        self.clear_message();
        ImportLocalTxtTask {
            import: self.import_txt.clone(),
            file_path: file_path.trim().to_string(),
            now_ms,
        }
    }

    pub fn apply_import_txt_result(
        &mut self,
        result: &Result<ImportLocalTxtResult, ReadingError>,
    ) -> BookImportState {
        match result {
            Ok(result) => {
                let skipped = if result.skipped_rules.is_empty() {
                    String::new()
                } else {
                    format!("；已跳过 {} 条无效目录规则", result.skipped_rules.len())
                };
                self.message = Some(format!(
                    "已导入《{}》：{} 章 · {} · {}{}",
                    result.book_name,
                    result.chapter_count,
                    result.encoding,
                    result.rule_name,
                    skipped
                ));
                self.last_error = None;
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(
                    error,
                    "导入本地书籍失败，请稍后重试",
                ));
            }
        }
        self.snapshot()
    }

    pub fn import_txt(
        &mut self,
        file_path: &str,
        now_ms: i64,
    ) -> Result<ImportLocalTxtResult, ReadingError> {
        let task = self.prepare_import_txt(file_path, now_ms);
        let result = task.run();
        self.apply_import_txt_result(&result);
        result
    }

    /// 开始 URL 添加前清旧反馈并返回后台任务。
    pub fn prepare_add_by_url(&mut self, url: &str, now_ms: i64) -> AddBookByUrlTask {
        self.clear_message();
        AddBookByUrlTask {
            add: self.add_by_url.clone(),
            url: url.trim().to_string(),
            now_ms,
        }
    }

    pub fn apply_add_by_url_result(
        &mut self,
        result: &Result<AddBookByUrlResult, ReadingError>,
    ) -> BookImportState {
        match result {
            Ok(result) => {
                self.message = Some(if result.created {
                    format!(
                        "已添加《{}》：{} 章",
                        result.book_name, result.chapter_count
                    )
                } else {
                    format!("《{}》已在书架，目录已更新", result.book_name)
                });
                self.last_error = None;
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(
                    error,
                    "添加 URL 书籍失败，请稍后重试",
                ));
            }
        }
        self.snapshot()
    }

    pub fn add_by_url(
        &mut self,
        url: &str,
        now_ms: i64,
    ) -> Result<AddBookByUrlResult, ReadingError> {
        let task = self.prepare_add_by_url(url, now_ms);
        let result = task.run();
        self.apply_add_by_url_result(&result);
        result
    }

    /// 后台任务无法提交时复位 busy 并给出可读错误，避免永久 loading。
    pub fn fail_task(&mut self, message: &str) -> BookImportState {
        self.message = None;
        self.last_error = Some(message.to_string());
        self.snapshot()
    }

    pub fn clear_message(&mut self) {
        self.message = None;
        self.last_error = None;
    }

    pub fn snapshot(&self) -> BookImportState {
        BookImportState {
            message: self.message.clone(),
            error: self.last_error.clone(),
        }
    }
}
