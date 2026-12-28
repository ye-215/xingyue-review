use crate::{
    AddBookByUrl, AddBookByUrlResult, ImportLocalTxtBook, ImportLocalTxtResult, ReadingError,
};

use super::state::BookImportState;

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

    pub fn import_txt(
        &mut self,
        file_path: &str,
        now_ms: i64,
    ) -> Result<ImportLocalTxtResult, ReadingError> {
        self.message = None;
        self.last_error = None;
        match self.import_txt.execute(file_path, now_ms) {
            Ok(result) => {
                self.message = Some(format!(
                    "已导入《{}》：{} 章 · {} · {}",
                    result.book_name, result.chapter_count, result.encoding, result.rule_name
                ));
                self.last_error = None;
                Ok(result)
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "导入本地书籍失败，请稍后重试",
                ));
                Err(error)
            }
        }
    }

    pub fn add_by_url(
        &mut self,
        url: &str,
        now_ms: i64,
    ) -> Result<AddBookByUrlResult, ReadingError> {
        self.message = None;
        self.last_error = None;
        match self.add_by_url.execute(url, now_ms) {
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
                Ok(result)
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "添加 URL 书籍失败，请稍后重试",
                ));
                Err(error)
            }
        }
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
