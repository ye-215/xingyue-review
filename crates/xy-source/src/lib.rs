//! 星阅书源阶段基座与链路执行器（XY-PLAN-004 T10–T14）。
//! - [`StageContext`]：五阶段默认变量注入（COMPAT v0.4 §10.7）与 JS bindings；
//! - [`url`]：`AnalyzeUrl` 子集（搜索词按 charset 编码、模板算术/JS 求值、`,{options}`）；
//! - [`content`]：正文清洗最小集与 50 字阈值校验；
//! - [`replace`]：书源 `replaceRegex` 与全局替换净化规则；
//! - [`orchestrator`]：单/多源搜索编排（并发、单源超时、合并去重）；
//! - [`fetcher`]：HTTP 取回抽象（离线回放/测试注入）。

pub mod cache;
pub mod content;
pub mod context;
pub mod engine;
pub mod fetcher;
pub mod orchestrator;
pub mod replace;
pub mod rules;
pub mod url;

pub use cache::{content_cache_key, shared_memory_cache, ContentCache, MemoryContentCache};
pub use content::{
    clean_content, decode_entities, effective_char_count, ensure_min_content, html_to_text,
    normalize_paragraphs, MIN_CONTENT_CHARS,
};
pub use context::{normalize_page, source_json, StageContext};
pub use engine::{
    ContentOutcome, DetailOutcome, SearchOutcome, SearchVia, SourceEngine, TocOutcome,
    CONTENT_MAX_PAGES,
};
pub use fetcher::HttpFetcher;
pub use orchestrator::{
    SearchBatchOptions, SearchBatchOutcome, SourceSearchResult, DEFAULT_SEARCH_CONCURRENCY,
    DEFAULT_SEARCH_SOURCE_TIMEOUT,
};
pub use replace::{apply_legacy_replace_regex, apply_replace_rules, parse_legacy_replace_rule};
pub use rules::{BookInfoRule, ContentRule, SearchRule, TocRule};
pub use url::{
    analyze_explore_url, analyze_search_url, analyze_url, eval_arith, java_url_encode,
    split_url_and_options, AnalyzedUrl, UrlVars,
};

/// 解析 `exploreUrl`：支持 JSON 数组（取 `title/url/style`）或逐行 `名称::url`。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExploreEntry {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub style: serde_json::Value,
}

pub fn parse_explore_entries(explore_url: &str) -> Vec<ExploreEntry> {
    let t = explore_url.trim();
    if t.is_empty() {
        return Vec::new();
    }
    if t.starts_with('[') {
        if let Ok(arr) = serde_json::from_str::<serde_json::Value>(t) {
            if let Some(a) = arr.as_array() {
                let mut out = Vec::new();
                for item in a {
                    let url = item
                        .get("url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim();
                    if url.is_empty() {
                        continue;
                    }
                    out.push(ExploreEntry {
                        title: item
                            .get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        url: url.to_string(),
                        style: item
                            .get("style")
                            .cloned()
                            .unwrap_or(serde_json::Value::Null),
                    });
                }
                return out;
            }
        }
    }
    let mut out = Vec::new();
    for line in t.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (title, url) = match line.split_once("::") {
            Some((n, u)) => (n.trim().to_string(), u.trim().to_string()),
            None => (String::new(), line.to_string()),
        };
        if !url.is_empty() {
            out.push(ExploreEntry {
                title,
                url,
                style: serde_json::Value::Null,
            });
        }
    }
    out
}
