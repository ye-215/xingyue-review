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
