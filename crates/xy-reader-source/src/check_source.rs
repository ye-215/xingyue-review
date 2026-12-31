//! 单源校验阶段探测（`XY-ADR-0020 §3.6`、`XY-PLAN-030` Phase 4）。
//!
//! 静态编译/规则诊断 → 搜索/发现入口 → 详情/目录 → 正文；全部阶段共享单源 180s 预算，
//! 结果只保留阶段、耗时、稳定超时阶段与截断规则片段，不保存正文或请求 URL。

use std::sync::Arc;

use xy_reader_model::{
    BookSource, SearchTimeoutStage, SourceCancel, SourceCheckResult, SourceCheckStage,
    SourceCheckStageResult, SourceCheckStatus, SourceErrorKind, SourceFailure,
};

use crate::engine::SourceEngine;
use crate::pipeline::list::decode_detail_key;
use crate::source_map::ensure_text_source;

const CHECK_PROBE_QUERY: &str = "我";
const MAX_MESSAGE_CHARS: usize = 160;
const MAX_RULE_FRAGMENT_CHARS: usize = 120;

fn clip(value: &str, limit: usize) -> String {
    value
        .chars()
        .filter(|c| !c.is_control())
        .take(limit)
        .collect()
}

fn stage_from_name(name: &str) -> SourceCheckStage {
    match name {
        "search" => SourceCheckStage::Search,
        "explore" => SourceCheckStage::Explore,
        "detail" => SourceCheckStage::Detail,
        "toc" => SourceCheckStage::Toc,
        "content" => SourceCheckStage::Content,
        _ => SourceCheckStage::Static,
    }
}

fn remaining_ms(elapsed_ms: u128, budget_ms: u64) -> u64 {
    budget_ms.saturating_sub(elapsed_ms.min(u64::MAX as u128) as u64)
}

struct CheckOutcomeBuilder {
    source: BookSource,
    started: tokio::time::Instant,
    stages: Vec<SourceCheckStageResult>,
}

impl CheckOutcomeBuilder {
    fn new(source: &BookSource) -> Self {
        Self {
            source: source.clone(),
            started: tokio::time::Instant::now(),
            stages: Vec::new(),
        }
    }

    fn elapsed(&self) -> u64 {
        self.started.elapsed().as_millis().min(u64::MAX as u128) as u64
    }

    fn pass(&mut self, stage: SourceCheckStage, started: tokio::time::Instant) {
        self.stages.push(SourceCheckStageResult {
            stage,
            passed: true,
            skipped: false,
            elapsed_ms: started.elapsed().as_millis() as u64,
            timeout_stage: None,
            message: None,
        });
    }

    fn fail(
        mut self,
        stage: SourceCheckStage,
        started: tokio::time::Instant,
        failure: &SourceFailure,
        chapters: usize,
    ) -> SourceCheckResult {
        let cancelled = failure.kind == SourceErrorKind::Cancelled;
        let timeout_stage = failure.timeout_stage.or(if failure.timed_out {
            Some(SearchTimeoutStage::Call)
        } else {
            None
        });
        self.stages.push(SourceCheckStageResult {
            stage,
            passed: false,
            skipped: false,
            elapsed_ms: started.elapsed().as_millis() as u64,
            timeout_stage,
            message: Some(clip(&failure.message, MAX_MESSAGE_CHARS)),
        });
        SourceCheckResult {
            source_key: self.source.source_url.clone(),
            source_id: self.source.id.clone(),
            name: self.source.name.clone(),
            status: if cancelled {
                SourceCheckStatus::Cancelled
            } else {
                SourceCheckStatus::Failed
            },
            failed_stage: if cancelled { None } else { Some(stage) },
            timeout_stage,
            elapsed_ms: self.elapsed(),
            message: Some(clip(&failure.message, MAX_MESSAGE_CHARS)),
            rule_fragment: failure
                .rule_fragment
                .as_deref()
                .map(|text| clip(text, MAX_RULE_FRAGMENT_CHARS)),
            chapters_checked: chapters,
            stages: self.stages,
        }
    }

