//! `TextChapterLayout` 几何窗口缓存接线（XY-PLAN-025 §7.1）。
//!
//! 桌面壳在章节排版完成、进入渲染前调用 `sync_current_geometry`，把排版快照按当前
//! 阅读模式放入 `GeometryCache`（分页丢连续布局、滚动丢分页场景），并释放
//! `last_render` 中的重复引用；之后渲染桥的 `last_render_snapshot` 统一从几何窗口读取。

use super::TextChapterLayout;
use crate::{GeometryCache, GeometryMode, PageRenderSnapshot};

#[derive(Default)]
pub(super) struct GeometryState {
    cache: GeometryCache,
    active: bool,
}

impl TextChapterLayout {
    /// 几何窗口激活时返回 `Some(当前章快照)`；未激活返回 `None` 交回旧的 `last_render` 路径。
    pub(super) fn active_geometry_snapshot(&self) -> Option<Option<PageRenderSnapshot>> {
        let mut state = self.geometry.lock().ok()?;
        if !state.active {
            return None;
        }
        let current = state.cache.current_chapter();
        Some(current.and_then(|index| state.cache.get(index)))
    }

    /// 桌面壳排版完成后同步当前书/模式/章节：按模式裁剪快照、切书或切模式清空窗口，
    /// 仅迁移标题匹配的本次排版快照，取消/过期任务的快照不会覆盖当前章。
    pub fn sync_current_geometry(
        &self,
        scope: &str,
        mode: GeometryMode,
        chapter_index: usize,
        expected_title: &str,
    ) {
        let snapshot = self
            .last_render
            .lock()
            .ok()
            .and_then(|mut guard| guard.take());
        let Ok(mut state) = self.geometry.lock() else {
            return;
        };
        state.cache.set_scope(scope, mode);
        state.active = true;
        state.cache.focus_chapter(chapter_index);
        if let Some(snapshot) = snapshot {
            let matches = expected_title.is_empty()
                || snapshot.chapter_title.is_empty()
                || snapshot.chapter_title == expected_title;
            if matches {
                state.cache.insert(chapter_index, snapshot);
            }
        }
    }

    /// 清空几何窗口但保留当前章快照到 `last_render`，供清缓存后的当前页继续显示。
    pub fn clear_geometry_cache(&self) {
        let preserved = {
            let Ok(mut state) = self.geometry.lock() else {
                return;
            };
            let current = state
                .cache
                .current_chapter()
                .and_then(|index| state.cache.get(index));
            let was_active = state.active;
            state.cache.clear();
            state.active = false;
            if was_active {
                current
            } else {
                None
            }
        };
        if let Some(snapshot) = preserved {
            if let Ok(mut guard) = self.last_render.lock() {
                *guard = Some(snapshot);
            }
        }
    }

    /// 切书时仅清空几何窗口（不触碰已排版好的新书 last_render 快照）。
    pub fn clear_geometry_window(&self) {
        if let Ok(mut state) = self.geometry.lock() {
            state.cache.clear();
            state.active = false;
        }
    }

    /// 切书/退出时彻底释放几何窗口与当前渲染快照。
    pub fn reset_geometry(&self) {
        if let Ok(mut state) = self.geometry.lock() {
            state.cache.clear();
            state.active = false;
        }
        if let Ok(mut guard) = self.last_render.lock() {
            *guard = None;
        }
    }

    /// 供诊断/测试读取几何窗口条目数与当前章索引。
    pub fn geometry_summary(&self) -> (usize, Option<usize>, bool) {
        self.geometry
            .lock()
            .map(|state| {
                (
                    state.cache.len(),
                    state.cache.current_chapter(),
                    state.active,
                )
            })
            .unwrap_or((0, None, false))
    }
}
