//! 相邻章后台预排任务（XY-PLAN-025 §7.1）。
//!
//! 当前章进入 Ready 后由宿主触发：优先级 `下一章 > 上一章`，复用正文/净化/繁简/图片链路，
//! 只把排版结果写入几何窗口 current±1；切书、清缓存或离开阅读页后过期结果由作用域校验丢弃。

use super::feature::ReaderFeature;
use super::reapply::readable_index;
use crate::{Book, Chapter, LayoutSpec, LoadChapter};

/// 相邻章后台预排任务：在宿主工作线程执行，不触碰 UI 状态。
pub struct ReaderPrelayoutTask {
    load_chapter: LoadChapter,
    book: Book,
    scope: String,
    neighbors: Vec<(usize, Chapter)>,
    spec: LayoutSpec,
}

impl ReaderPrelayoutTask {
    /// 顺序预排相邻章；失败静默（当前章阅读不受影响），窗口/作用域过期结果由布局层丢弃。
    pub fn run(self) {
        for (chapter_index, chapter) in self.neighbors {
            let _ = self.load_chapter.prelayout_neighbor(
                &self.book,
                &chapter,
                &self.scope,
                chapter_index,
                &self.spec,
            );
        }
    }
}

impl ReaderFeature {
    /// 生成相邻章预排任务与去重键（书作用域 + 当前章 + 排版规格/翻页模式）。
    pub fn begin_neighbor_prelayout(&self) -> Option<(String, ReaderPrelayoutTask)> {
        let book = self.book.clone()?;
        let index = self.current_chapter_index()?;
        let mut neighbors = Vec::new();
        if let Some(next) = readable_index(&self.chapters, index + 1, true) {
            if let Some(chapter) = self.chapters.get(next).cloned() {
                neighbors.push((next, chapter));
            }
        }
        if index > 0 {
            if let Some(prev) = readable_index(&self.chapters, index - 1, false) {
                if prev != index && neighbors.first().map(|(i, _)| *i) != Some(prev) {
                    if let Some(chapter) = self.chapters.get(prev).cloned() {
                        neighbors.push((prev, chapter));
                    }
                }
            }
        }
        if neighbors.is_empty() {
            return None;
        }
        let scope = format!("{}\u{1f}{}", book.source_key, book.book_url);
        let spec = self.settings.layout_spec();
        let key = format!(
            "{scope}\u{1f}{index}\u{1f}{:?}\u{1f}{:?}",
            spec, self.settings.page_turn_mode
        );
        Some((
            key,
            ReaderPrelayoutTask {
                load_chapter: self.load_chapter.clone(),
                book,
                scope,
                neighbors,
                spec,
            },
        ))
    }
}
