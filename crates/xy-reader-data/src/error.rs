pub use xy_reader_model::DataError;

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_model::{ReadingError, SourceErrorKind, SourceFailure};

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
