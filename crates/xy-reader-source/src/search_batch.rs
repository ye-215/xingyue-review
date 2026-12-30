//! 多源搜索合批：
//! - 调度：按 `priority_order` 启动；全局在途源许可 → 每源作业许可；
//! - 单源完成结果经 mpsc 进入收集器，窗口 100–200ms（`batch_window_ms`）或满 `batch_max_items` 刷新；
//! - 最终按输入源顺序聚合、按 `book_url` 去重；单源失败进 `failures`，全部失败仍返回 `Ok`（父取消除外）。

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::mpsc;
use xy_reader_model::{
    BookSearchResult, BookSource, BookSourceType, SourceCancel, SourceErrorKind, SourceFailure,
};

use crate::engine::SourceEngine;
use crate::failure::cancelled_failure;
use crate::health::HealthInput;
use crate::scheduler::priority_order;
use crate::scheduler::JobKind;
use crate::search_batch_runner::{dedupe_key, flush_pending, run_one, TaskResult};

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

    /// 多源搜索 + 可选流式批次更新（`mpsc::UnboundedSender<SearchBatchUpdate>`）。
    pub async fn search_batch_with_updates(
        self: &Arc<Self>,
        sources: &[BookSource],
        query: &str,
        options: SearchBatchOptions,
        cancel: &SourceCancel,
        updates: Option<mpsc::UnboundedSender<SearchBatchUpdate>>,
    ) -> Result<SearchBatchOutcome, SourceFailure> {
        let started = Instant::now();
        let derived = crate::scope::derive_cancel(&self.scope, cancel);
        if derived.is_cancelled() {
            return Err(cancelled_failure("search_batch", "", ""));
        }
        let timeout_ms = options
            .timeout_ms
            .filter(|ms| *ms > 0)
            .unwrap_or(self.config.default_timeout_ms)
            .max(1);
        let overall_deadline = options
            .overall_timeout_ms
            .filter(|ms| *ms > 0)
            .map(|ms| tokio::time::Instant::now() + Duration::from_millis(ms));

        let mut eligible: Vec<BookSource> = Vec::new();
        let mut immediate_failures: Vec<(usize, SourceFailure)> = Vec::new();
        let mut input_positions: Vec<usize> = Vec::new();
        for (input_idx, source) in sources.iter().enumerate() {
            if !source.is_enabled {
                continue;
            }
            if source.source_type != BookSourceType::Text {
                let failure = SourceFailure::new(
                    SourceErrorKind::Unsupported,
                    "search",
                    &source.source_url,
                    &source.name,
                    "仅支持文本源",
                )
                .with_field(Some("sourceType".to_string()));
                immediate_failures.push((input_idx, failure));
                continue;
            }
            if source.source_url.starts_with("fixture://") {
                continue;
            }
            input_positions.push(input_idx);
            eligible.push(source.clone());
        }
        let total = eligible.len();
        let order = priority_order(&eligible, JobKind::Search);
        let (tx, mut rx) = mpsc::unbounded_channel::<TaskResult>();

        for slot in order {
            let source = eligible[slot].clone();
            let input_index = input_positions[slot];
            let engine = self.clone();
            let tx = tx.clone();
            let derived_task = derived.clone();
            let query = query.to_string();
            let opts = options.clone();
            tokio::spawn(async move {
                let t0 = Instant::now();
                let key = source.source_url.clone();
                let name = source.name.clone();
                let run = run_one(
                    engine.clone(),
                    source,
                    input_index,
                    &query,
                    &opts,
                    timeout_ms,
                    &derived_task,
                )
                .await;
                let elapsed_ms = t0.elapsed().as_millis() as u64;
                let result_for_health: Result<(), &SourceFailure> = match &run.failure {
                    Some(f) => Err(f),
                    None => Ok(()),
                };
                let input = {
                    let kind = run.failure.as_ref().map(|f| f.kind);
                    HealthInput::exempt(
                        derived_task.is_cancelled() || kind == Some(SourceErrorKind::Cancelled),
                        engine.scope.is_offline(),
                        engine.scope.is_background(),
                    )
                };
                engine
                    .health
                    .record(&key, result_for_health, elapsed_ms, input);
                let _ = tx.send(TaskResult {
                    input_index,
                    run: SourceRunResult {
                        source_key: key,
                        source_name: name,
                        items: run.items,
                        failure: run.failure,
                        elapsed_ms,
                        timed_out: run.timed_out,
                    },
                });
            });
        }
        drop(tx);

        let mut runs_by_input: Vec<Option<SourceRunResult>> =
            (0..sources.len()).map(|_| None).collect();
        let mut pending: Vec<BookSearchResult> = Vec::new();
        let mut seen_flush: HashSet<String> = HashSet::new();
        let mut completed = 0usize;
        let mut batches = 0usize;
        let window = Duration::from_millis(self.config.batch_window_ms.max(1));
        let max_items = self.config.batch_max_items.max(1);
        let mut deadline: Option<tokio::time::Instant> = None;

        loop {
            if completed >= total && pending.is_empty() {
                break;
            }
            let tick = async {
                match deadline {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending::<()>().await,
                }
            };
            let recv_disabled = completed >= total;
            let recv = async {
                if recv_disabled {
                    std::future::pending::<Option<TaskResult>>().await
                } else {
                    rx.recv().await
                }
            };
            tokio::select! {
                biased;
                _ = crate::scheduler::wait_cancelled(&derived) => {
                    return Err(cancelled_failure("search_batch", "", ""));
                }
                _ = async {
                    match overall_deadline {
                        Some(at) => tokio::time::sleep_until(at).await,
                        None => std::future::pending::<()>().await,
                    }
                }, if overall_deadline.is_some() => {
                    // 总时限到：取消仍在途源，保留已收集结果并立即刷新尾批，避免全量等待拖慢 UI。
                    derived.cancel();
                    let fresh = flush_pending(&mut pending, &mut seen_flush);
                    if !fresh.is_empty() || completed > 0 {
                        batches += 1;
                        if let Some(sender) = &updates {
                            let _ = sender.send(SearchBatchUpdate {
                                batch_index: batches,
                                items: fresh,
                                completed_sources: completed,
                                total_sources: total,
                                final_batch: true,
                            });
                        }
                    } else if let Some(sender) = &updates {
                        batches += 1;
                        let _ = sender.send(SearchBatchUpdate {
                            batch_index: batches,
                            items: fresh,
                            completed_sources: completed,
                            total_sources: total,
                            final_batch: true,
                        });
                    }
                    break;
                }
                maybe = recv => {
                    match maybe {
                        Some(task) => {
                            completed += 1;
                            for item in &task.run.items {
                                pending.push(item.clone());
                            }
                            runs_by_input[task.input_index] = Some(task.run);
                            if !pending.is_empty() && deadline.is_none() {
                                deadline = Some(tokio::time::Instant::now() + window);
                            }
                            let is_last = completed >= total;
                            // 最后一个源完成时立即刷新尾批，不再等窗口；
                            // 非尾批在满 `batch_max_items` 或窗口到期时刷新。
                            if is_last || pending.len() >= max_items {
                                let fresh = flush_pending(&mut pending, &mut seen_flush);
                                batches += 1;
                                if let Some(sender) = &updates {
                                    let _ = sender.send(SearchBatchUpdate {
                                        batch_index: batches,
                                        items: fresh,
                                        completed_sources: completed,
                                        total_sources: total,
                                        final_batch: is_last,
                                    });
                                }
                                deadline = None;
                            }
                        }
                        None => {
                            completed = total;
                        }
                    }
                }
                _ = tick, if deadline.is_some() => {
                    let fresh = flush_pending(&mut pending, &mut seen_flush);
                    batches += 1;
                    if let Some(sender) = &updates {
                        let _ = sender.send(SearchBatchUpdate {
                            batch_index: batches,
                            items: fresh,
                            completed_sources: completed,
                            total_sources: total,
                            final_batch: completed >= total,
                        });
                    }
                    deadline = None;
                }
            }
        }
        if batches == 0 {
            // 无书源（或全部在调度前被过滤）时也给出一次空最终批，便于 UI 收尾。
            batches = 1;
            if let Some(sender) = &updates {
                let _ = sender.send(SearchBatchUpdate {
                    batch_index: 1,
                    items: Vec::new(),
                    completed_sources: total,
                    total_sources: total,
                    final_batch: true,
                });
            }
        }

        let mut items: Vec<BookSearchResult> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut failures: Vec<SourceFailure> = Vec::new();
        let mut runs: Vec<SourceRunResult> = Vec::new();
        let mut failures_with_pos: Vec<(usize, SourceFailure)> = immediate_failures;
        for (input_idx, slot) in runs_by_input.into_iter().enumerate() {
            let Some(run) = slot else { continue };
            match &run.failure {
                Some(f) => failures_with_pos.push((input_idx, f.clone())),
                None => {
                    for item in &run.items {
                        if seen.insert(dedupe_key(item)) {
                            items.push(item.clone());
                        }
                    }
                }
            }
            runs.push(run);
        }
        failures_with_pos.sort_by_key(|(pos, _)| *pos);
        failures.extend(failures_with_pos.into_iter().map(|(_, f)| f));
        Ok(SearchBatchOutcome {
            items,
            failures,
            runs,
            batches,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }
}
