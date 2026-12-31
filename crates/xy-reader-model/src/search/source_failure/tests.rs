use super::*;

use super::*;

#[test]
fn truncates_snippet_by_chars_not_bytes() {
    let raw = "剑".repeat(MAX_SOURCE_SNIPPET_CHARS + 5);
    let truncated = truncate_snippet(&raw);
    assert_eq!(truncated.chars().count(), MAX_SOURCE_SNIPPET_CHARS);
    assert!(truncated.chars().all(|ch| ch == '剑'));
}

#[test]
fn failure_defaults_and_display_keep_source_and_stage() {
    let network = SourceFailure::new(
        SourceErrorKind::Network,
        "search",
        "https://example.test",
        "示例源",
        "连接失败",
    );
    assert!(network.retryable);
    assert!(!network.timed_out);
    assert_eq!(network.to_string(), "示例源（search）：连接失败");

    let rule = SourceFailure::new(
        SourceErrorKind::Rule,
        "toc",
        "https://example.test",
        "",
        "目录规则无结果",
    );
    assert!(!rule.retryable);
    assert_eq!(
        rule.to_string(),
        "https://example.test（toc）：目录规则无结果"
    );

    let timeout = SourceFailure::new(
        SourceErrorKind::Timeout,
        "content",
        "https://example.test",
        "示例源",
        "请求超时",
    );
    assert!(timeout.retryable);
    assert!(timeout.timed_out);
}

#[test]
fn legacy_failure_json_defaults_diagnostic_fields() {
    let json = r#"{
        "kind":"timeout","stage":"search","field":null,"rule":null,
        "source_key":"https://example.test","source_name":"示例源",
        "request":null,"message":"请求超时","retryable":true,
        "timed_out":true,"response_snippet":null
    }"#;
    let failure: SourceFailure = serde_json::from_str(json).expect("legacy failure");
    assert_eq!(failure.timeout_stage, None);
    assert_eq!(failure.elapsed_ms, None);
    assert_eq!(failure.rule_fragment, None);
}

#[test]
fn diagnostic_builders_keep_timeout_stage_elapsed_and_truncated_rule_fragment() {
    let long_rule = "规".repeat(MAX_RULE_FRAGMENT_CHARS + 3);
    let failure = SourceFailure::new(
        SourceErrorKind::Timeout,
        "search",
        "https://example.test",
        "示例源",
        "请求超时",
    )
    .with_timeout_stage(Some(SearchTimeoutStage::SourceBudget))
    .with_elapsed_ms(Some(60_000))
    .with_rule_fragment(Some(long_rule));
    assert_eq!(
        failure.timeout_stage,
        Some(SearchTimeoutStage::SourceBudget)
    );
    assert_eq!(failure.elapsed_ms, Some(60_000));
    assert_eq!(
        failure
            .rule_fragment
            .as_deref()
            .map(str::chars)
            .map(|c| c.count()),
        Some(MAX_RULE_FRAGMENT_CHARS)
    );
}

#[test]
fn request_diagnostics_drop_query_userinfo_and_overlong_text() {
    let long = format!(
        "https://user:secret@example.test/path?token=secret#frag{}",
        "x".repeat(600)
    );
    let failure = SourceFailure::new(
        SourceErrorKind::Network,
        "search",
        "https://example.test",
        "示例源",
        "连接失败",
    )
    .with_request(Some(long));
    let request = failure.request.expect("request");
    assert_eq!(request, "https://***@example.test/path");
    assert!(!request.contains("secret"));
    let long_path = format!("https://example.test/{}", "y".repeat(600));
    let mapped = SourceFailure::new(
        SourceErrorKind::Network,
        "search",
        "https://example.test",
        "示例源",
        "连接失败",
    )
    .with_request(Some(long_path));
    assert_eq!(
        mapped.request.as_deref().map(str::chars).map(|c| c.count()),
        Some(MAX_REQUEST_FRAGMENT_CHARS)
    );
}

#[test]
fn user_message_is_kind_friendly_and_never_leaks_snippet_or_raw_message() {
    let mut failure = SourceFailure::new(
        SourceErrorKind::Script,
        "content",
        "https://example.test",
        "示例源",
        "TypeError: secret-token=abc",
    )
    .with_response_snippet(Some("<html>SECRET_BODY</html>".into()));
    let text = failure.user_message();
    assert!(text.contains("示例源"));
    assert!(text.contains("书源脚本执行失败"));
    assert!(!text.contains("正文"));
    assert!(!text.contains("SECRET_BODY"));
    assert!(!text.contains("secret-token"));
    failure.kind = SourceErrorKind::Timeout;
    assert!(failure.user_message().contains("请求超时"));
    failure.kind = SourceErrorKind::Network;
    assert!(failure.user_message().contains("网络连接失败"));
}

#[test]
fn challenge_and_rate_limited_have_stable_kinds_retryability_and_friendly_messages() {
    assert_eq!(SourceErrorKind::Challenge.as_str(), "challenge");
    assert_eq!(SourceErrorKind::RateLimited.as_str(), "rate_limited");
    let challenge = SourceFailure::new(
        SourceErrorKind::Challenge,
        "search",
        "https://example.test",
        "示例源",
        "http_challenge: status 403 secret",
    );
    assert!(!challenge.retryable);
    assert!(!challenge.timed_out);
    let text = challenge.user_message();
    assert!(text.contains("示例源"));
    assert!(text.contains("验证"));
    assert!(!text.contains("secret"));
    let limited = SourceFailure::new(
        SourceErrorKind::RateLimited,
        "search",
        "https://example.test",
        "示例源",
        "Retry-After: 3",
    );
    assert!(limited.retryable);
    let text = limited.user_message();
    assert!(text.contains("请求过于频繁"));
    assert!(!text.contains("Retry-After"));
    // 序列化名遵循 snake_case 稳定契约
    assert_eq!(
        serde_json::to_string(&SourceErrorKind::RateLimited).unwrap(),
        "\"rate_limited\""
    );
}
