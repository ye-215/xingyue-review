use thiserror::Error;

use crate::dictionary::DictionaryRuleFailure;
use crate::search::SourceFailure;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ReadingError {
    #[error("book not found: {0}")]
    BookNotFound(String),
    #[error("chapter not found: {0}")]
    ChapterNotFound(String),
    #[error("book has no readable chapters: {0}")]
    EmptyBook(String),
    #[error("chapter content unavailable: {0}")]
    ContentUnavailable(String),
    #[error("chapter layout failed: {0}")]
    LayoutFailed(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("subscription source not found: {0}")]
    SubscriptionSourceNotFound(String),
    #[error("subscription article not found: {0}")]
    SubscriptionArticleNotFound(String),
    #[error("dictionary rules failed: {failures:?}")]
    RuleFailed {
        failures: Vec<DictionaryRuleFailure>,
    },
    #[error("source failed: {failure}")]
    SourceFailed { failure: SourceFailure },
}

impl ReadingError {
    /// 面向 UI/Toast 的统一文案：`SourceFailed` 仅按 `kind` 给出友好提示，不暴露规则、请求或响应摘要。
    pub fn user_message(&self) -> String {
        match self {
            ReadingError::SourceFailed { failure } => failure.user_message(),
            other => other.to_string(),
        }
    }
}

/// 数据/适配器边界错误（M5-2 起由 model 定义，data 重导出以保持调用面）。
#[derive(Debug, Error)]
pub enum DataError {
    #[error("storage error: {0}")]
    Storage(String),
    #[error("blob error: {0}")]
    Blob(String),
    #[error("content source error: {0}")]
    Source(String),
    #[error("source failure: {0}")]
    SourceFailure(SourceFailure),
    #[error("invalid data: {0}")]
    Invalid(String),
}

impl DataError {
    /// 保留底层错误语义：存储/invalid 输入仍可区分，结构化源失败保持 `SourceFailed`，
    /// 其余内容与文件错误归为内容不可用。
    pub fn into_reading_error(self) -> ReadingError {
        match self {
            Self::Storage(message) => ReadingError::Storage(message),
            Self::SourceFailure(failure) => ReadingError::SourceFailed { failure },
            Self::Blob(message) | Self::Source(message) => {
                ReadingError::ContentUnavailable(message)
            }
            Self::Invalid(message) => ReadingError::InvalidInput(message),
        }
    }
}
