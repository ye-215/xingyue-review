//! 五段管线：search / explore / detail / toc / content。

pub mod content;
pub mod detail;
pub mod eval;
pub mod fetch;
pub mod image_extract;
pub mod list;
pub mod request;
pub mod search;
pub mod web_fetch;

pub use detail::chapter_url_with_options;
pub use list::{decode_detail_key, detail_key_for};

/// 分页字段（`nextTocUrl` / `nextContentUrl`）取首个候选 URL。
///
/// 新规则执行器会把 JS 数组序列化成 JSON 数组字符串（例如 `["./index_2.html", ...]`），
/// 而旧引擎/MD3 的 `getStringList(..., isUrl=true)` 按元素处理；当前管线顺序翻页，
/// 只消费首个非空 URL，同时兼容单值多行文本与 JSON 数组两种形态。
pub(crate) fn first_url_candidate(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('[') {
        if let Ok(serde_json::Value::Array(items)) =
            serde_json::from_str::<serde_json::Value>(trimmed)
        {
            for item in items {
                if let Some(text) = item.as_str() {
                    if let Some(line) = text.lines().map(str::trim).find(|l| !l.is_empty()) {
                        return line.to_string();
                    }
                }
            }
            return String::new();
        }
    }
    trimmed
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::first_url_candidate;

    #[test]
    fn next_page_candidate_handles_js_array_and_multiline() {
        // Selector + JS 返回的数组会被规则执行器序列化为 JSON 数组；顺序翻页只消费首个 URL。
        assert_eq!(
            first_url_candidate(r#"["https://a.test/index_2.html","https://a.test/index_3.html"]"#),
            "https://a.test/index_2.html"
        );
        assert_eq!(
            first_url_candidate("\n https://a.test/index_2.html \nhttps://a.test/index_3.html"),
            "https://a.test/index_2.html"
        );
        assert_eq!(first_url_candidate("  "), "");
    }
}
