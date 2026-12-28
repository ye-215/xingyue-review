use std::sync::Arc;

use crate::source::{
    BookSourceImportIssue, BookSourceImportPort, BookSourceImportSummary, BookSourceRepository,
    BookSourceWriteOutcome,
};
use crate::ReadingError;

#[derive(Clone)]
pub struct ImportBookSources {
    import: Arc<dyn BookSourceImportPort>,
    sources: Arc<dyn BookSourceRepository>,
}

impl ImportBookSources {
    pub fn new(
        import: Arc<dyn BookSourceImportPort>,
        sources: Arc<dyn BookSourceRepository>,
    ) -> Self {
        Self { import, sources }
    }

    /// 先解析校验，再逐条原子 upsert；合法条目可部分成功，非法条目不写库。
    pub fn execute(
        &self,
        json: &str,
        now_ms: i64,
    ) -> Result<BookSourceImportSummary, ReadingError> {
        let batch = self.import.parse_legado_json(json)?;
        let mut imported_count = 0usize;
        let mut updated_count = 0usize;
        let mut issues: Vec<BookSourceImportIssue> = batch.issues;

        for (draft_index, draft) in batch.drafts.iter().enumerate() {
            match self.sources.upsert_import_draft(draft, now_ms) {
                Ok(BookSourceWriteOutcome::Imported) => imported_count += 1,
                Ok(BookSourceWriteOutcome::Updated) => updated_count += 1,
                Err(error) => {
                    // 写入失败属于存储/适配技术错误：原始错误只进日志，摘要只展示安全中文原因。
                    eprintln!("book source import write failed: {error}");
                    let message = match &error {
                        ReadingError::InvalidInput(detail) => detail.clone(),
                        _ => "书源写入失败，请稍后重试".into(),
                    };
                    issues.push(BookSourceImportIssue {
                        index: draft_index,
                        source_url: Some(draft.source_url.clone()),
                        message,
                    });
                }
            }
        }

        let failed_count = issues.len();
        if imported_count == 0 && updated_count == 0 && failed_count > 0 {
            return Err(ReadingError::InvalidInput(issues[0].message.clone()));
        }

        Ok(BookSourceImportSummary {
            imported_count,
            updated_count,
            failed_count,
            issues,
        })
    }
}
