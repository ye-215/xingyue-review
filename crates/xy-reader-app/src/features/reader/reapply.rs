//! 阅读章节刷新/手动替换净化的原始章节输入与规则计数（GAP-030/034）。
use super::feature::{ReaderChapterTask, ReaderFeature};
use crate::Chapter;

/// GAP-050：从 start 起按方向查找可读正文章（跳过 is_volume 卷条）。
pub(super) fn readable_index(chapters: &[Chapter], start: usize, forward: bool) -> Option<usize> {
    if chapters.is_empty() {
        return None;
    }
    if forward {
        (start.min(chapters.len())..chapters.len()).find(|&i| !chapters[i].is_volume)
    } else if start < chapters.len() {
        (0..=start)
            .rev()
            .find(|&i| !chapters.get(i).map(|c| c.is_volume).unwrap_or(true))
    } else {
        chapters.iter().rposition(|c| !c.is_volume)
    }
}

/// 目标章节定位：先按章节序号字段匹配，再按目录下标兜底；命中卷条时跳到下一正文章。
pub(super) fn select_chapter_index(chapters: &[Chapter], chapter_index: i64) -> Option<usize> {
    let raw = chapters
        .iter()
        .position(|chapter| chapter.chapter_index == chapter_index)
        .or_else(|| {
            usize::try_from(chapter_index)
                .ok()
                .filter(|i| *i < chapters.len())
        })?;
    readable_index(chapters, raw, true)
}

/// GAP-050：打开书籍时定位目标正文章；目标/续读章为卷条时跳到下一正文章，避免空白页。
pub(super) fn resolve_open_chapter(
    chapters: &[Chapter],
    target: Option<(i64, i64)>,
    fallback: &Chapter,
    anchor_offset: i64,
) -> (Chapter, i64) {
    let (requested, offset) = match target {
        Some((chapter_index, chapter_offset)) => (chapter_index, chapter_offset.max(0)),
        None => (fallback.chapter_index, anchor_offset),
    };
    let selected = select_chapter_index(chapters, requested)
        .and_then(|index| chapters.get(index).cloned())
        .unwrap_or_else(|| fallback.clone());
    (selected, offset)
}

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
