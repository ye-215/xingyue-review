//! 正文 pipeline：分页拼接（`nextContentUrl` 防环）、`replaceRegex`、清洗与 ≥50 有效字符校验；
//! 可选 `SourceCache` 读穿/回写（尽力而为，不建新 store、不改 schema）。

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::json;
use xy_reader_model::failure::RuleStage;
use xy_reader_model::{SourceCancel, SourceErrorKind, SourceFailure};

use super::first_url_candidate;
use crate::cache::CompiledSourceEntry;
use crate::clean::{apply_replace_regex, clean_content, effective_char_count, MIN_CONTENT_CHARS};
use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::pipeline::eval::StageEnv;
use crate::pipeline::request::{
    append_raw_options, resolve, spec_from_options, spec_from_raw_options, split_raw_options,
};
use crate::source_map::{content_replace_regex, source_headers};

#[derive(Debug, Clone)]
pub struct ContentOutcome {
    pub title: String,
    pub content: String,
    pub from_cache: bool,
    pub pages: usize,
}

fn cache_key(book_url: &str, chapter_url: &str) -> String {
    format!("source_content:{}:{}", book_url.trim(), chapter_url.trim())
}

impl SourceEngine {
    pub async fn load_content(
        self: &Arc<Self>,
        entry: Arc<CompiledSourceEntry>,
        book_url: &str,
        chapter_title: &str,
        chapter_url: &str,
        cancel: &SourceCancel,
        timeout_ms: u64,
    ) -> Result<ContentOutcome, SourceFailure> {
        if cancel.is_cancelled() {
            return Err(cancelled_failure(
                "content",
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        let resolved_chapter = resolve(
            &resolve(&entry.source.source_url, book_url.trim()),
            chapter_url.trim(),
        );
        let key = cache_key(book_url, chapter_url);
        if let Some(cache) = &self.cache {
            if let Some(hit) = cache.get(&key) {
                if effective_char_count(&hit) >= MIN_CONTENT_CHARS {
                    return Ok(ContentOutcome {
                        title: chapter_title.to_string(),
                        content: hit,
                        from_cache: true,
                        pages: 0,
                    });
                }
            }
        }
        let Some(_content_rule_present) = self.group_rule(&entry, RuleStage::Content, "content")
        else {
            return Err(SourceFailure::new(
                SourceErrorKind::Rule,
                "content",
                &entry.source.source_url,
                &entry.source.name,
                "ruleContent 未配置 content",
            )
            .with_field(Some("content".to_string())));
        };
        let headers = source_headers(&entry.source);
        let replace_raw = content_replace_regex(&entry.source);
        let max_pages = self.config.max_content_pages.max(1);
        let mut current_full = resolved_chapter.clone();
        let mut seen: HashSet<String> = HashSet::new();
        seen.insert(current_full.clone());
        let mut title = String::new();
        let mut pages: Vec<String> = Vec::new();

        for _page in 0..max_pages {
            if cancel.is_cancelled() {
                return Err(cancelled_failure(
                    "content",
                    &entry.source.source_url,
                    &entry.source.name,
                ));
            }
            let (base, raw_opts) = split_raw_options(&current_full);
            let spec = if raw_opts.is_some() {
                spec_from_raw_options(&base, raw_opts.as_ref(), &headers)
            } else {
                spec_from_options(base, None, &headers)
            };
            let response = self
                .fetch_spec(&entry, "content", spec, timeout_ms, cancel)
                .await?;
            let env = StageEnv {
                chapter: json!({
                    "title": if title.is_empty() { chapter_title } else { title.as_str() },
                    "url": current_full,
                    "chapterUrl": current_full,
                }),
                ..StageEnv::new(response.final_url.clone(), timeout_ms)
            };
            if title.is_empty() {
                if let Ok(t) = self
                    .eval_field(
                        entry.clone(),
                        RuleStage::Content,
                        "title",
                        &response.text,
                        &env,
                    )
                    .await
                {
                    let t = t.trim().to_string();
                    if !t.is_empty() {
                        title = t;
                    }
                }
            }
            let raw = self
                .eval_field(
                    entry.clone(),
                    RuleStage::Content,
                    "content",
                    &response.text,
                    &env,
                )
                .await?;
            if raw.trim().is_empty() {
                let next_raw = self
                    .eval_field(
                        entry.clone(),
                        RuleStage::Content,
                        "nextContentUrl",
                        &response.text,
                        &env,
                    )
                    .await
                    .unwrap_or_default();
                if first_url_candidate(&next_raw).is_empty() {
                    break;
                }
            }
            let replaced = apply_replace_regex(&raw, &replace_raw);
            let cleaned = clean_content(&replaced);
            if !cleaned.is_empty() {
                pages.push(cleaned);
            }
            let next_raw = self
                .eval_field(
                    entry.clone(),
                    RuleStage::Content,
                    "nextContentUrl",
                    &response.text,
                    &env,
                )
                .await
                .unwrap_or_default();
            let next_raw = first_url_candidate(&next_raw);
            if next_raw.is_empty() {
                break;
            }
            let (nbase, nopts) = split_raw_options(&next_raw);
            let next_resolved = resolve(&response.final_url, &nbase);
            let next_full = append_raw_options(&next_resolved, nopts.as_ref());
            if next_resolved.is_empty() || !seen.insert(next_full.clone()) {
                break;
            }
            current_full = next_full;
        }
        let joined = pages.join("\n");
        let count = effective_char_count(&joined);
        if count < MIN_CONTENT_CHARS {
            return Err(SourceFailure::new(
                SourceErrorKind::Parse,
                "content",
                &entry.source.source_url,
                &entry.source.name,
                format!("正文过短（{count} < {MIN_CONTENT_CHARS} 字符）"),
            )
            .with_field(Some("content".to_string())));
        }
        if let Some(cache) = &self.cache {
            cache.put(&key, &joined);
        }
        Ok(ContentOutcome {
            title: if title.is_empty() {
                chapter_title.to_string()
            } else {
                title
            },
            content: joined,
            from_cache: false,
            pages: pages.len(),
        })
    }
}
