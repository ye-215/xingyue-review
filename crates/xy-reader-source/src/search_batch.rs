//! 多源搜索兼容层（`XY-PLAN-030` Phase 1 shim）：
//! 旧 `search_batch`/`search_batch_with_updates` 签名与聚合结果保持不变，内部由新会话执行器
//! （固定 worker + 有界事件队列 + 独立计数）驱动；末批按旧 `batch_max_items` 与输入序汇总。
//! 新代码应直接使用 `SourceEngine::search_session` 与会话事件。

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tokio::sync::mpsc;
use xy_reader_model::{
    BookSearchResult, BookSource, SearchEvent, SourceCancel, SourceErrorKind, SourceFailure,
};

use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::search_batch_runner::flush_pending;
use crate::search_session::{SearchSessionOptions, StopReason};

#[derive(Debug, Clone)]
pub struct SearchBatchOptions {
    pub page: i64,
    pub fallback_keys: Vec<String>,
    pub explore_fallback: bool,
    /// `None` 用 `EngineConfig::default_timeout_ms`。
    pub timeout_ms: Option<u64>,
    /// 整次多源搜索总时限（毫秒）；到点取消未完成源并返回已收集结果与流式最终批。
    pub overall_timeout_ms: Option<u64>,
}

impl Default for SearchBatchOptions {
    fn default() -> Self {
        Self {
            page: 1,
            fallback_keys: Vec::new(),
            explore_fallback: true,
            timeout_ms: None,
            overall_timeout_ms: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SourceRunResult {
    pub source_key: String,
    pub source_name: String,
    pub items: Vec<BookSearchResult>,
    pub failure: Option<SourceFailure>,
    pub elapsed_ms: u64,
    pub timed_out: bool,
}

/// 流式合批更新：`items` 为本批新增（已按 book_url 全局去重）；`final_batch` 标记最后一次刷新。
#[derive(Debug, Clone)]
pub struct SearchBatchUpdate {
    pub batch_index: usize,
    pub items: Vec<BookSearchResult>,
    pub completed_sources: usize,
    pub total_sources: usize,
    pub final_batch: bool,
}

#[derive(Debug, Clone)]
pub struct SearchBatchOutcome {
    pub items: Vec<BookSearchResult>,
    pub failures: Vec<SourceFailure>,
    pub runs: Vec<SourceRunResult>,
    pub batches: usize,
    pub elapsed_ms: u64,
}

struct BatchCollector {
    pending: VecDeque<BookSearchResult>,
    seen: HashSet<String>,
    total_sources: usize,
    completed_sources: usize,
    finished_sources: usize,
    batches: usize,
    max_items: usize,
    final_sent: bool,
    updates: Option<mpsc::UnboundedSender<SearchBatchUpdate>>,
}

impl BatchCollector {
    fn on_event(&mut self, event: SearchEvent) {
        match event {
            SearchEvent::Progress { snapshot } => {
                self.total_sources = self.total_sources.max(snapshot.total_sources);
                // 进度快照可能先于该源的 Result/SourceFinished 事件被排空；只用于展示，
                // 不能作为“所有结果事件已到达”的末批判定依据。
                self.completed_sources = self.completed_sources.max(snapshot.scanned);
            }
            SearchEvent::Result { item } => {
                self.pending.push_back(item);
                if self.pending.len() >= self.max_items {
                    self.flush(false);
                }
            }
            SearchEvent::SourceFinished {
                failure, succeeded, ..
            } => {
                let cancelled = failure
                    .as_ref()
                    .map(|f| f.kind == SourceErrorKind::Cancelled)
                    .unwrap_or(false);
                if cancelled {
                    self.completed_sources = self.completed_sources.max(self.finished_sources);
                    return;
                }
                let _ = succeeded;
                self.finished_sources = self.finished_sources.saturating_add(1);
                self.completed_sources = self.completed_sources.max(self.finished_sources);
                if self.total_sources > 0 && self.finished_sources >= self.total_sources {
                    self.flush(true);
                }
            }
            _ => {}
        }
    }

    fn flush(&mut self, final_batch: bool) {
        if final_batch && self.final_sent {
            return;
        }
        let mut pending: Vec<BookSearchResult> = self.pending.drain(..).collect();
        let fresh = flush_pending(&mut pending, &mut self.seen);
        self.batches += 1;
        if let Some(sender) = &self.updates {
            let _ = sender.send(SearchBatchUpdate {
                batch_index: self.batches,
                items: fresh,
                completed_sources: self.completed_sources,
                total_sources: self.total_sources,
                final_batch,
            });
        }
        if final_batch {
            self.final_sent = true;
        }
    }

    fn finish(&mut self) {
        if !self.final_sent {
            self.flush(true);
        }
    }
}

impl SourceEngine {
    /// 多源搜索（无更新通道）。返回 `Err` 仅当父/应用级取消。
    pub async fn search_batch(
        self: &Arc<Self>,
        sources: &[BookSource],
        query: &str,
        options: SearchBatchOptions,
        cancel: &SourceCancel,
    ) -> Result<SearchBatchOutcome, SourceFailure> {
        self.search_batch_with_updates(sources, query, options, cancel, None)
            .await
    }

    /// 多源搜索 + 可选流式批次更新（兼容 shim；旧字段 `overall_timeout_ms` 映射为内部硬停）。
    pub async fn search_batch_with_updates(
        self: &Arc<Self>,
        sources: &[BookSource],
        query: &str,
        options: SearchBatchOptions,
        cancel: &SourceCancel,
        updates: Option<mpsc::UnboundedSender<SearchBatchUpdate>>,
    ) -> Result<SearchBatchOutcome, SourceFailure> {
        let started = Instant::now();
        let timeout_ms = options
            .timeout_ms
            .filter(|ms| *ms > 0)
            .unwrap_or(self.config.default_timeout_ms)
            .max(1);
        let session_options = SearchSessionOptions {
            page: options.page.max(1),
            fallback_keys: options.fallback_keys.clone(),
            explore_fallback: options.explore_fallback,
            timeout_ms: Some(timeout_ms),
            soft_deadline_ms: None,
            // 旧字段 max_inflight_sources 作为兼容并发映射（桌面 32 会被上限 24 截断）。
            max_concurrency: Some(self.config.max_inflight_sources.max(1)),
            result_queue_capacity: None,
            round: Default::default(),
            deferred_source_keys: Vec::new(),
            round2_scanned: 0,
            round2_total: 0,
            pause: None,
        };
        let collector = Arc::new(Mutex::new(BatchCollector {
            pending: VecDeque::new(),
            seen: HashSet::new(),
            total_sources: sources.iter().filter(|s| s.is_enabled).count(),
            completed_sources: 0,
            finished_sources: 0,
            batches: 0,
            max_items: self.config.batch_max_items.max(1),
            final_sent: false,
            updates,
        }));
        let sink = collector.clone();
        let on_event = move |event: SearchEvent| {
            sink.lock()
                .unwrap_or_else(|e| e.into_inner())
                .on_event(event);
        };
        let output = self
            .search_session_internal(
                sources,
                query,
                &session_options,
                None,
                cancel,
                &on_event,
                options.overall_timeout_ms.filter(|ms| *ms > 0),
            )
            .await;
        let mut collector = collector
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        collector.finish();
        let batches = collector.batches;
        drop(collector);
        drop(on_event);

        if output.stop_reason == StopReason::ParentCancel {
            return Err(cancelled_failure("search_batch", "", ""));
        }
        let runs: Vec<SourceRunResult> = output
            .runs
            .into_iter()
            .filter(|record| {
                !(output.stop_reason == StopReason::HardTimeout
                    && record
                        .run
                        .failure
                        .as_ref()
                        .map(|f| f.kind == SourceErrorKind::Cancelled)
                        .unwrap_or(false))
            })
            .map(|record| record.run)
            .collect();
        Ok(SearchBatchOutcome {
            items: output.outcome.result.items,
            failures: output.outcome.result.failures,
            runs,
            batches,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_model::SearchProgressSnapshot;

    fn item(key: &str) -> BookSearchResult {
        BookSearchResult {
            detail_key: key.to_string(),
            source_key: String::new(),
            name: key.to_string(),
            author: String::new(),
            source_name: String::new(),
            book_type: String::new(),
            cover_url: None,
            intro: None,
            latest_chapter_title: None,
        }
    }

    #[test]
    fn collector_progress_snapshot_does_not_trigger_premature_final_batch() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut collector = BatchCollector {
            pending: VecDeque::new(),
            seen: HashSet::new(),
            total_sources: 2,
            completed_sources: 0,
            finished_sources: 0,
            batches: 0,
            max_items: 30,
            final_sent: false,
            updates: Some(tx),
        };
        collector.on_event(SearchEvent::Progress {
            snapshot: SearchProgressSnapshot {
                scanned: 2,
                total_sources: 2,
                ..Default::default()
            },
        });
        collector.on_event(SearchEvent::Result { item: item("u1") });
        collector.on_event(SearchEvent::SourceFinished {
            source_key: "s1".into(),
            succeeded: true,
            result_count: 1,
            failure: None,
        });
        assert!(
            rx.try_recv().is_err(),
            "progress must not trigger final flush"
        );
        collector.on_event(SearchEvent::Result { item: item("u2") });
        collector.on_event(SearchEvent::SourceFinished {
            source_key: "s2".into(),
            succeeded: true,
            result_count: 1,
            failure: None,
        });
        let update = rx.try_recv().expect("final batch");
        assert!(update.final_batch);
        assert_eq!(update.items.len(), 2);
    }
}
