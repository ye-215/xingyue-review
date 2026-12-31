use std::sync::Arc;

use crate::search::{BookDiscoveryPort, SourceRequestContext};
use crate::ReadingError;
use xy_reader_model::{
    BookSource, BookSourceCheckPort, SourceCheckResumeState, SourceCheckSessionLimits,
    SourceCheckStage, SourceCheckStatus,
};

/// 单个候选书源的真实校验结果（GAP-037）：重新拉取详情/目录后统计可阅读正文章。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedSourceCandidate {
    pub chapter_count: usize,
}

/// 换源候选逐条校验：真实调用发现端口加载详情/目录，失败返回安全错误。
#[derive(Clone)]
pub struct VerifyBookSourceCandidate {
    discovery: Arc<dyn BookDiscoveryPort>,
}

impl VerifyBookSourceCandidate {
    pub fn new(discovery: Arc<dyn BookDiscoveryPort>) -> Self {
        Self { discovery }
    }

    pub fn execute(&self, detail_key: &str) -> Result<VerifiedSourceCandidate, ReadingError> {
        if detail_key.trim().is_empty() {
            return Err(ReadingError::InvalidInput("候选书源标识不能为空".into()));
        }
        let ctx = SourceRequestContext::default();
        let detail = self.discovery.load_book_detail(detail_key, &ctx)?;
        let drafts = if detail.chapters.is_empty() {
            let toc_url = if detail.toc_url.trim().is_empty() {
                None
            } else {
                Some(detail.toc_url.as_str())
            };
            self.discovery
                .fetch_chapters(&detail.source_key, &detail.book_url, toc_url, &ctx)?
        } else {
            detail.chapters
        };
        let readable = drafts.iter().filter(|chapter| !chapter.is_volume).count();
        if readable == 0 {
            return Err(ReadingError::InvalidInput(
                "目标书源没有可阅读章节，暂不可用".into(),
            ));
        }
        Ok(VerifiedSourceCandidate {
            chapter_count: readable,
        })
    }
}

/// 用统一校验管线校验单个候选/书源（`XY-PLAN-030` Phase 4）：只有静态与真实探测全通过才返回可读章节数。
/// 失败信息只暴露阶段与稳定文案，不向 UI 泄漏请求 URL/规则正文。
pub fn verify_source_with_check(
    port: Arc<dyn BookSourceCheckPort>,
    source: &BookSource,
    limits: &SourceCheckSessionLimits,
) -> Result<VerifiedSourceCandidate, ReadingError> {
    if source.source_url.trim().is_empty() {
        return Err(ReadingError::InvalidInput("书源地址不能为空".into()));
    }
    let ctx = SourceRequestContext::default();
    let outcome = port.check_sources_session(
        std::slice::from_ref(source),
        &ctx,
        None::<&SourceCheckResumeState>,
        limits,
        &|_| {},
    )?;
    let Some(result) = outcome.results.into_iter().next() else {
        return Err(ReadingError::InvalidInput("书源校验未返回结果".into()));
    };
    if result.status == SourceCheckStatus::Passed {
        return Ok(VerifiedSourceCandidate {
            chapter_count: result.chapters_checked.max(1),
        });
    }
    if result.status == SourceCheckStatus::Cancelled {
        return Err(ReadingError::InvalidInput("书源校验已取消".into()));
    }
    let stage = result.failed_stage.map(stage_label).unwrap_or("未知阶段");
    let _ = outcome.snapshot;
    Err(ReadingError::InvalidInput(format!(
        "目标书源校验失败（{stage}），暂不可用"
    )))
}

fn stage_label(stage: SourceCheckStage) -> &'static str {
    match stage {
        SourceCheckStage::Static => "静态编译/规则诊断",
        SourceCheckStage::Search => "搜索",
        SourceCheckStage::Explore => "发现",
        SourceCheckStage::Detail => "详情",
        SourceCheckStage::Toc => "目录",
        SourceCheckStage::Content => "正文",
    }
}
