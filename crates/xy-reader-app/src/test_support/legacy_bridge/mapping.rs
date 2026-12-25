//! 新基线 `BookSource` → 旧 `xy_domain::BookSource` 的纯转换，以及 `detail_key` 编解码。
//!
//! 所有旧类型只在本模块/适配器内部出现，不得外泄到 Core/Feature/UI。

use xy_domain::BookSource as LegacyBookSource;
use xy_reader_model::{BookSource, BookSourceType, SourceErrorKind, SourceFailure};

/// 夹具/示例源前缀：在线适配器不接管，交由 Host 双轨路由。
pub const FIXTURE_PREFIX: &str = "fixture://";

pub(crate) fn is_fixture_key(key: &str) -> bool {
    key.trim().starts_with(FIXTURE_PREFIX)
}

/// Legado `bookSourceType` 数值映射（以 `BookSourceType::from_legado_code` 为准）：
/// 0 文本、1 音频、2 图片、3 视频、4 其他（含 RSS）。
pub(crate) fn legado_source_type(source_type: BookSourceType) -> i32 {
    match source_type {
        BookSourceType::Text => 0,
        BookSourceType::Audio => 1,
        BookSourceType::Image => 2,
        BookSourceType::Video => 3,
        BookSourceType::Rss | BookSourceType::Other => 4,
    }
}

fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// 转换新书源为旧引擎结构。空地址/空名称直接返回结构化 `Unsupported` 失败；
/// 非文本书源由端口在调用前用 [`ensure_text_source`] 显式拒绝。
pub(crate) fn to_legacy_source(source: &BookSource) -> Result<LegacyBookSource, SourceFailure> {
    let url = source.source_url.trim();
    let name = source.name.trim();
    if url.is_empty() || name.is_empty() {
        return Err(SourceFailure::new(
            SourceErrorKind::Unsupported,
            "source",
            source.source_url.clone(),
            source.name.clone(),
            "书源地址或名称不能为空",
        )
        .with_field(Some(if url.is_empty() {
            "sourceUrl".to_string()
        } else {
            "name".to_string()
        })));
    }
    Ok(LegacyBookSource {
        url: url.to_string(),
        name: name.to_string(),
        group_name: None,
        source_type: legado_source_type(source.source_type),
        enabled: source.is_enabled,
        enabled_explore: source.is_explore_enabled,
        enabled_cookie_jar: source.is_cookie_jar_enabled,
        sort_order: source.manual_order,
        header_json: source.header_json.clone().unwrap_or_default(),
        login_url: None,
        login_ui: None,
        login_check_js: None,
        cover_decode_js: None,
        book_url_pattern: non_empty(&source.book_url_pattern),
        search_url: non_empty(&source.search_url),
        explore_url: non_empty(&source.explore_url),
        rule_search_json: source.rule_search_json.clone().unwrap_or_default(),
        rule_explore_json: source.rule_explore_json.clone().unwrap_or_default(),
        rule_book_info_json: source.rule_book_info_json.clone().unwrap_or_default(),
        rule_toc_json: source.rule_toc_json.clone().unwrap_or_default(),
        rule_content_json: source.rule_content_json.clone().unwrap_or_default(),
        js_lib: if source.js_lib_enabled {
            source.js_lib.clone()
        } else {
            String::new()
        },
        comment: non_empty(&source.comment),
        respond_time: (source.respond_time_ms > 0).then_some(source.respond_time_ms),
        weight: source.weight as f64,
        last_update_time: source.last_update_at,
        // 必须为空串：xy_source::context::source_json 在 raw_json 为空时会按旧结构字段
        // 重建 Legado 风格 JSON；若填 "{}" 会被解析为空对象导致 JS 侧 source 丢字段。
        raw_json: String::new(),
    })
}

/// 仅文本书源支持在线引擎主链；其他类型显式 `Unsupported`，不静默当空列表。
pub(crate) fn ensure_text_source(source: &BookSource, stage: &str) -> Result<(), SourceFailure> {
    if source.source_type == BookSourceType::Text {
        return Ok(());
    }
    Err(SourceFailure::new(
        SourceErrorKind::Unsupported,
        stage,
        source.source_url.clone(),
        source.name.clone(),
        format!("仅支持文本书源（当前类型：{}）", source.source_type.label()),
    )
    .with_field(Some("sourceType".to_string())))
}

/// `detail_key` 的不透明编码：`[source_id, book_url]` 的 JSON 数组字符串。
pub(crate) fn encode_detail_key(source_id: &str, book_url: &str) -> String {
    serde_json::to_string(&[source_id, book_url]).unwrap_or_default()
}

/// 解析 `detail_key`；格式不符/空字段返回 `None`，由调用方映射为 `InvalidInput`。
pub(crate) fn decode_detail_key(detail_key: &str) -> Option<(String, String)> {
    let parts: Vec<String> = serde_json::from_str(detail_key).ok()?;
    if parts.len() != 2 || parts[0].trim().is_empty() || parts[1].trim().is_empty() {
        return None;
    }
    Some((parts[0].clone(), parts[1].clone()))
}

