//! 多源搜索编排（T14）：受控并发、单源超时、父取消传播、结果按源顺序合并去重。
//!
//! 当前核心 HTTP/JS 均为阻塞实现：编排器用受控工作线程并发执行各源搜索，
//! 调用线程负责超时与取消判定；超时后置位该源的子 `CancelToken`，其后续等待点会尽快退出。

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use xy_domain::{BookSource, CancelToken, SearchItem, XyError};

use crate::engine::{SearchOutcome, SearchVia, SourceEngine};

/// 多源搜索默认并发上限（XY-SPEC-003 §5：每源/全局默认 4）。
pub const DEFAULT_SEARCH_CONCURRENCY: usize = 4;
/// 单源默认超时（覆盖关键词回退与发现回退）。
pub const DEFAULT_SEARCH_SOURCE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct SearchBatchOptions {
    /// 最大同时在途源数量（至少 1）。
    pub max_concurrency: usize,
    /// 单源搜索总超时；超时后记录该源失败并取消其子令牌。
    pub per_source_timeout: Duration,
    /// 搜索首词未命中时依次尝试的备用关键字。
    pub fallback_keys: Vec<String>,
    /// 全部关键词失败后是否允许回退到 `exploreUrl` 首分类。
    pub explore_fallback: bool,
}

impl Default for SearchBatchOptions {
    fn default() -> Self {
        Self {
            max_concurrency: DEFAULT_SEARCH_CONCURRENCY,
            per_source_timeout: DEFAULT_SEARCH_SOURCE_TIMEOUT,
            fallback_keys: Vec::new(),
            explore_fallback: true,
        }
    }
}

impl SearchBatchOptions {
    pub fn with_fallback_keys(mut self, keys: Vec<String>) -> Self {
        self.fallback_keys = keys;
        self
    }
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.per_source_timeout = timeout;
        self
    }
    pub fn with_concurrency(mut self, n: usize) -> Self {
        self.max_concurrency = n.max(1);
        self
    }
    pub fn with_explore_fallback(mut self, yes: bool) -> Self {
        self.explore_fallback = yes;
        self
    }
}

/// 单个书源的搜索执行结果（成功或失败均保留诊断）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceSearchResult {
    pub source_url: String,
    pub source_name: String,
    pub ok: bool,
    pub items: Vec<SearchItem>,
    pub via: Option<SearchVia>,
    pub used_key: Option<String>,
    pub warnings: Vec<String>,
    pub error: Option<XyError>,
    pub timed_out: bool,
    pub elapsed_ms: u64,
}

/// 多源搜索合并结果：`items` 按书源输入顺序合并并按 `book_url` 去重。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchBatchOutcome {
    pub items: Vec<SearchItem>,
    pub sources: Vec<SourceSearchResult>,
    pub succeeded_sources: usize,
    pub failed_sources: usize,
    pub deduped_count: usize,
    pub elapsed_ms: u64,
}

