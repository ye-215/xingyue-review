//! EPUB 解析接口占位（T15 只留接口，不实现）。
//!
//! Phase 0 S4 已验证受控最小解析器可行（ADR-0006）；Phase 1a 先保证 Android TXT 可读，
//! EPUB 实现留待后续任务，接口与 [`crate::LocalParser`] 对齐，避免上层返工。

use std::path::Path;

use crate::error::LocalError;
use crate::{LocalDocument, LocalFormat, LocalOpenOptions, LocalParser};

/// EPUB 解析器占位：明确返回 `Unsupported`，不读取文件、不引入 zip/xml 依赖。
#[derive(Debug, Clone, Copy, Default)]
pub struct EpubParser;

impl LocalParser for EpubParser {
    fn format(&self) -> LocalFormat {
        LocalFormat::Epub
    }

    fn open(&self, _path: &Path, _options: &LocalOpenOptions) -> Result<LocalDocument, LocalError> {
        Err(LocalError::Unsupported {
            format: "EPUB".to_string(),
            message: "EPUB 解析接口已保留，T15 仅迁入 TXT，EPUB 实现待后续任务".to_string(),
        })
    }
}
