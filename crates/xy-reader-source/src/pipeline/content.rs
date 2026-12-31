//! 正文 pipeline：分页拼接（`nextContentUrl` 防环）、`replaceRegex`、清洗与 ≥50 有效字符校验；
//! 可选 `SourceCache` 读穿/回写（尽力而为，不建新 store、不改 schema）。

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::json;
use xy_reader_model::failure::RuleStage;
use xy_reader_model::{ChapterImageRef, SourceCancel, SourceErrorKind, SourceFailure};

use super::first_url_candidate;
use crate::cache::CompiledSourceEntry;
use crate::clean::{apply_replace_regex, effective_char_count, MIN_CONTENT_CHARS};
use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::pipeline::eval::StageEnv;
use crate::pipeline::request::{
    append_raw_options, resolve, spec_from_options, spec_from_raw_options, split_raw_options,
};
use crate::pipeline::web_fetch::strip_web_js_prefix;
use crate::source_map::{content_image_rules, content_replace_regex, source_headers};

#[derive(Debug, Clone)]
pub struct ContentOutcome {
    pub title: String,
    pub content: String,
    pub images: Vec<ChapterImageRef>,
    pub diagnostics: Vec<String>,
    pub from_cache: bool,
    pub pages: usize,
}

const SOURCE_CACHE_HEADER: &str = "XYSRC1\n";

#[derive(serde::Serialize, serde::Deserialize)]
struct CachedSourceContent {
    content: String,
    #[serde(default)]
    images: Vec<ChapterImageRef>,
    #[serde(default)]
    diagnostics: Vec<String>,
}

fn decode_source_cache(raw: &str) -> Option<CachedSourceContent> {
    if let Some(json) = raw.strip_prefix(SOURCE_CACHE_HEADER) {
        serde_json::from_str(json).ok()
    } else {
        Some(CachedSourceContent {
            content: raw.to_string(),
            images: Vec::new(),
            diagnostics: Vec::new(),
        })
    }
}

fn encode_source_cache(
    content: &str,
    images: &[ChapterImageRef],
    diagnostics: &[String],
) -> String {
    if images.is_empty() && diagnostics.is_empty() {
        return content.to_string();
    }
    serde_json::to_string(&CachedSourceContent {
        content: content.to_string(),
        images: images.to_vec(),
        diagnostics: diagnostics.to_vec(),
    })
    .map(|json| format!("{SOURCE_CACHE_HEADER}{json}"))
    .unwrap_or_else(|_| content.to_string())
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
            if let Some(hit) = cache.get(&key).and_then(|raw| decode_source_cache(&raw)) {
                if effective_char_count(&hit.content) >= MIN_CONTENT_CHARS {
                    return Ok(ContentOutcome {
                        title: chapter_title.to_string(),
                        content: hit.content,
                        images: hit.images,
                        diagnostics: hit.diagnostics,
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
        let (_, image_decode, resource_rule) = content_image_rules(&entry.source);
        let mut diagnostics: Vec<String> = Vec::new();
        if !resource_rule.is_empty() {
            diagnostics.push("resourceRule 首期仅记录诊断，未执行自定义资源规则".into());
        }
        if !image_decode.is_empty() && !image_decode.eq_ignore_ascii_case("base64") {
            diagnostics.push("imageDecode 仅支持显式 base64 data URL".into());
        }
        let max_pages = self.config.max_content_pages.max(1);
        let mut current_full = resolved_chapter.clone();
        let mut seen: HashSet<String> = HashSet::new();
        seen.insert(current_full.clone());
        let mut title = String::new();
        let mut pages: Vec<String> = Vec::new();
        let mut images: Vec<ChapterImageRef> = Vec::new();

        for _page in 0..max_pages {
            if cancel.is_cancelled() {
                return Err(cancelled_failure(
                    "content",
                    &entry.source.source_url,
                    &entry.source.name,
                ));
            }
            let (base, raw_opts) = split_raw_options(&current_full);
            let mut spec = if raw_opts.is_some() {
                spec_from_raw_options(&base, raw_opts.as_ref(), &headers)
            } else {
                spec_from_options(base, None, &headers)
            };
            // `ruleContent.webJs`：页面加载后在页面上下文执行脚本，返回值作为正文规则输入。
            if spec.web_js.is_none() {
                if let Some(web_js) = self.group_rule(&entry, RuleStage::Content, "webJs") {
                    spec.web_js = Some(strip_web_js_prefix(&web_js.source));
                }
            }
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
            let cleaned =
                crate::pipeline::image_extract::clean_with_images(&replaced, &response.final_url);
            diagnostics.extend(cleaned.diagnostics);
            if !cleaned.text.is_empty() {
                let offset = if pages.is_empty() {
                    0
                } else {
                    pages.join("\n").chars().count() + 1
                };
                for mut image in cleaned.images {
                    if images.len() >= crate::pipeline::image_extract::MAX_IMAGES_PER_CHAPTER {
                        if diagnostics.len() < 16 {
                            diagnostics.push("章节图片超过 100 张，超出部分已忽略".into());
                        }
                        break;
                    }
                    if images.iter().any(|existing| existing.url == image.url) {
                        continue;
                    }
                    image.anchor_char = image.anchor_char.saturating_add(offset);
                    images.push(image);
                }
                pages.push(cleaned.text);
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
            cache.put(&key, &encode_source_cache(&joined, &images, &diagnostics));
        }
        Ok(ContentOutcome {
            title: if title.is_empty() {
                chapter_title.to_string()
            } else {
                title
            },
            content: joined,
            images,
            diagnostics,
            from_cache: false,
            pages: pages.len(),
        })
    }
}
