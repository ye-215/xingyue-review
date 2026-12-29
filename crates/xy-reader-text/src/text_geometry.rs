//! `TextChapterLayout` 几何窗口缓存接线（XY-PLAN-025 §7.1）。
//!
//! 桌面壳在章节排版完成、进入渲染前调用 `sync_current_geometry`，把排版快照按当前
//! 阅读模式放入 `GeometryCache`（分页丢连续布局、滚动丢分页场景），并释放
//! `last_render` 中的重复引用；之后渲染桥的 `last_render_snapshot` 统一从几何窗口读取。
//! 相邻章由后台预排写入同一窗口（只允许 current±1），切换命中时按输入签名复用布局。

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::snapshot_from_output;
use super::TextChapterLayout;
use crate::{GeometryCache, GeometryMode, LayoutOptions, PageRenderSnapshot};
use xy_reader_model::{ChapterImageRef, ChapterLayout, LayoutSpec, ReadingError};

#[derive(Default)]
pub(super) struct GeometryState {
    cache: GeometryCache,
    active: bool,
}

fn layout_signature(
    title: &str,
    text: &str,
    images: &[ChapterImageRef],
    spec: &LayoutSpec,
    options: &LayoutOptions,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    format!("{options:?}|{spec:?}|{title}").hash(&mut hasher);
    text.hash(&mut hasher);
    images.len().hash(&mut hasher);
    for image in images {
        image.id.hash(&mut hasher);
        image.anchor_char.hash(&mut hasher);
        image.url.hash(&mut hasher);
        image.alt.hash(&mut hasher);
        image.width_ratio.to_bits().hash(&mut hasher);
        image.height_over_width.to_bits().hash(&mut hasher);
        image.referer.hash(&mut hasher);
        image.headers.hash(&mut hasher);
        image.decode_kind.hash(&mut hasher);
    }
    hasher.finish()
}

impl TextChapterLayout {
    fn current_layout_signature(
        &self,
        title: &str,
        text: &str,
        images: &[ChapterImageRef],
        spec: &LayoutSpec,
    ) -> Option<u64> {
        let options = self.parley.options().ok()?;
        Some(layout_signature(title, text, images, spec, &options))
    }

    /// 几何窗口内已有同签名排版结果时直接复用（相邻章预排命中）。
    pub(super) fn cached_geometry_layout(
        &self,
        title: &str,
        text: &str,
        images: &[ChapterImageRef],
        spec: &LayoutSpec,
    ) -> Option<(ChapterLayout, PageRenderSnapshot)> {
        let signature = self.current_layout_signature(title, text, images, spec)?;
        let state = self.geometry.lock().ok()?;
        if !state.active {
            return None;
        }
        state
            .cache
            .find_by_signature(signature)
            .map(|(snapshot, layout)| (layout, snapshot))
    }

    /// 后台预排相邻章：仅写入当前章 ±1 窗口；排版在锁外执行，写入前复核作用域与窗口。
    pub(super) fn prelayout_geometry_chapter(
        &self,
        scope: &str,
        chapter_index: usize,
        title: &str,
        text: &str,
        images: &[ChapterImageRef],
        spec: &LayoutSpec,
    ) -> Result<(), ReadingError> {
        let Some(signature) = self.current_layout_signature(title, text, images, spec) else {
            return Ok(());
        };
        {
            let Ok(state) = self.geometry.lock() else {
                return Ok(());
            };
            if !state.active
                || state.cache.scope() != Some(scope)
                || !state.cache.allows_prelayout(chapter_index)
                || state.cache.has_layout(chapter_index, signature)
            {
                return Ok(());
            }
        }
        let output = self
            .parley
            .layout_chapter_with_scene(title, text, images, 0, spec)?;
        let snapshot = snapshot_from_output(title, &output);
        let Ok(mut state) = self.geometry.lock() else {
            return Ok(());
        };
        if state.active && state.cache.scope() == Some(scope) {
            state.cache.insert_neighbor_with_layout(
                chapter_index,
                snapshot,
                output.chapter,
                signature,
            );
        }
        Ok(())
    }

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
