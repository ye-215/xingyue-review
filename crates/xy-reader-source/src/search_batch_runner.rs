//! 多源搜索的单源执行与流式合批辅助（从 `search_batch.rs` 拆出，保持单文件 <400 行）。

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use xy_reader_model::{BookSearchResult, BookSource, SourceCancel, SourceErrorKind, SourceFailure};

use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::pipeline::list::decode_detail_key;
use crate::search_batch::SearchBatchOptions;

pub(crate) struct TaskResult {
    pub(crate) input_index: usize,
    pub(crate) run: crate::search_batch::SourceRunResult,
}

pub(crate) fn dedupe_key(item: &BookSearchResult) -> String {
    decode_detail_key(&item.detail_key)
        .map(|(_, url)| url)
        .unwrap_or_else(|| item.detail_key.clone())
}

pub(crate) struct OneRun {
    pub(crate) items: Vec<BookSearchResult>,
    pub(crate) failure: Option<SourceFailure>,
    pub(crate) timed_out: bool,
}

pub(crate) async fn run_one(
    engine: Arc<SourceEngine>,
    source: BookSource,
    _input_index: usize,
    query: &str,
    options: &SearchBatchOptions,
    timeout_ms: u64,
    cancel: &SourceCancel,
) -> OneRun {
    let source_key = source.source_url.clone();
    // 先拿在途源许可，再拿每源作业许可（两者都与请求许可分离）。
    let Some(_inflight) = engine.scheduler.acquire_inflight(cancel).await else {
        return OneRun {
            items: Vec::new(),
            failure: Some(cancelled_failure("search", &source_key, &source.name)),
            timed_out: false,
        };
    };
    let Some(_job) = engine.scheduler.acquire_job(&source_key, cancel).await else {
        return OneRun {
            items: Vec::new(),
            failure: Some(cancelled_failure("search", &source_key, &source.name)),
            timed_out: false,
        };
    };
    let entry = engine.compiled_for(&source);
    let fut = engine.search_with_fallback(
        entry,
        query,
        options.page.max(1),
        &options.fallback_keys,
        options.explore_fallback,
        cancel,
        timeout_ms,
    );
    match tokio::time::timeout(Duration::from_millis(timeout_ms), fut).await {
        Ok(Ok(outcome)) => OneRun {
            items: outcome.items,
            failure: None,
            timed_out: false,
        },
        Ok(Err(failure)) => {
            let timed_out = failure.timed_out || failure.kind == SourceErrorKind::Timeout;
            OneRun {
                items: Vec::new(),
                failure: Some(failure),
                timed_out,
            }
        }
        Err(_) => {
            let kind = if cancel.is_cancelled() {
                SourceErrorKind::Cancelled
            } else {
                SourceErrorKind::Timeout
            };
            if kind == SourceErrorKind::Cancelled {
                OneRun {
                    items: Vec::new(),
                    failure: Some(cancelled_failure("search", &source_key, &source.name)),
                    timed_out: false,
                }
            } else {
                OneRun {
                    items: Vec::new(),
                    failure: Some(crate::failure::timeout_failure(
                        "search",
                        &source_key,
                        &source.name,
                        timeout_ms,
                    )),
                    timed_out: true,
                }
            }
        }
    }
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
