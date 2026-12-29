//! `BookSource`（强类型模型）→ Legado 风格 JSON；规则编译与 JS `source` 绑定统一读这份 JSON。
//! 旧字段名只在本文件出现，不外泄到 Core/Feature/UI。

use serde_json::{json, Map, Value};
use xy_reader_model::{BookSource, BookSourceType};

fn parse_json_field(raw: &Option<String>) -> Option<Value> {
    let text = raw.as_deref()?.trim();
    if text.is_empty() {
        return None;
    }
    serde_json::from_str::<Value>(text)
        .ok()
        .or_else(|| Some(Value::String(text.to_string())))
}

fn legado_type_code(kind: BookSourceType) -> i32 {
    match kind {
        BookSourceType::Text => 0,
        BookSourceType::Audio => 1,
        BookSourceType::Image => 2,
        BookSourceType::Video => 3,
        BookSourceType::Rss | BookSourceType::Other => 4,
    }
}

pub fn to_legado_json(source: &BookSource) -> Value {
    let mut o = Map::new();
    o.insert("bookSourceUrl".into(), json!(source.source_url));
    o.insert("bookSourceName".into(), json!(source.name));
    o.insert(
        "bookSourceType".into(),
        json!(legado_type_code(source.source_type)),
    );
    o.insert("enabled".into(), json!(source.is_enabled));
    o.insert("enabledExplore".into(), json!(source.is_explore_enabled));
    o.insert(
        "enabledCookieJar".into(),
        json!(source.is_cookie_jar_enabled),
    );
    o.insert("customOrder".into(), json!(source.manual_order));
    o.insert("weight".into(), json!(source.weight));
    o.insert("respondTime".into(), json!(source.respond_time_ms));
    o.insert("lastUpdateTime".into(), json!(source.last_update_at));
    if !source.search_url.trim().is_empty() {
        o.insert("searchUrl".into(), json!(source.search_url));
    }
    if !source.explore_url.trim().is_empty() {
        o.insert("exploreUrl".into(), json!(source.explore_url));
    }
    if !source.book_url_pattern.trim().is_empty() {
        o.insert("bookUrlPattern".into(), json!(source.book_url_pattern));
    }
    if let Some(header) = parse_json_field(&source.header_json) {
        o.insert("header".into(), header);
    }
    if let Some(extra) = parse_json_field(&source.extra_json) {
        o.insert("extra".into(), extra);
    }
    if source.js_lib_enabled && !source.js_lib.trim().is_empty() {
        o.insert("jsLib".into(), json!(source.js_lib));
    }
    for (key, raw) in [
        ("ruleSearch", &source.rule_search_json),
        ("ruleExplore", &source.rule_explore_json),
        ("ruleBookInfo", &source.rule_book_info_json),
        ("ruleToc", &source.rule_toc_json),
        ("ruleContent", &source.rule_content_json),
        ("ruleReview", &source.rule_review_json),
    ] {
        if let Some(value) = parse_json_field(raw) {
            o.insert(key.into(), value);
        }
    }
    if !source.comment.trim().is_empty() {
        o.insert("bookSourceComment".into(), json!(source.comment));
    }
    Value::Object(o)
}

/// 从 `ruleContent` 原始 JSON 中取 `replaceRegex`（新规则编译不把替换链放进字段组）。
pub fn content_replace_regex(source: &BookSource) -> String {
    parse_json_field(&source.rule_content_json)
        .and_then(|v| {
            v.get("replaceRegex")
                .and_then(|r| r.as_str())
                .map(str::to_string)
        })
        .unwrap_or_default()
}

/// 正文图片规则提示：`imageStyle` / `imageDecode` / `resourceRule`（CHAIN-05 首期只读取后两项中的显式 base64 提示）。
pub fn content_image_rules(source: &BookSource) -> (String, String, String) {
    let Some(v) = parse_json_field(&source.rule_content_json) else {
        return (String::new(), String::new(), String::new());
    };
    let get = |key: &str| {
        v.get(key)
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    };
    (get("imageStyle"), get("imageDecode"), get("resourceRule"))
}

/// 书源请求头 JSON（对象或字符串 JSON）；非法值忽略为空对象。
pub fn source_headers(source: &BookSource) -> Value {
    parse_json_field(&source.header_json).unwrap_or(Value::Object(Map::new()))
}

pub fn ensure_text_source(
    source: &BookSource,
    stage: &str,
) -> Result<(), xy_reader_model::SourceFailure> {
    if source.source_type == BookSourceType::Text {
        return Ok(());
    }
    Err(xy_reader_model::SourceFailure::new(
        xy_reader_model::SourceErrorKind::Unsupported,
        stage,
        source.source_url.clone(),
        source.name.clone(),
        format!("仅支持文本书源（当前类型：{}）", source.source_type.label()),
    )
    .with_field(Some("sourceType".to_string())))
}
