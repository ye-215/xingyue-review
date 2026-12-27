use crate::ReadingError;

const MAX_INVALID_INPUT_CHARS: usize = 120;
const MAX_CONTENT_REASON_CHARS: usize = 80;

/// 动作级安全中文错误文案（GAP-011）：UI 只接收面向用户的中文提示或动作级兜底，
/// 不直接展示 `ReadingError` 的英文前缀、存储/SQL、规则或完整 URL 等技术细节。
///
/// - `SourceFailed` 继续复用结构化 `SourceFailure::user_message`（只按失败类型给友好文案）。
/// - `InvalidInput` / `ContentUnavailable` 仅在细节是短中文且不含协议 URL/控制符时保留。
/// - 其余技术或非特异性错误统一回落为调用方提供的动作级中文兜底，并把原始错误只写入 stderr 诊断日志。
pub fn safe_error_text(error: &ReadingError, fallback: &str) -> String {
    match error {
        ReadingError::SourceFailed { failure } => failure.user_message(),
        ReadingError::BookNotFound(_) => "书籍或书源不存在，请刷新后重试".to_string(),
        ReadingError::InvalidInput(detail) => keep_safe_reason_or_fallback(
            detail,
            MAX_INVALID_INPUT_CHARS,
            fallback,
            error,
            "invalid_input",
        ),
        ReadingError::ContentUnavailable(detail) => keep_safe_reason_or_fallback(
            detail,
            MAX_CONTENT_REASON_CHARS,
            fallback,
            error,
            "content_unavailable",
        ),
        ReadingError::ChapterNotFound(_)
        | ReadingError::EmptyBook(_)
        | ReadingError::LayoutFailed(_)
        | ReadingError::Storage(_)
        | ReadingError::SubscriptionSourceNotFound(_)
        | ReadingError::SubscriptionArticleNotFound(_)
        | ReadingError::RuleFailed { .. } => {
            eprintln!("[xy-reader-app] 用户提示使用动作级兜底：{error}");
            fallback.to_string()
        }
    }
}

fn keep_safe_reason_or_fallback(
    detail: &str,
    max_chars: usize,
    fallback: &str,
    error: &ReadingError,
    tag: &str,
) -> String {
    let trimmed = detail.trim();
    if is_safe_chinese_reason(trimmed, max_chars) {
        trimmed.to_string()
    } else {
        eprintln!("[xy-reader-app] {tag} 细节不适合直接展示，已回落动作级文案：{error}");
        fallback.to_string()
    }
}

/// 细节必须是短中文、无换行/控制符，且不携带协议 URL（避免把请求或本地路径暴露给 UI）。
fn is_safe_chinese_reason(text: &str, max_chars: usize) -> bool {
    !text.is_empty()
        && text.chars().count() <= max_chars
        && text.chars().any(is_cjk)
        && !text.chars().any(char::is_control)
        && !text.contains("://")
        && !text.contains("file:/")
}

fn is_cjk(ch: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&ch) || ('\u{3400}'..='\u{4dbf}').contains(&ch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DictionaryRuleFailure, ReadingError, SourceErrorKind, SourceFailure};

    #[test]
    fn source_failed_uses_structured_friendly_message_without_leaking_details() {
        let failure = SourceFailure::new(
            SourceErrorKind::Script,
            "search",
            "https://example.test",
            "示例源",
            "TypeError: token=secret",
        )
        .with_response_snippet(Some("<html>SECRET</html>".into()));
        let text = safe_error_text(&ReadingError::SourceFailed { failure }, "请稍后重试");
        assert!(text.contains("示例源"));
        assert!(text.contains("书源脚本执行失败"));
        assert!(!text.contains("secret"));
        assert!(!text.contains("SECRET"));
        assert!(!text.contains("https://"));
    }

    #[test]
    fn safe_chinese_invalid_input_is_kept_and_unsafe_details_fall_back() {
        let group = ReadingError::InvalidInput("分组名称不能超过 12 个字".into());
        assert_eq!(
            safe_error_text(&group, "请稍后重试"),
            "分组名称不能超过 12 个字"
        );
        for error in [
            ReadingError::InvalidInput("invalid input: book_id=abc".into()),
            ReadingError::InvalidInput("分组失败：https://example.test/a".into()),
            ReadingError::InvalidInput("分组名称\n被截断".into()),
            ReadingError::InvalidInput("分".repeat(MAX_INVALID_INPUT_CHARS + 1)),
        ] {
            assert_eq!(
                safe_error_text(&error, "请稍后重试"),
                "请稍后重试",
                "{error}"
            );
        }
    }

    #[test]
    fn safe_chinese_content_unavailable_is_kept_and_technical_details_fall_back() {
        assert_eq!(
            safe_error_text(
                &ReadingError::ContentUnavailable("该源未配置发现入口".into()),
                "请稍后重试"
            ),
            "该源未配置发现入口"
        );
        for error in [
            ReadingError::ContentUnavailable("chapter content unavailable: fixture://a".into()),
            ReadingError::ContentUnavailable("读取 https://example.test/chapter 失败".into()),
            ReadingError::ContentUnavailable("章节".repeat(MAX_CONTENT_REASON_CHARS)),
        ] {
            assert_eq!(
                safe_error_text(&error, "请稍后重试"),
                "请稍后重试",
                "{error}"
            );
        }
    }

    #[test]
    fn not_found_and_technical_errors_use_fixed_or_action_fallback() {
        assert_eq!(
            safe_error_text(&ReadingError::BookNotFound("book-1".into()), "请稍后重试"),
            "书籍或书源不存在，请刷新后重试"
        );
        let technical = [
            ReadingError::ChapterNotFound("ch-1".into()),
            ReadingError::EmptyBook("book-1".into()),
            ReadingError::LayoutFailed("no line box".into()),
            ReadingError::Storage("SQLITE_BUSY: database is locked".into()),
            ReadingError::SubscriptionSourceNotFound("src-1".into()),
            ReadingError::SubscriptionArticleNotFound("article-1".into()),
            ReadingError::RuleFailed {
                failures: Vec::<DictionaryRuleFailure>::new(),
            },
        ];
        for error in technical {
            let text = safe_error_text(&error, "操作失败，请稍后重试");
            assert_eq!(text, "操作失败，请稍后重试", "{error}");
        }
    }
}
