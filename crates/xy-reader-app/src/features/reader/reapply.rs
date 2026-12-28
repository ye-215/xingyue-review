//! 阅读章节刷新/手动替换净化的原始章节输入与规则计数（GAP-030/034）。
use super::feature::{ReaderChapterTask, ReaderFeature};
use crate::Chapter;

impl ReaderFeature {
    /// 当前章对应的目录原始章节对象（不携带标题净化结果），供刷新/重试/重新净化使用。
    pub(super) fn current_catalog_chapter(&self) -> Option<Chapter> {
        let current = self.chapter.as_ref()?;
        let catalog = Self::select_chapter_index(&self.chapters, current.chapter_index)
            .and_then(|index| self.chapters.get(index).cloned());
        catalog.or_else(|| Some(current.clone()))
    }

    /// 当前已启用替换净化规则数（阅读菜单副标题/手动重净提示用）。
    pub fn replace_rule_count(&self) -> usize {
        self.load_chapter.enabled_replace_rule_count()
    }

    /// 基于目录原始章节重新执行替换净化与排版，保留当前偏移（超长时按过滤后长度 clamp）。
    pub fn begin_reapply_replace_filter(&mut self) -> Option<ReaderChapterTask> {
        let chapter = self.current_catalog_chapter()?;
        let book = self.book.clone()?;
        Some(self.make_chapter_task(book, chapter, self.offset))
    }

    /// 同步手动重净（兼容测试/非 UI 入口）；返回是否成功。
    pub fn reapply_replace_filter(&mut self) -> bool {
        match self.begin_reapply_replace_filter() {
            Some(task) => {
                let outcome = task.run();
                self.finish_chapter_load(outcome)
            }
            None => false,
        }
    }
}