    fn fail_message(
        mut self,
        stage: SourceCheckStage,
        started: tokio::time::Instant,
        message: &str,
    ) -> SourceCheckResult {
        self.stages.push(SourceCheckStageResult {
            stage,
            passed: false,
            skipped: false,
            elapsed_ms: started.elapsed().as_millis() as u64,
            timeout_stage: None,
            message: Some(clip(message, MAX_MESSAGE_CHARS)),
        });
        SourceCheckResult {
            source_key: self.source.source_url.clone(),
            source_id: self.source.id.clone(),
            name: self.source.name.clone(),
            status: SourceCheckStatus::Failed,
            failed_stage: Some(stage),
            timeout_stage: None,
            elapsed_ms: self.elapsed(),
            message: Some(clip(message, MAX_MESSAGE_CHARS)),
            rule_fragment: None,
            chapters_checked: 0,
            stages: self.stages,
        }
    }

    fn passed(self, chapters: usize) -> SourceCheckResult {
        SourceCheckResult {
            source_key: self.source.source_url.clone(),
            source_id: self.source.id.clone(),
            name: self.source.name.clone(),
            status: SourceCheckStatus::Passed,
            failed_stage: None,
            timeout_stage: None,
            elapsed_ms: self.elapsed(),
            message: None,
            rule_fragment: None,
            chapters_checked: chapters,
            stages: self.stages,
        }
    }
}

fn budget_timeout(stage: SourceCheckStage, source: &BookSource) -> SourceFailure {
    SourceFailure::new(
        SourceErrorKind::Timeout,
        stage.as_str(),
        source.source_url.clone(),
        source.name.clone(),
        "单源校验预算耗尽（180s）",
    )
    .with_retryable(true)
    .with_timed_out(true)
    .with_timeout_stage(Some(SearchTimeoutStage::SourceBudget))
}

