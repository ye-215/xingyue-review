use crate::library::{Book, Chapter};

/// 章节文字过滤结果：标题与正文可分别被规则改写，缓存中仍保留原始正文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilteredChapterText {
    pub title: String,
    pub text: String,
    /// 非阻断降级原因（如替换规则读取失败/部分无效）；正文仍按可用规则展示。
    pub warning: Option<String>,
}

/// 章节文字过滤端口：由 Data/Platform 适配规则读取与替换执行，Core 只负责调用顺序。
pub trait ChapterTextFilterPort: Send + Sync {
    /// 当前已启用替换净化规则数（阅读页手动重净提示用，GAP-034）。
    fn enabled_rule_count(&self) -> usize {
        0
    }

    fn filter_chapter(
        &self,
        book: &Book,
        chapter: &Chapter,
        title: &str,
        text: &str,
    ) -> FilteredChapterText;
}
