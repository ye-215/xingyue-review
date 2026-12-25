use thiserror::Error;
use xy_reader_core::SourceFailure;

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
    pub(crate) fn into_reading_error(self) -> xy_reader_core::ReadingError {
        use xy_reader_core::ReadingError;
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

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_core::{ReadingError, SourceErrorKind, SourceFailure};

    #[test]
    fn source_failure_keeps_structured_context_when_mapped_to_reading_error() {
        let failure = SourceFailure::new(
            SourceErrorKind::Rule,
            "toc",
            "https://example.test",
            "示例源",
            "目录规则失败",
        )
        .with_field(Some("chapterList".into()))
        .with_rule(Some("class.chapter-list@a@href".into()))
        .with_response_snippet(Some("x".repeat(3000)));
        assert_eq!(
            failure.response_snippet.as_ref().unwrap().chars().count(),
            2048
        );
        let mapped = DataError::SourceFailure(failure.clone()).into_reading_error();
        match mapped {
            ReadingError::SourceFailed { failure: actual } => {
                assert_eq!(actual, failure);
                assert_eq!(actual.kind, SourceErrorKind::Rule);
                assert_eq!(actual.field.as_deref(), Some("chapterList"));
            }
            other => panic!("expected SourceFailed, got {other:?}"),
        }
    }

    #[test]
    fn legacy_string_source_error_stays_content_unavailable() {
        let mapped = DataError::Source("旧文案".into()).into_reading_error();
        assert!(matches!(mapped, ReadingError::ContentUnavailable(message) if message == "旧文案"));
    }
}
