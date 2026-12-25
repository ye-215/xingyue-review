//! 搜索/发现 pipeline：URL 模板 → HTTP → 列表字段抽取 ↔ 关键词/发现回退。

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;
use xy_reader_model::failure::RuleStage;
use xy_reader_model::{BookSearchResult, SourceCancel, SourceErrorKind, SourceFailure};
use xy_reader_rule::{compile_rule, CompiledRule};

use crate::cache::CompiledSourceEntry;
use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::pipeline::eval::StageEnv;
use crate::pipeline::list::parse_book_list;
use crate::pipeline::request::{resolve, spec_from_options, split_raw_options};
use crate::source_map::source_headers;

#[derive(Debug, Clone)]
pub struct SearchOutcome {
    pub items: Vec<BookSearchResult>,
    pub matched_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExploreCategory {
    pub title: String,
    pub url: String,
}

fn rule_failure(
    stage: &str,
    entry: &CompiledSourceEntry,
    field: &str,
    message: impl Into<String>,
) -> SourceFailure {
    SourceFailure::new(
        SourceErrorKind::Rule,
        stage,
        &entry.source.source_url,
        &entry.source.name,
        message,
    )
    .with_field(Some(field.to_string()))
}

pub(crate) async fn render_url_template(
    engine: &Arc<SourceEngine>,
    entry: Arc<CompiledSourceEntry>,
    stage: RuleStage,
    field: &str,
    template: &str,
    env: &StageEnv,
) -> Result<String, SourceFailure> {
    let compiled: CompiledRule = compile_rule(template, field).map_err(|diags| {
        let message = diags
            .first()
            .map(|d| format!("{}: {}", d.code, d.message))
            .unwrap_or_else(|| "规则编译失败".to_string());
        rule_failure(stage.as_str(), &entry, field, message)
    })?;
    engine
        .eval_string(entry, stage, field, compiled, String::new(), env.clone())
        .await
}

impl SourceEngine {
    pub(crate) async fn search_once(
        self: &Arc<Self>,
        entry: Arc<CompiledSourceEntry>,
        query: &str,
        page: i64,
        cancel: &SourceCancel,
        timeout_ms: u64,
    ) -> Result<Vec<BookSearchResult>, SourceFailure> {
        if cancel.is_cancelled() {
            return Err(cancelled_failure(
                "search",
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        let Some(url_rule) = entry.compiled.urls.get("searchUrl").cloned() else {
            return Err(rule_failure(
                "search",
                &entry,
                "searchUrl",
                "searchUrl 未配置",
            ));
        };
        let page = page.max(1);
        let env = StageEnv::new(entry.source.source_url.clone(), timeout_ms).search(query, page);
        let rendered = self
            .eval_string(
                entry.clone(),
                RuleStage::Search,
                "searchUrl",
                url_rule,
                String::new(),
                env.clone(),
            )
            .await?;
        let (base, _) = split_raw_options(&rendered);
        if base.trim().is_empty() {
            return Err(rule_failure(
                "search",
                &entry,
                "searchUrl",
                "searchUrl 渲染为空",
            ));
        }
        let url = resolve(&entry.source.source_url, &base);
        let opts = entry.compiled.url_options.get("searchUrl");
        let spec = spec_from_options(url, opts, &source_headers(&entry.source));
        let response = self
            .fetch_spec(&entry, "search", spec, timeout_ms, cancel)
            .await?;
        let mut list_env = env;
        list_env.base_url = response.final_url.clone();
        let parsed = parse_book_list(
            self,
            entry,
            RuleStage::Search,
            &response.text,
            &response.final_url,
            &list_env,
        )
        .await?;
        Ok(parsed.items)
    }

    pub(crate) async fn search_with_fallback(
        self: &Arc<Self>,
        entry: Arc<CompiledSourceEntry>,
        query: &str,
        page: i64,
        fallback_keys: &[String],
        explore_fallback: bool,
        cancel: &SourceCancel,
        timeout_ms: u64,
    ) -> Result<SearchOutcome, SourceFailure> {
        let mut keys = Vec::new();
        for key in std::iter::once(query.to_string()).chain(fallback_keys.iter().cloned()) {
            let trimmed = key.trim().to_string();
            if !trimmed.is_empty() && !keys.contains(&trimmed) {
                keys.push(trimmed);
            }
        }
        if keys.is_empty() {
            return Err(rule_failure("search", &entry, "searchUrl", "搜索词为空"));
        }
        let mut last_error: Option<SourceFailure> = None;
        for key in &keys {
            if cancel.is_cancelled() {
                return Err(cancelled_failure(
                    "search",
                    &entry.source.source_url,
                    &entry.source.name,
                ));
            }
            match self
                .search_once(entry.clone(), key, page, cancel, timeout_ms)
                .await
            {
                Ok(items) if !items.is_empty() => {
                    return Ok(SearchOutcome {
                        items,
                        matched_key: Some(key.clone()),
                    })
                }
                Ok(_) => {
                    last_error = Some(rule_failure("search", &entry, "bookList", "搜索未命中"));
                }
                Err(error) if error.kind == SourceErrorKind::Cancelled => return Err(error),
                Err(error) => {
                    let stop = matches!(
                        error.kind,
                        SourceErrorKind::Network
                            | SourceErrorKind::Timeout
                            | SourceErrorKind::Challenge
                            | SourceErrorKind::RateLimited
                    );
                    last_error = Some(error);
                    if stop {
                        break;
                    }
                }
            }
        }
        if explore_fallback && !entry.source.explore_url.trim().is_empty() {
            match self
                .explore_books(entry.clone(), 0, page, cancel, timeout_ms)
                .await
            {
                Ok(items) if !items.is_empty() => {
                    return Ok(SearchOutcome {
                        items,
                        matched_key: None,
                    });
                }
                Err(error) if error.kind == SourceErrorKind::Cancelled => return Err(error),
                _ => {}
            }
        }
        Err(last_error.unwrap_or_else(|| rule_failure("search", &entry, "searchUrl", "搜索失败")))
    }

    /// 解析 `exploreUrl` 分类（静态 JSON 数组/`名称::url` 行；`@js:`/`<js>` 经 JS 端口）。
    pub async fn explore_categories(
        self: &Arc<Self>,
        entry: Arc<CompiledSourceEntry>,
        page: i64,
        cancel: &SourceCancel,
        timeout_ms: u64,
    ) -> Result<Vec<ExploreCategory>, SourceFailure> {
        let raw = entry.source.explore_url.trim().to_string();
        if raw.is_empty() {
            return Err(rule_failure(
                "explore",
                &entry,
                "exploreUrl",
                "exploreUrl 为空",
            ));
        }
        let text = if let Some(script) = raw.strip_prefix("@js:") {
            let env = StageEnv::new(entry.source.source_url.clone(), timeout_ms).page(page);
            let value = self
                .eval_raw_js(
                    &entry,
                    RuleStage::Explore,
                    "exploreUrl",
                    script.to_string(),
                    &env,
                    cancel,
                )
                .await?;
            js_value_to_text(value)
        } else if raw.starts_with("<js>") && raw.ends_with("</js>") {
            let script = raw[4..raw.len() - 5].trim().to_string();
            let env = StageEnv::new(entry.source.source_url.clone(), timeout_ms).page(page);
            let value = self
                .eval_raw_js(
                    &entry,
                    RuleStage::Explore,
                    "exploreUrl",
                    script,
                    &env,
                    cancel,
                )
                .await?;
            js_value_to_text(value)
        } else {
            raw
        };
        Ok(parse_categories(&text))
    }

    pub async fn explore_books(
        self: &Arc<Self>,
        entry: Arc<CompiledSourceEntry>,
        entry_index: usize,
        page: i64,
        cancel: &SourceCancel,
        timeout_ms: u64,
    ) -> Result<Vec<BookSearchResult>, SourceFailure> {
        let categories = self
            .explore_categories(entry.clone(), page, cancel, timeout_ms)
            .await?;
        let Some(category) = categories.get(entry_index) else {
            return Err(rule_failure(
                "explore",
                &entry,
                "exploreUrl",
                "发现分类索引越界",
            ));
        };
        let env = StageEnv::new(entry.source.source_url.clone(), timeout_ms).page(page);
        let rendered = render_url_template(
            self,
            entry.clone(),
            RuleStage::Explore,
            "exploreUrl",
            &category.url,
            &env,
        )
        .await?;
        let (base, raw_opts) = split_raw_options(&rendered);
        if base.trim().is_empty() {
            return Err(rule_failure(
                "explore",
                &entry,
                "exploreUrl",
                "发现分类 URL 为空",
            ));
        }
        let url = resolve(&entry.source.source_url, &base);
        let spec = if raw_opts.is_some() {
            crate::pipeline::request::spec_from_raw_options(
                &url,
                raw_opts.as_ref(),
                &source_headers(&entry.source),
            )
        } else {
            spec_from_options(
                url,
                entry.compiled.url_options.get("exploreUrl"),
                &source_headers(&entry.source),
            )
        };
        let response = self
            .fetch_spec(&entry, "explore", spec, timeout_ms, cancel)
            .await?;
        let mut list_env = env;
        list_env.base_url = response.final_url.clone();
        let parsed = parse_book_list(
            self,
            entry,
            RuleStage::Explore,
            &response.text,
            &response.final_url,
            &list_env,
        )
        .await?;
        Ok(parsed.items)
    }
}

fn js_value_to_text(value: Value) -> String {
    match value {
        Value::String(s) => s,
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub fn parse_categories(text: &str) -> Vec<ExploreCategory> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.starts_with('[') {
        if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(trimmed) {
            return items
                .into_iter()
                .filter_map(|item| {
                    let url = item.get("url")?.as_str()?.trim().to_string();
                    if url.is_empty() {
                        return None;
                    }
                    let title = item
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    Some(ExploreCategory { title, url })
                })
                .collect();
        }
    }
    let mut out = Vec::new();
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (title, url) = match line.split_once("::") {
            Some((t, u)) => (t.trim().to_string(), u.trim().to_string()),
            None => (String::new(), line.to_string()),
        };
        if !url.is_empty() {
            out.push(ExploreCategory { title, url });
        }
    }
    out
}

#[allow(dead_code)]
fn _hashmap_marker(_: HashMap<String, String>) {}
