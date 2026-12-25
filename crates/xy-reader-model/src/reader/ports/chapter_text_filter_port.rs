use crate::library::{Book, Chapter};

/// 章节文字过滤结果：标题与正文可分别被规则改写，缓存中仍保留原始正文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilteredChapterText {
    pub title: String,
    pub text: String,
}

/// 章节文字过滤端口：由 Data/Platform 适配规则读取与替换执行，Core 只负责调用顺序。
pub trait ChapterTextFilterPort: Send + Sync {
    fn filter_chapter(
        &self,
        book: &Book,
        chapter: &Chapter,
        title: &str,
        text: &str,
    ) -> FilteredChapterText;
}
