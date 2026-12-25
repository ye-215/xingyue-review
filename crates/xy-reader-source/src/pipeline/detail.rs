//! 详情 + 目录 pipeline：详情字段（含 init）→ tocUrl → 分页目录 ↔ `ChapterDraft`。

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::{json, Value};
use xy_reader_model::failure::RuleStage;
use xy_reader_model::{BookDetail, ChapterDraft, SourceCancel, SourceErrorKind, SourceFailure};

use super::first_url_candidate;
use crate::cache::CompiledSourceEntry;
use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::pipeline::eval::StageEnv;
use crate::pipeline::list::detail_key_for;
use crate::pipeline::request::{
    append_raw_options, resolve, spec_from_options, spec_from_raw_options, split_raw_options,
};
use crate::source_map::source_headers;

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

fn truthy(value: &str) -> bool {
    let t = value.trim();
    t.eq_ignore_ascii_case("true") || t == "1" || t == "是" || t.eq_ignore_ascii_case("yes")
}

pub fn chapter_url_with_options(url: &str, options: Option<&Value>) -> String {
    append_raw_options(url, options)
}

impl SourceEngine {
    /// 详情（含目录）。`book_url` 为详情键解码后的书页地址。
    pub async fn load_detail(
        self: &Arc<Self>,
        entry: Arc<CompiledSourceEntry>,
        book_url: &str,
        cancel: &SourceCancel,
        timeout_ms: u64,
    ) -> Result<BookDetail, SourceFailure> {
        if cancel.is_cancelled() {
            return Err(cancelled_failure(
                "detail",
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        let resolved_book_url = resolve(&entry.source.source_url, book_url.trim());
        if resolved_book_url.trim().is_empty() {
            return Err(rule_failure("detail", &entry, "bookUrl", "书页 URL 为空"));
        }
        let has_detail_group = entry
            .compiled
            .groups
            .iter()
            .any(|g| g.stage == RuleStage::Detail);
        if !has_detail_group {
            return Err(rule_failure(
                "detail",
                &entry,
                "ruleBookInfo",
                "ruleBookInfo 未配置",
            ));
        }
        let headers = source_headers(&entry.source);
        let spec = spec_from_options(resolved_book_url.clone(), None, &headers);
        let response = self
            .fetch_spec(&entry, "detail", spec, timeout_ms, cancel)
            .await?;
        let mut base_url = response.final_url.clone();
        let mut content = response.text;
        let env = StageEnv {
            book: json!({ "bookUrl": resolved_book_url, "url": resolved_book_url }),
            ..StageEnv::new(base_url.clone(), timeout_ms)
        };
        let (init, init_vars) = self
            .eval_field_with_vars(entry.clone(), RuleStage::Detail, "init", &content, &env)
            .await?;
        if !init.trim().is_empty() {
            content = init;
        }
        let mut detail_env = env;
        // MD3 的 ruleBookInfo.init 通过 @put 写入变量，后续 name/author/... 用 @get 读取；
        // 必须把 init 后的 vars 回填到阶段环境，否则每个字段独立上下文会丢掉这些变量。
        detail_env.vars = init_vars;
        detail_env.base_url = base_url.clone();

        let field = |name: &'static str| {
            let engine = self.clone();
            let entry = entry.clone();
            let content = content.clone();
            let env = detail_env.clone();
            async move {
                engine
                    .eval_field(entry, RuleStage::Detail, name, &content, &env)
                    .await
            }
        };
        let name = field("name").await?.trim().to_string();
        let author = field("author").await?.trim().to_string();
        let kind = field("kind").await?.trim().to_string();
        let intro = field("intro").await?.trim().to_string();
        let last_chapter = field("lastChapter").await?.trim().to_string();
        let cover_raw = field("coverUrl").await?.trim().to_string();
        let toc_raw = field("tocUrl").await?.trim().to_string();
        let _ = (kind, last_chapter);
        let cover_url = if cover_raw.is_empty() {
            None
        } else {
            Some(resolve(&base_url, &cover_raw))
        };
        let toc_url = if toc_raw.is_empty() {
            base_url.clone()
        } else {
            let (base, _) = split_raw_options(&toc_raw);
            resolve(&base_url, &base)
        };
        let _ = &mut base_url;

        let chapters = self
            .fetch_chapters(
                entry.clone(),
                &resolved_book_url,
                Some(&toc_url),
                cancel,
                timeout_ms,
            )
            .await?;
        let source_id = if entry.source.id.trim().is_empty() {
            None
        } else {
            Some(entry.source.id.clone())
        };
        Ok(BookDetail {
            detail_key: detail_key_for(&entry, &resolved_book_url),
            source_id,
            source_key: entry.source.source_url.clone(),
            source_name: entry.source.name.clone(),
            book_url: resolved_book_url,
            toc_url,
            name,
            author,
            book_type: "text".to_string(),
            cover_url,
            intro: if intro.is_empty() { None } else { Some(intro) },
            chapters,
        })
    }

    /// 目录抓取：`max_toc_pages` 分页，`seen` 防环；章节 URL 保留 `,{options}`。
    pub async fn fetch_chapters(
        self: &Arc<Self>,
        entry: Arc<CompiledSourceEntry>,
        book_url: &str,
        toc_url: Option<&str>,
        cancel: &SourceCancel,
        timeout_ms: u64,
    ) -> Result<Vec<ChapterDraft>, SourceFailure> {
        if cancel.is_cancelled() {
            return Err(cancelled_failure(
                "toc",
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        let headers = source_headers(&entry.source);
        let initial = match toc_url.map(str::trim).filter(|s| !s.is_empty()) {
            Some(t) => {
                let (base, _) = split_raw_options(t);
                resolve(&entry.source.source_url, &base)
            }
            None => resolve(&entry.source.source_url, book_url),
        };
        if initial.is_empty() {
            return Err(rule_failure("toc", &entry, "tocUrl", "目录 URL 为空"));
        }
        let max_pages = self.config.max_toc_pages.max(1);
        let mut current = initial;
        let mut seen: HashSet<String> = HashSet::new();
        seen.insert(current.clone());
        let mut chapters: Vec<ChapterDraft> = Vec::new();
        let mut last_error: Option<SourceFailure> = None;

        for _page in 0..max_pages {
            if cancel.is_cancelled() {
                return Err(cancelled_failure(
                    "toc",
                    &entry.source.source_url,
                    &entry.source.name,
                ));
            }
            let (base, raw_opts) = split_raw_options(&current);
            let spec = if raw_opts.is_some() {
                spec_from_raw_options(&base, raw_opts.as_ref(), &headers)
            } else {
                spec_from_options(base, None, &headers)
            };
            let response = self
                .fetch_spec(&entry, "toc", spec, timeout_ms, cancel)
                .await?;
            let env = StageEnv {
                book: json!({ "bookUrl": book_url, "tocUrl": current }),
                ..StageEnv::new(response.final_url.clone(), timeout_ms)
            };
            let Some(list_rule) = self.group_rule(&entry, RuleStage::Toc, "chapterList") else {
                return Err(rule_failure(
                    "toc",
                    &entry,
                    "chapterList",
                    "ruleToc 未配置 chapterList",
                ));
            };
            let items = self
                .eval_list(
                    entry.clone(),
                    RuleStage::Toc,
                    "chapterList",
                    list_rule,
                    response.text.clone(),
                    env.clone(),
                )
                .await?;
            let before = chapters.len();
            for item in items {
                let title = match self
                    .eval_item_field(
                        entry.clone(),
                        RuleStage::Toc,
                        "chapterName",
                        item.clone(),
                        &response.final_url,
                        &env,
                    )
                    .await
                {
                    Ok(v) => v.trim().to_string(),
                    Err(error) => {
                        if last_error.is_none() {
                            last_error = Some(error);
                        }
                        continue;
                    }
                };
                let raw_chapter_url = match self
                    .eval_item_field(
                        entry.clone(),
                        RuleStage::Toc,
                        "chapterUrl",
                        item.clone(),
                        &response.final_url,
                        &env,
                    )
                    .await
                {
                    Ok(v) => v,
                    Err(error) => {
                        if last_error.is_none() {
                            last_error = Some(error);
                        }
                        continue;
                    }
                };
                let (cbase, copts) = split_raw_options(&raw_chapter_url);
                if cbase.trim().is_empty() {
                    continue;
                }
                let resolved = resolve(&response.final_url, &cbase);
                let final_url = chapter_url_with_options(&resolved, copts.as_ref());
                let is_volume = self
                    .eval_item_field(
                        entry.clone(),
                        RuleStage::Toc,
                        "isVolume",
                        item,
                        &response.final_url,
                        &env,
                    )
                    .await
                    .map(|v| truthy(&v))
                    .unwrap_or(false);
                chapters.push(ChapterDraft {
                    url: final_url,
                    title,
                    is_volume,
                });
            }
            let _ = before;
            let next_raw = self
                .eval_field(
                    entry.clone(),
                    RuleStage::Toc,
                    "nextTocUrl",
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
            current = next_full;
        }
        if chapters.is_empty() {
            if let Some(error) = last_error {
                return Err(error);
            }
            return Err(rule_failure(
                "toc",
                &entry,
                "chapterList",
                "未解析到目录章节",
            ));
        }
        Ok(chapters)
    }
}
