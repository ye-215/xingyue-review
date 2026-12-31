//! 换源候选详情/目录/字数后台补齐任务（`XY-PLAN-030` Phase 3）。
//! 调用方（桌面壳补齐许可池）限制并发 8；单任务总预算 30s，随会话取消信号中止，不重试。

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::{
    BookDiscoveryPort, ReadingError, SourceCancel, SourceErrorKind, SourceFailure,
    SourceRequestContext,
};

/// 补齐成功后的候选行增量（按 `detail_key`/`source_key` 合并回会话）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchCandidateEnrichment {
    pub detail_key: String,
    pub source_key: String,
    pub source_name: String,
    pub book_url: String,
    pub name: String,
    pub author: String,
    pub chapter_count: usize,
}

#[derive(Clone)]
pub struct BookSwitchEnrichTask {
    discovery: Arc<dyn BookDiscoveryPort>,
    detail_key: String,
    source_key: String,
    source_name: String,
    cancel: SourceCancel,
    timeout_ms: u64,
}

impl BookSwitchEnrichTask {
    pub(crate) fn new(
        discovery: Arc<dyn BookDiscoveryPort>,
        detail_key: String,
        source_key: String,
        source_name: String,
        cancel: SourceCancel,
        timeout_ms: u64,
    ) -> Self {
        Self {
            discovery,
            detail_key,
            source_key,
            source_name,
            cancel,
            timeout_ms: timeout_ms.max(1),
        }
    }

    pub fn detail_key(&self) -> &str {
        &self.detail_key
    }

    pub fn run(self) -> Result<SwitchCandidateEnrichment, ReadingError> {
        let started = Instant::now();
        let budget = Duration::from_millis(self.timeout_ms);
        if self.cancel.is_cancelled() {
            return Err(cancelled(&self.detail_key));
        }
        let remaining = || budget.saturating_sub(started.elapsed()).as_millis().max(1) as u64;
        let ctx = SourceRequestContext::with_cancel(self.cancel.clone(), remaining());
        let detail = self.discovery.load_book_detail(&self.detail_key, &ctx)?;
        if self.cancel.is_cancelled() {
            return Err(cancelled(&self.detail_key));
        }
        let drafts = if detail.chapters.is_empty() {
            let toc_url = (!detail.toc_url.trim().is_empty()).then_some(detail.toc_url.as_str());
            let ctx = SourceRequestContext::with_cancel(self.cancel.clone(), remaining());
            self.discovery
                .fetch_chapters(&detail.source_key, &detail.book_url, toc_url, &ctx)?
        } else {
            detail.chapters
        };
        if self.cancel.is_cancelled() {
            return Err(cancelled(&self.detail_key));
        }
        let chapter_count = drafts.iter().filter(|chapter| !chapter.is_volume).count();
        if chapter_count == 0 {
            return Err(ReadingError::InvalidInput(
                "目标书源没有可阅读章节，暂不可用".into(),
            ));
        }
        Ok(SwitchCandidateEnrichment {
            detail_key: self.detail_key,
            source_key: if detail.source_key.trim().is_empty() {
                self.source_key
            } else {
                detail.source_key
            },
            source_name: if detail.source_name.trim().is_empty() {
                self.source_name
            } else {
                detail.source_name
            },
            book_url: detail.book_url,
            name: detail.name,
            author: detail.author,
            chapter_count,
        })
    }
}

fn cancelled(detail_key: &str) -> ReadingError {
    ReadingError::SourceFailed {
        failure: SourceFailure::new(
            SourceErrorKind::Cancelled,
            "info",
            detail_key,
            "",
            "换源会话已取消",
        ),
    }
}
