//! Parley 主链路版本/繁简身份与一次性入口（从 `parley_layout` 拆分，控制单文件规模）。

use serde::{Deserialize, Serialize};

use crate::{ChapterDoc, FontStack, LayoutError, LayoutOptions, LayoutResult, ParleyLayoutEngine};

/// 新 Parley 主链路实现版本（参与布局缓存键）。
pub const PARLEY_PIPELINE_VERSION: &str = "parley-0.14/strict/breakword/phase4-v1";

/// 繁简转换缓存身份（由共享文本/Feature 层提供；xy-reader-text 不依赖 OpenCC）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptIdentity {
    pub mode: String,
    pub convert: bool,
    pub opencc_version: String,
}

impl Default for ScriptIdentity {
    fn default() -> Self {
        Self {
            mode: "simplified".to_string(),
            convert: false,
            opencc_version: "none".to_string(),
        }
    }
}

/// 一次性新链路排版入口（便于测试与探针）。
pub fn layout_chapter_parley(
    stack: FontStack,
    doc: &ChapterDoc,
    opts: &LayoutOptions,
) -> Result<LayoutResult, LayoutError> {
    let mut engine = ParleyLayoutEngine::new(stack)?;
    engine.try_layout(doc, opts)
}