pub(crate) async fn check_one(
    engine: &Arc<SourceEngine>,
    source: &BookSource,
    cancel: &SourceCancel,
    budget_ms: u64,
) -> SourceCheckResult {
    let mut out = CheckOutcomeBuilder::new(source);
    let started = tokio::time::Instant::now();
    if let Err(failure) = ensure_text_source(source, "static") {
        return out.fail(SourceCheckStage::Static, started, &failure, 0);
    }
    let entry = engine.compiled_for(source);
    if let Some(diag) = entry.diagnostics.first() {
        let message = format!("规则诊断：{}: {}", diag.code, diag.message);
        return out.fail_message(SourceCheckStage::Static, started, &message);
    }
    if source.source_url.trim().is_empty() || source.name.trim().is_empty() {
        return out.fail_message(SourceCheckStage::Static, started, "书源地址或名称不能为空");
    }
    out.pass(SourceCheckStage::Static, started);
    let has_search = !source.search_url.trim().is_empty()
        || entry.compiled.urls.contains_key("searchUrl")
        || source
            .rule_search_json
            .as_deref()
            .is_some_and(|text| !text.trim().is_empty());
    let has_explore = source.is_explore_enabled
        && (!source.explore_url.trim().is_empty()
            || entry.compiled.urls.contains_key("exploreUrl")
            || source
                .rule_explore_json
                .as_deref()
                .is_some_and(|text| !text.trim().is_empty()));
    if !has_search && !has_explore {
        return out.fail_message(
            SourceCheckStage::Static,
            started,
            "未配置可探测的搜索或发现入口",
        );
    }

    let mut book_url: Option<String> = None;
    if has_search {
        let stage_started = tokio::time::Instant::now();
        let rem = remaining_ms(out.started.elapsed().as_millis(), budget_ms);
        if rem == 0 {
            return out.fail(
                SourceCheckStage::Search,
                stage_started,
                &budget_timeout(SourceCheckStage::Search, source),
                0,
            );
        }
        match engine
            .search_once(entry.clone(), CHECK_PROBE_QUERY, 1, cancel, rem)
            .await
        {
            Ok(items) => {
                book_url = items
                    .iter()
                    .filter_map(|item| decode_detail_key(&item.detail_key))
                    .map(|(_, url)| url)
                    .find(|url| !url.trim().is_empty());
                out.pass(SourceCheckStage::Search, stage_started);
            }
            Err(failure) => {
                return out.fail(SourceCheckStage::Search, stage_started, &failure, 0);
            }
        }
    }
    if has_explore {
        let stage_started = tokio::time::Instant::now();
        let rem = remaining_ms(out.started.elapsed().as_millis(), budget_ms);
        if rem == 0 {
            return out.fail(
                SourceCheckStage::Explore,
                stage_started,
                &budget_timeout(SourceCheckStage::Explore, source),
                0,
            );
        }
        match engine
            .explore_categories(entry.clone(), 1, cancel, rem)
            .await
        {
            Ok(categories) if !categories.is_empty() => {
                match engine.explore_books(entry.clone(), 0, 1, cancel, rem).await {
                    Ok(items) => {
                        if book_url.is_none() {
                            book_url = items
                                .iter()
                                .filter_map(|item| decode_detail_key(&item.detail_key))
                                .map(|(_, url)| url)
                                .find(|url| !url.trim().is_empty());
                        }
                        out.pass(SourceCheckStage::Explore, stage_started);
                    }
                    Err(failure) => {
                        return out.fail(SourceCheckStage::Explore, stage_started, &failure, 0);
                    }
                }
            }
            Ok(_) => {
                let failure = SourceFailure::new(
                    SourceErrorKind::Rule,
                    "explore",
                    source.source_url.clone(),
                    source.name.clone(),
                    "发现分类为空",
                );
                return out.fail(SourceCheckStage::Explore, stage_started, &failure, 0);
            }
            Err(failure) => {
                return out.fail(SourceCheckStage::Explore, stage_started, &failure, 0);
            }
        }
    }
    let Some(book_url) = book_url else {
        return out.fail_message(
            SourceCheckStage::Detail,
            tokio::time::Instant::now(),
            "搜索/发现未获取到可探测的书籍地址",
        );
    };

    let detail_started = tokio::time::Instant::now();
    let rem = remaining_ms(out.started.elapsed().as_millis(), budget_ms);
    if rem == 0 {
        return out.fail(
            SourceCheckStage::Detail,
            detail_started,
            &budget_timeout(SourceCheckStage::Detail, source),
            0,
        );
    }
    let detail = match engine
        .load_detail(entry.clone(), &book_url, cancel, rem)
        .await
    {
        Ok(detail) => {
            out.pass(SourceCheckStage::Detail, detail_started);
            detail
        }
        Err(failure) => {
            let stage = stage_from_name(&failure.stage);
            let stage = match stage {
                SourceCheckStage::Toc => SourceCheckStage::Toc,
                _ => SourceCheckStage::Detail,
            };
            let stage_started = if stage == SourceCheckStage::Toc {
                if !out
                    .stages
                    .iter()
                    .any(|s| s.stage == SourceCheckStage::Detail)
                {
                    out.pass(SourceCheckStage::Detail, detail_started);
                }
                tokio::time::Instant::now()
            } else {
                detail_started
            };
            return out.fail(stage, stage_started, &failure, 0);
        }
    };
    let Some(chapter) = detail.chapters.iter().find(|chapter| !chapter.is_volume) else {
        return out.fail_message(
            SourceCheckStage::Toc,
            tokio::time::Instant::now(),
            "目录无可阅读章节",
        );
    };
    out.pass(SourceCheckStage::Toc, detail_started);

    let content_started = tokio::time::Instant::now();
    let rem = remaining_ms(out.started.elapsed().as_millis(), budget_ms);
    if rem == 0 {
        return out.fail(
            SourceCheckStage::Content,
            content_started,
            &budget_timeout(SourceCheckStage::Content, source),
            0,
        );
    }
    match engine
        .load_content(
            entry,
            &detail.book_url,
            &chapter.title,
            &chapter.url,
            cancel,
            rem,
        )
        .await
    {
        Ok(outcome) if !outcome.content.trim().is_empty() => {
            out.pass(SourceCheckStage::Content, content_started);
            out.passed(detail.chapters.iter().filter(|c| !c.is_volume).count())
        }
        Ok(_) => {
            let failure = SourceFailure::new(
                SourceErrorKind::Rule,
                "content",
                source.source_url.clone(),
                source.name.clone(),
                "正文探测为空",
            );
            out.fail(SourceCheckStage::Content, content_started, &failure, 0)
        }
        Err(failure) => out.fail(SourceCheckStage::Content, content_started, &failure, 0),
    }
}