impl SourceEngine {
    /// 多源（或单源）搜索编排。父令牌取消时返回 `Err(XyError::Cancelled)`；
    /// 单源失败/超时不会中断其他源，详情保留在 `sources[*].error/timed_out`。
    pub fn search_batch(
        &self,
        sources: &[BookSource],
        key: &str,
        page: i64,
        options: &SearchBatchOptions,
        cancel: CancelToken,
    ) -> Result<SearchBatchOutcome, XyError> {
        let started = Instant::now();
        if cancel.is_cancelled() {
            return Err(XyError::Cancelled);
        }
        if sources.is_empty() {
            return Ok(SearchBatchOutcome {
                items: Vec::new(),
                sources: Vec::new(),
                succeeded_sources: 0,
                failed_sources: 0,
                deduped_count: 0,
                elapsed_ms: 0,
            });
        }

        let max_concurrency = options.max_concurrency.max(1).min(sources.len());
        let timeout = if options.per_source_timeout.is_zero() {
            DEFAULT_SEARCH_SOURCE_TIMEOUT
        } else {
            options.per_source_timeout
        };
        let sources_arc = Arc::new(sources.to_vec());
        let fallback_keys = Arc::new(options.fallback_keys.clone());
        let explore_fallback = options.explore_fallback;
        let key_owned = key.to_string();
        let next_index = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel::<(usize, Result<SearchOutcome, XyError>, u64)>();

        struct ActiveTask {
            index: usize,
            token: CancelToken,
            started: Instant,
        }
        let mut active: Vec<ActiveTask> = Vec::new();
        let mut slots: Vec<Option<SourceSearchResult>> = (0..sources.len()).map(|_| None).collect();

        loop {
            if cancel.is_cancelled() {
                for task in &active {
                    task.token.cancel();
                }
                return Err(XyError::Cancelled);
            }

            // 启动新任务，保持不超过 max_concurrency 个在途源。
            while active.len() < max_concurrency {
                let idx = next_index.fetch_add(1, Ordering::SeqCst);
                if idx >= sources_arc.len() {
                    break;
                }
                let engine = self.clone();
                let source = sources_arc[idx].clone();
                let key_for_task = key_owned.clone();
                let fallback_for_task = fallback_keys.clone();
                let token = cancel.child();
                let task_token = token.clone();
                let tx_worker = tx.clone();
                let task_start = Instant::now();
                thread::spawn(move || {
                    let result = if explore_fallback {
                        engine.search_with_fallback(
                            &source,
                            &key_for_task,
                            &fallback_for_task,
                            page,
                            task_token,
                        )
                    } else if !fallback_for_task.is_empty() {
                        engine.search_keys(
                            &source,
                            &key_for_task,
                            &fallback_for_task,
                            page,
                            task_token,
                        )
                    } else {
                        engine.search(&source, &key_for_task, page, task_token)
                    };
                    let elapsed = task_start.elapsed().as_millis() as u64;
                    let _ = tx_worker.send((idx, result, elapsed));
                });
                active.push(ActiveTask {
                    index: idx,
                    token,
                    started: Instant::now(),
                });
            }

            if active.is_empty() {
                if next_index.load(Ordering::SeqCst) >= sources_arc.len() {
                    break;
                }
                continue;
            }

            // 等待完成消息或最近一个源的超时/取消轮询点。
            let now = Instant::now();
            let earliest_deadline = active
                .iter()
                .map(|t| t.started + timeout)
                .min()
                .unwrap_or(now + Duration::from_millis(50));
            let wait = earliest_deadline
                .saturating_duration_since(now)
                .min(Duration::from_millis(50));
            match rx.recv_timeout(wait) {
                Ok((idx, result, elapsed_ms)) => {
                    // 仅接受仍在途任务的结果；已超时任务的迟到消息不得覆盖超时报告。
                    if let Some(pos) = active.iter().position(|t| t.index == idx) {
                        active.remove(pos);
                        let source = &sources[idx];
                        slots[idx] = Some(to_report(source, result, elapsed_ms, false));
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    // 正常情况下主线程仍持有 tx，不会提前断开；保守退出避免死循环。
                    break;
                }
            }

            // 逐源超时判定：记录失败并置位子令牌，让后台任务在下一个检查点退出。
            let now = Instant::now();
            let expired: Vec<usize> = active
                .iter()
                .filter(|t| now.duration_since(t.started) >= timeout)
                .map(|t| t.index)
                .collect();
            for idx in expired {
                if let Some(pos) = active.iter().position(|t| t.index == idx) {
                    let task = active.remove(pos);
                    task.token.cancel();
                    let source = &sources[idx];
                    slots[idx] = Some(SourceSearchResult {
                        source_url: source.url.clone(),
                        source_name: source.name.clone(),
                        ok: false,
                        items: Vec::new(),
                        via: None,
                        used_key: None,
                        warnings: Vec::new(),
                        error: Some(XyError::Network {
                            status: None,
                            url: source.url.clone(),
                            message: format!("source_timeout_{}ms", timeout.as_millis()),
                            retryable: true,
                        }),
                        timed_out: true,
                        elapsed_ms: timeout.as_millis() as u64,
                    });
                }
            }
        }
        drop(tx);

        let reports: Vec<SourceSearchResult> = slots
            .into_iter()
            .enumerate()
            .map(|(i, slot)| {
                slot.unwrap_or_else(|| {
                    let source = &sources[i];
                    SourceSearchResult {
                        source_url: source.url.clone(),
                        source_name: source.name.clone(),
                        ok: false,
                        items: Vec::new(),
                        via: None,
                        used_key: None,
                        warnings: Vec::new(),
                        error: Some(XyError::platform("search task did not produce a result")),
                        timed_out: false,
                        elapsed_ms: 0,
                    }
                })
            })
            .collect();

        let mut seen: HashSet<String> = HashSet::new();
        let mut merged: Vec<SearchItem> = Vec::new();
        let mut deduped_count = 0usize;
        let mut succeeded_sources = 0usize;
        let mut failed_sources = 0usize;
        for report in &reports {
            if report.ok {
                succeeded_sources += 1;
                for item in &report.items {
                    let dedupe_key = item.book_url.trim().to_string();
                    if seen.insert(dedupe_key) {
                        merged.push(item.clone());
                    } else {
                        deduped_count += 1;
                    }
                }
            } else {
                failed_sources += 1;
            }
        }

        Ok(SearchBatchOutcome {
            items: merged,
            sources: reports,
            succeeded_sources,
            failed_sources,
            deduped_count,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }

    /// 使用默认选项（并发 4、单源 30s、允许发现回退、无备用词）执行多源搜索。
    pub fn search_batch_default(
        &self,
        sources: &[BookSource],
        key: &str,
        page: i64,
        cancel: CancelToken,
    ) -> Result<SearchBatchOutcome, XyError> {
        self.search_batch(sources, key, page, &SearchBatchOptions::default(), cancel)
    }
}

fn to_report(
    source: &BookSource,
    result: Result<SearchOutcome, XyError>,
    elapsed_ms: u64,
    timed_out: bool,
) -> SourceSearchResult {
    match result {
        Ok(outcome) => SourceSearchResult {
            source_url: source.url.clone(),
            source_name: source.name.clone(),
            ok: true,
            items: outcome.items,
            via: Some(outcome.via),
            used_key: outcome.used_key,
            warnings: outcome.warnings,
            error: None,
            timed_out,
            elapsed_ms,
        },
        Err(error) => SourceSearchResult {
            source_url: source.url.clone(),
            source_name: source.name.clone(),
            ok: false,
            items: Vec::new(),
            via: None,
            used_key: None,
            warnings: Vec::new(),
            error: Some(error),
            timed_out,
            elapsed_ms,
        },
    }
}