/// 把目录返回的 `chapter_options` 按旧 `,{json}` 语法拼进章节 URL；
/// `xy_source::url::split_url_and_options` 可在正文阶段还原，无需新增数据库列。
pub(crate) fn chapter_url_with_options(url: &str, options: Option<&serde_json::Value>) -> String {
    match options {
        Some(serde_json::Value::Object(map)) if !map.is_empty() => {
            match serde_json::to_string(&serde_json::Value::Object(map.clone())) {
                Ok(encoded) => format!("{url},{encoded}"),
                Err(_) => url.to_string(),
            }
        }
        _ => url.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_source() -> BookSource {
        BookSource {
            id: "s-1".into(),
            source_url: "https://example.test".into(),
            name: "示例源".into(),
            source_type: BookSourceType::Text,
            is_enabled: true,
            is_explore_enabled: true,
            manual_order: 7,
            weight: 3,
            respond_time_ms: 120,
            last_update_at: 456,
            book_url_pattern: "^https://example\\.test/book/".into(),
            explore_url: "/explore".into(),
            search_url: "/search?q={{key}}".into(),
            rule_search_json: Some(r#"{"bookList":"class.book"}"#.into()),
            rule_explore_json: None,
            rule_book_info_json: None,
            rule_toc_json: None,
            rule_content_json: None,
            rule_review_json: None,
            header_json: Some(r#"{"X-A":"1"}"#.into()),
            extra_json: None,
            js_lib: "function f(){}".into(),
            js_lib_enabled: false,
            is_cookie_jar_enabled: true,
            concurrent_rate: None,
            comment: String::new(),
            variable_comment: String::new(),
            created_at: 0,
            updated_at: 0,
        }
    }

    #[test]
    fn maps_typed_fields_and_does_not_leak_disabled_js_lib_or_raw_empty_object() {
        let legacy = to_legacy_source(&sample_source()).unwrap();
        assert_eq!(legacy.url, "https://example.test");
        assert_eq!(legacy.source_type, 0);
        assert_eq!(legacy.sort_order, 7);
        assert_eq!(legacy.weight, 3.0);
        assert_eq!(legacy.respond_time, Some(120));
        assert_eq!(legacy.search_url.as_deref(), Some("/search?q={{key}}"));
        assert_eq!(
            legacy.book_url_pattern.as_deref(),
            Some("^https://example\\.test/book/")
        );
        assert_eq!(legacy.rule_search_json, r#"{"bookList":"class.book"}"#);
        assert_eq!(legacy.js_lib, "", "disabled js_lib must not execute");
        assert_eq!(
            legacy.raw_json, "",
            "empty raw_json triggers source_json fallback"
        );
        assert_eq!(legacy.comment, None);
    }

    #[test]
    fn legado_type_codes_match_compat_contract() {
        assert_eq!(legado_source_type(BookSourceType::Text), 0);
        assert_eq!(legado_source_type(BookSourceType::Audio), 1);
        assert_eq!(legado_source_type(BookSourceType::Image), 2);
        assert_eq!(legado_source_type(BookSourceType::Video), 3);
        assert_eq!(legado_source_type(BookSourceType::Rss), 4);
        assert_eq!(legado_source_type(BookSourceType::Other), 4);
    }

    #[test]
    fn rejects_empty_url_or_name_and_non_text() {
        let mut source = sample_source();
        source.source_url = "  ".into();
        let failure = to_legacy_source(&source).unwrap_err();
        assert_eq!(failure.kind, SourceErrorKind::Unsupported);
        assert_eq!(failure.field.as_deref(), Some("sourceUrl"));

        let mut audio = sample_source();
        audio.source_type = BookSourceType::Audio;
        let failure = ensure_text_source(&audio, "detail").unwrap_err();
        assert_eq!(failure.kind, SourceErrorKind::Unsupported);
        assert_eq!(failure.stage, "detail");
        assert_eq!(failure.field.as_deref(), Some("sourceType"));
    }

    #[test]
    fn detail_key_roundtrips_urls_with_delimiters() {
        let url = "https://example.test/book/1?a=1&b=[x]";
        let key = encode_detail_key("s:1", url);
        assert_eq!(decode_detail_key(&key), Some(("s:1".into(), url.into())));
        assert_eq!(decode_detail_key("not-json"), None);
        assert_eq!(decode_detail_key("[\"s\",\"\"]"), None);
        assert_eq!(decode_detail_key("[\"s\"]"), None);
    }

    #[test]
    fn chapter_url_keeps_options_json_only_when_non_empty_object() {
        let opts = serde_json::json!({"headers":{"Referer":"r"}});
        let with = chapter_url_with_options("https://example.test/ch/1", Some(&opts));
        let expected = format!("https://example.test/ch/1,{opts}");
        assert_eq!(with, expected);
        assert_eq!(
            chapter_url_with_options("https://example.test/ch/1", Some(&serde_json::Value::Null)),
            "https://example.test/ch/1"
        );
        assert_eq!(
            chapter_url_with_options("https://example.test/ch/1", Some(&serde_json::json!({}))),
            "https://example.test/ch/1"
        );
    }
}
