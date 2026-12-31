//! 单源执行与批次去重辅助：worker 直接按 `C_eff` 固定数量从队列取源，
//! 不再为全部 eligible 源一次性 `tokio::spawn`。`job` 许可仍按源生效，worker 槽位即源并发许可。

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xy_reader_model::{
    BookSearchResult, BookSource, SearchTimeoutStage, SourceCancel, SourceErrorKind, SourceFailure,
};

use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::pipeline::list::decode_detail_key;

pub(crate) struct OneRun {
    pub(crate) items: Vec<BookSearchResult>,
    pub(crate) failure: Option<SourceFailure>,
    pub(crate) timed_out: bool,
}

/// 给失败补齐 `elapsed_ms`/`timeout_stage`/`rule_fragment`，并区分单源预算耗尽与内层阶段超时。
pub(crate) fn finalize_failure(
    mut failure: SourceFailure,
    elapsed_ms: u64,
    timeout_ms: u64,
) -> SourceFailure {
    if failure.kind == SourceErrorKind::Timeout {
        let near_budget = elapsed_ms.saturating_add(25) >= timeout_ms;
        if failure.timeout_stage.is_none() {
            failure.timeout_stage = Some(if near_budget {
                SearchTimeoutStage::SourceBudget
            } else {
                SearchTimeoutStage::Call
            });
        } else if near_budget {
            failure.timeout_stage = Some(SearchTimeoutStage::SourceBudget);
        }
    }
    if failure.elapsed_ms.is_none() {
        failure.elapsed_ms = Some(elapsed_ms);
    }
    if failure.rule_fragment.is_none() {
        if let Some(rule) = failure.rule.clone() {
            failure = failure.with_rule_fragment(Some(rule));
        }
    }
    failure
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_one(
    engine: Arc<SourceEngine>,
    source: BookSource,
    query: &str,
    page: i64,
    fallback_keys: &[String],
    explore_fallback: bool,
    timeout_ms: u64,
    cancel: &SourceCancel,
) -> OneRun {
    let started = Instant::now();
    let source_key = source.source_url.clone();
    let source_name = source.name.clone();
    let cancelled = |elapsed: u64| OneRun {
        items: Vec::new(),
        failure: Some(
            cancelled_failure("search", &source_key, &source_name).with_elapsed_ms(Some(elapsed)),
        ),
        timed_out: false,
    };
    if cancel.is_cancelled() {
        return cancelled(0);
    }
    let Some(_job) = engine.scheduler.acquire_job(&source_key, cancel).await else {
        return cancelled(started.elapsed().as_millis() as u64);
    };
    if cancel.is_cancelled() {
        return cancelled(started.elapsed().as_millis() as u64);
    }
    let entry = engine.compiled_for(&source);
    let fut = engine.search_with_fallback(
        entry,
        query,
        page.max(1),
        fallback_keys,
        explore_fallback,
        cancel,
        timeout_ms,
    );
    let budget = Duration::from_millis(timeout_ms.max(1));
    match tokio::time::timeout(budget, fut).await {
        Ok(Ok(outcome)) => OneRun {
            items: outcome.items,
            failure: None,
            timed_out: false,
        },
        Ok(Err(failure)) => {
            let elapsed = started.elapsed().as_millis() as u64;
            let timed_out = failure.timed_out || failure.kind == SourceErrorKind::Timeout;
            OneRun {
                items: Vec::new(),
                failure: Some(finalize_failure(failure, elapsed, timeout_ms)),
                timed_out,
            }
        }
        Err(_) => {
            let elapsed = started.elapsed().as_millis() as u64;
            if cancel.is_cancelled() {
                return cancelled(elapsed);
            }
            let failure =
                crate::failure::timeout_failure("search", &source_key, &source_name, timeout_ms)
                    .with_timeout_stage(Some(SearchTimeoutStage::SourceBudget))
                    .with_elapsed_ms(Some(elapsed));
            OneRun {
                items: Vec::new(),
                failure: Some(failure),
                timed_out: true,
            }
        }
    }
}

pub(crate) fn dedupe_key(item: &BookSearchResult) -> String {
    decode_detail_key(&item.detail_key)
        .map(|(_, url)| url)
        .unwrap_or_else(|| item.detail_key.clone())
}

pub(crate) fn flush_pending(
    pending: &mut Vec<BookSearchResult>,
    seen: &mut HashSet<String>,
) -> Vec<BookSearchResult> {
    let mut fresh = Vec::new();
    for item in pending.drain(..) {
        if seen.insert(dedupe_key(&item)) {
            fresh.push(item);
        }
    }
    fresh
}
