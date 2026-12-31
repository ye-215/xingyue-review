//! 搜索/发现列表解析（共享）：`bookList` + 字段规则 → `BookSearchResult`。
//! 行为对齐旧 `SourceEngine::parse_list`：字段错误记 warning；无有效书时返回首个字段错误。

use std::sync::Arc;

use xy_reader_model::failure::RuleStage;
use xy_reader_model::{BookSearchResult, SourceErrorKind, SourceFailure};
use xy_reader_rule::Item;

use crate::cache::CompiledSourceEntry;
use crate::engine::SourceEngine;
use crate::pipeline::eval::StageEnv;
use crate::pipeline::request::{resolve, split_raw_options};

const SEARCH_RESULT_LIMIT: usize = 100;

pub struct ParsedList {
    pub items: Vec<BookSearchResult>,
    pub warnings: Vec<String>,
}

pub fn detail_key_for(entry: &CompiledSourceEntry, book_url: &str) -> String {
    let id = if entry.source.id.trim().is_empty() {
        entry.source.source_url.as_str()
    } else {
        entry.source.id.as_str()
    };
    serde_json::to_string(&[id, book_url]).unwrap_or_default()
}

pub fn decode_detail_key(key: &str) -> Option<(String, String)> {
    let parts: Vec<String> = serde_json::from_str(key).ok()?;
    if parts.len() != 2 || parts[0].trim().is_empty() || parts[1].trim().is_empty() {
        return None;
    }
    Some((parts[0].clone(), parts[1].clone()))
}

pub(crate) async fn parse_book_list(
    engine: &Arc<SourceEngine>,
    entry: Arc<CompiledSourceEntry>,
    stage: RuleStage,
    content: &str,
    base_url: &str,
    env: &StageEnv,
) -> Result<ParsedList, SourceFailure> {
    let source_key = entry.source.source_url.clone();
    let source_name = entry.source.name.clone();
    let stage_name = stage.as_str();
    let Some(list_rule) = engine.group_rule(&entry, stage, "bookList") else {
        return Err(SourceFailure::new(
            SourceErrorKind::Rule,
            stage_name,
            &source_key,
            &source_name,
            format!(
                "{} 未配置 bookList",
                if stage == RuleStage::Search {
                    "ruleSearch"
                } else {
                    "ruleExplore"
                }
            ),
        )
        .with_field(Some("bookList".to_string())));
    };
    let items = engine
        .eval_list(
            entry.clone(),
            stage,
            "bookList",
            list_rule,
            content.to_string(),
            env.clone(),
        )
        .await?;
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    let mut first_error: Option<SourceFailure> = None;
    let mut seen = std::collections::HashSet::new();

    async fn one_field(
        engine: &Arc<SourceEngine>,
        entry: &Arc<CompiledSourceEntry>,
        stage: RuleStage,
        name: &'static str,
        item: &Item,
        base: &str,
        env: &StageEnv,
    ) -> Result<String, SourceFailure> {
        engine
            .eval_item_field(entry.clone(), stage, name, item.clone(), base, env)
            .await
    }

    for item in items.into_iter().take(SEARCH_RESULT_LIMIT) {
        let name = match one_field(engine, &entry, stage, "name", &item, base_url, env).await {
            Ok(v) => v.trim().to_string(),
            Err(error) => {
                warnings.push(format!("name: {}", error.message));
                if first_error.is_none() {
                    first_error = Some(error);
                }
                String::new()
            }
        };
        let author = match one_field(engine, &entry, stage, "author", &item, base_url, env).await {
            Ok(v) => v.trim().to_string(),
            Err(error) => {
                warnings.push(format!("author: {}", error.message));
                String::new()
            }
        };
        let raw_url = match one_field(engine, &entry, stage, "bookUrl", &item, base_url, env).await
        {
            Ok(v) => v,
            Err(error) => {
                warnings.push(format!("bookUrl: {}", error.message));
                if first_error.is_none() {
                    first_error = Some(error);
                }
                String::new()
            }
        };
        let (url_base, _) = split_raw_options(&raw_url);
        if name.is_empty() || url_base.trim().is_empty() {
            continue;
        }
        let book_url = resolve(base_url, &url_base);
        if !seen.insert(book_url.clone()) {
            continue;
        }
        let _kind = one_field(engine, &entry, stage, "kind", &item, base_url, env)
            .await
            .unwrap_or_default();
        let intro = one_field(engine, &entry, stage, "intro", &item, base_url, env)
            .await
            .unwrap_or_default();
        let cover_raw = one_field(engine, &entry, stage, "coverUrl", &item, base_url, env)
            .await
            .unwrap_or_default();
        let cover_raw = cover_raw.trim().to_string();
        let cover_url = if cover_raw.is_empty() {
            None
        } else {
            Some(resolve(base_url, &cover_raw))
        };
        let intro = intro.trim().to_string();
        let latest_chapter = one_field(engine, &entry, stage, "lastChapter", &item, base_url, env)
            .await
            .unwrap_or_default();
        let latest_chapter = latest_chapter.trim().to_string();
        out.push(BookSearchResult {
            detail_key: detail_key_for(&entry, &book_url),
            source_key: source_key.clone(),
            name,
            author,
            source_name: source_name.clone(),
            book_type: "text".to_string(),
            cover_url,
            intro: if intro.is_empty() { None } else { Some(intro) },
            latest_chapter_title: if latest_chapter.is_empty() {
                None
            } else {
                Some(latest_chapter)
            },
        });
    }
    if out.is_empty() {
        if let Some(error) = first_error {
            return Err(error);
        }
        return Err(SourceFailure::new(
            SourceErrorKind::Rule,
            stage_name,
            &source_key,
            &source_name,
            "未解析到有效书籍",
        )
        .with_field(Some("bookList".to_string())));
    }
    Ok(ParsedList {
        items: out,
        warnings,
    })
}
