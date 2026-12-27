use std::collections::HashSet;

use serde_json::Value;
use xy_reader_model::{
    BookSourceDraft, BookSourceImportBatch, BookSourceImportIssue, BookSourceImportPort,
    BookSourceType, ReadingError,
};

/// Legado 书源 JSON 兼容适配器：所有 `bookSource*` 字段只在这里出现。
#[derive(Debug, Default)]
pub struct LegadoBookSourceImport;

impl BookSourceImportPort for LegadoBookSourceImport {
    fn parse_legado_json(&self, json: &str) -> Result<BookSourceImportBatch, ReadingError> {
        let trimmed = json.trim();
        if trimmed.is_empty() {
            return Err(ReadingError::InvalidInput("导入内容为空".into()));
        }
        let root: Value = serde_json::from_str(trimmed).map_err(|error| {
            // 解析器给出行列/期望 token 等技术细节，只进日志；UI 只显示固定中文可读原因。
            eprintln!("book source json parse failed: {error}");
            ReadingError::InvalidInput("JSON 解析失败，请检查书源 JSON 格式".into())
        })?;
        let items: Vec<&Value> = match &root {
            Value::Array(values) => values.iter().collect(),
            Value::Object(map) => match map.get("bookSources") {
                Some(Value::Array(values)) => values.iter().collect(),
                Some(_) => {
                    return Err(ReadingError::InvalidInput(
                        "bookSources 字段必须是数组".into(),
                    ))
                }
                None => vec![&root],
            },
            _ => {
                return Err(ReadingError::InvalidInput(
                    "书源 JSON 必须是对象或对象数组".into(),
                ))
            }
        };
        if items.is_empty() {
            return Err(ReadingError::InvalidInput("未找到可导入的书源".into()));
        }

        let mut drafts = Vec::new();
        let mut issues = Vec::new();
        let mut seen_urls = HashSet::new();

        for (index, item) in items.iter().enumerate() {
            let Some(object) = item.as_object() else {
                issues.push(BookSourceImportIssue {
                    index,
                    source_url: None,
                    message: "书源条目不是 JSON 对象".into(),
                });
                continue;
            };
            let source_url = string_field(object.get("bookSourceUrl"));
            let name = string_field(object.get("bookSourceName"));
            if source_url.is_empty() {
                issues.push(BookSourceImportIssue {
                    index,
                    source_url: None,
                    message: "缺少 bookSourceUrl".into(),
                });
                continue;
            }
            if name.is_empty() {
                issues.push(BookSourceImportIssue {
                    index,
                    source_url: Some(source_url.clone()),
                    message: "缺少 bookSourceName".into(),
                });
                continue;
            }
            let has_rule = [
                "ruleSearch",
                "ruleExplore",
                "ruleBookInfo",
                "ruleToc",
                "ruleContent",
                "ruleReview",
            ]
            .iter()
            .any(|key| object.get(*key).map(is_non_empty_json).unwrap_or(false));
            if !has_rule {
                issues.push(BookSourceImportIssue {
                    index,
                    source_url: Some(source_url.clone()),
                    message: "没有任何可用规则字段".into(),
                });
                continue;
            }
            if !seen_urls.insert(source_url.clone()) {
                // 同一批内重复 URL 以第一次出现为准，避免重复计数。
                continue;
            }

            let source_type = match object.get("bookSourceType") {
                Some(Value::Number(number)) => {
                    BookSourceType::from_legado_code(number.as_i64().unwrap_or(0))
                }
                Some(Value::String(text)) => {
                    if let Ok(code) = text.trim().parse::<i64>() {
                        BookSourceType::from_legado_code(code)
                    } else {
                        match text.trim() {
                            "audio" => BookSourceType::Audio,
                            "video" => BookSourceType::Video,
                            "image" => BookSourceType::Image,
                            "rss" => BookSourceType::Rss,
                            _ => BookSourceType::Text,
                        }
                    }
                }
                _ => BookSourceType::Text,
            };

            drafts.push(BookSourceDraft {
                source_url,
                name,
                source_type,
                is_enabled: bool_field(object.get("enabled")).unwrap_or(true),
                is_explore_enabled: bool_field(object.get("enabledExplore")).unwrap_or(true),
                manual_order: int_field(object.get("customOrder")).unwrap_or(0),
                weight: int_field(object.get("weight")).unwrap_or(0),
                respond_time_ms: int_field(object.get("respondTime")).unwrap_or(0),
                last_update_at: int_field(object.get("lastUpdateTime")).unwrap_or(0),
                book_url_pattern: string_field(object.get("bookUrlPattern")),
                explore_url: string_field(object.get("exploreUrl")),
                search_url: string_field(object.get("searchUrl")),
                rule_search_json: json_field(object.get("ruleSearch")),
                rule_explore_json: json_field(object.get("ruleExplore")),
                rule_book_info_json: json_field(object.get("ruleBookInfo")),
                rule_toc_json: json_field(object.get("ruleToc")),
                rule_content_json: json_field(object.get("ruleContent")),
                rule_review_json: json_field(object.get("ruleReview")),
                header_json: json_field(object.get("header")),
                extra_json: json_field(object.get("extra")),
                js_lib: string_field(object.get("jsLib")),
                js_lib_enabled: bool_field(object.get("enabledJsLib")).unwrap_or(false),
                is_cookie_jar_enabled: bool_field(object.get("enabledCookieJar")).unwrap_or(false),
                concurrent_rate: int_field(object.get("concurrentRate")),
                comment: string_field(object.get("bookSourceComment")),
                variable_comment: string_field(object.get("variableComment")),
                group_names: parse_group_names(&string_field(object.get("bookSourceGroup"))),
            });
        }

        Ok(BookSourceImportBatch { drafts, issues })
    }
}

fn string_field(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.trim().to_string(),
        Some(Value::Number(number)) => number.to_string(),
        _ => String::new(),
    }
}

fn bool_field(value: Option<&Value>) -> Option<bool> {
    match value {
        Some(Value::Bool(flag)) => Some(*flag),
        Some(Value::Number(number)) => Some(number.as_i64().unwrap_or(0) != 0),
        Some(Value::String(text)) => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn int_field(value: Option<&Value>) -> Option<i64> {
    match value {
        Some(Value::Number(number)) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|value| value.round() as i64)),
        Some(Value::String(text)) => text.trim().parse::<i64>().ok().or_else(|| {
            text.trim()
                .parse::<f64>()
                .ok()
                .map(|value| value.round() as i64)
        }),
        _ => None,
    }
}

fn json_field(value: Option<&Value>) -> Option<String> {
    match value {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) if text.trim().is_empty() => None,
        Some(other) => Some(other.to_string()),
    }
}

fn is_non_empty_json(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        _ => true,
    }
}

fn parse_group_names(raw: &str) -> Vec<String> {
    let mut groups = Vec::new();
    for part in raw.split([',', '，']) {
        let name = part.trim();
        if !name.is_empty() && !groups.iter().any(|existing| existing == name) {
            groups.push(name.to_string());
        }
    }
    groups
}
