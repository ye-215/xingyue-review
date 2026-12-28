use std::sync::Arc;

use crate::search::{BookDiscoveryPort, SourceRequestContext};
use crate::ReadingError;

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
