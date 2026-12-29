//! 几何窗口缓存（XY-PLAN-025 §7.1）。
//!
//! 进程内只保留当前章及前后各 1 章（最多 3 章）的排版几何快照；分页模式丢弃连续滚动
//! 几何，滚动模式丢弃分页场景，二者不共存；16 MiB 为软上限（当前章永不因预算被淘汰，
//! 超限时先淘汰其它章节）；不落盘，切书/切模式/清缓存立即释放。

use std::collections::VecDeque;
use std::sync::Arc;

use xy_reader_model::ChapterLayout;

use crate::{
    ContinuousLayout, LayoutResult, PageIndex, PageItem, PageRenderSnapshot, PageScene, TextLine,
};

/// 几何窗口默认软上限：16 MiB。
pub const DEFAULT_GEOMETRY_CACHE_BYTES: usize = 16 * 1024 * 1024;
/// 窗口半径：当前章 ±1（最多 3 章）。
pub const GEOMETRY_WINDOW_RADIUS: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeometryMode {
    Paginated,
    Scroll,
}

#[derive(Clone)]
struct GeometryEntry {
    chapter_index: usize,
    snapshot: PageRenderSnapshot,
    /// 与快照同次排版的进度映射；相邻章预排命中时直接复用，避免重复排版。
    layout: Option<ChapterLayout>,
    /// 排版输入签名（标题/显示文本/图片/规格/视口）；0 表示旧路径写入、不可复用。
    signature: u64,
    bytes: usize,
}

/// 3 章几何 LRU 窗口：`entries` 前端为最近使用。
pub struct GeometryCache {
    capacity_bytes: usize,
    mode: GeometryMode,
    scope: Option<String>,
    current: Option<usize>,
    entries: VecDeque<GeometryEntry>,
}

impl Default for GeometryCache {
    fn default() -> Self {
        Self::new(DEFAULT_GEOMETRY_CACHE_BYTES)
    }
}

impl GeometryCache {
    pub fn new(capacity_bytes: usize) -> Self {
        Self {
            capacity_bytes,
            mode: GeometryMode::Paginated,
            scope: None,
            current: None,
            entries: VecDeque::new(),
        }
    }

    pub fn capacity_bytes(&self) -> usize {
        self.capacity_bytes
    }

    pub fn bytes(&self) -> usize {
        self.entries.iter().map(|entry| entry.bytes).sum()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn mode(&self) -> GeometryMode {
        self.mode
    }

    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    pub fn current_chapter(&self) -> Option<usize> {
        self.current
    }

    /// 切换书籍或阅读模式：只要作用域或模式变化就清空，分页/滚动几何不共存。
    pub fn set_scope(&mut self, scope: &str, mode: GeometryMode) {
        if self.scope.as_deref() != Some(scope) || self.mode != mode {
            self.clear();
            self.scope = Some(scope.to_owned());
            self.mode = mode;
        }
    }

    /// 切章：当前章设为 `chapter_index` 后立即淘汰窗口（±1）外章节。
    pub fn focus_chapter(&mut self, chapter_index: usize) {
        self.current = Some(chapter_index);
        self.evict_outside_window();
        self.evict_to_budget();
    }

    /// 写入当前章几何；按当前模式裁剪互斥布局并执行 3 章窗口与 16 MiB 软上限。
    pub fn insert(&mut self, chapter_index: usize, snapshot: PageRenderSnapshot) {
        self.store(chapter_index, snapshot, None, 0, true);
    }

    /// 预排相邻章（current±1），不改变当前章；窗口外请求直接丢弃。
    pub fn insert_neighbor(&mut self, chapter_index: usize, snapshot: PageRenderSnapshot) {
        let within = self
            .current
            .map(|current| chapter_index.abs_diff(current) <= GEOMETRY_WINDOW_RADIUS)
            .unwrap_or(true);
        if within {
            self.store(chapter_index, snapshot, None, 0, self.current.is_none());
        }
    }

    /// 写入相邻章预排结果（快照 + 可复用进度映射 + 输入签名）；窗口外直接丢弃。
    pub fn insert_neighbor_with_layout(
        &mut self,
        chapter_index: usize,
        snapshot: PageRenderSnapshot,
        layout: ChapterLayout,
        signature: u64,
    ) {
        let within = self
            .current
            .map(|current| chapter_index.abs_diff(current) <= GEOMETRY_WINDOW_RADIUS)
            .unwrap_or(true);
        if within {
            self.store(
                chapter_index,
                snapshot,
                Some(layout),
                signature,
                self.current.is_none(),
            );
        }
    }

    /// 指定章节是否已有同签名可复用布局。
    pub fn has_layout(&self, chapter_index: usize, signature: u64) -> bool {
        self.entries.iter().any(|entry| {
            entry.chapter_index == chapter_index
                && entry.signature == signature
                && entry.layout.is_some()
        })
    }

    /// 在窗口内按输入签名查找可复用布局与同次排版快照（相邻章预排命中）。
    pub fn find_by_signature(&self, signature: u64) -> Option<(PageRenderSnapshot, ChapterLayout)> {
        self.entries
            .iter()
            .find(|entry| entry.signature == signature && entry.layout.is_some())
            .and_then(|entry| {
                entry
                    .layout
                    .clone()
                    .map(|layout| (entry.snapshot.clone(), layout))
            })
    }

    /// 窗口内是否允许预排该章（仅 current±1，且不是当前章本身）。
    pub fn allows_prelayout(&self, chapter_index: usize) -> bool {
        self.current
            .map(|current| {
                chapter_index != current
                    && chapter_index.abs_diff(current) <= GEOMETRY_WINDOW_RADIUS
            })
            .unwrap_or(false)
    }

    fn store(
        &mut self,
        chapter_index: usize,
        snapshot: PageRenderSnapshot,
        layout: Option<ChapterLayout>,
        signature: u64,
        set_current: bool,
    ) {
        let trimmed = trim_snapshot(snapshot, self.mode);
        let layout_bytes = layout.as_ref().map(estimate_layout_bytes).unwrap_or(0);
        let bytes = estimate_snapshot_bytes(&trimmed) + layout_bytes;
        self.remove(chapter_index);
        self.entries.push_front(GeometryEntry {
            chapter_index,
            snapshot: trimmed,
            layout,
            signature,
            bytes,
        });
        if set_current {
            self.current = Some(chapter_index);
        }
        self.evict_outside_window();
        self.evict_to_budget();
    }

    /// 读取某章几何并将命中项提升为最近使用；过期或窗口外返回 `None`。
    pub fn get(&mut self, chapter_index: usize) -> Option<PageRenderSnapshot> {
        let pos = self
            .entries
            .iter()
            .position(|entry| entry.chapter_index == chapter_index)?;
        if let Some(entry) = self.entries.remove(pos) {
            let snapshot = entry.snapshot.clone();
            self.entries.push_front(entry);
            return Some(snapshot);
        }
        None
    }

    pub fn contains(&self, chapter_index: usize) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.chapter_index == chapter_index)
    }

    pub fn remove(&mut self, chapter_index: usize) -> bool {
        let before = self.entries.len();
        self.entries
            .retain(|entry| entry.chapter_index != chapter_index);
        self.entries.len() != before
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.current = None;
    }

    fn evict_outside_window(&mut self) {
        let Some(current) = self.current else {
            return;
        };
        self.entries
            .retain(|entry| entry.chapter_index.abs_diff(current) <= GEOMETRY_WINDOW_RADIUS);
        if self.entries.len() > GEOMETRY_WINDOW_RADIUS * 2 + 1 {
            self.entries.truncate(GEOMETRY_WINDOW_RADIUS * 2 + 1);
        }
    }

    fn evict_to_budget(&mut self) {
        while self.bytes() > self.capacity_bytes {
            let current = self.current;
            let Some(pos) = self
                .entries
                .iter()
                .rposition(|entry| Some(entry.chapter_index) != current)
            else {
                break; // 仅剩当前章：软上限不淘汰当前章
            };
            self.entries.remove(pos);
        }
    }
}

fn trim_snapshot(mut snapshot: PageRenderSnapshot, mode: GeometryMode) -> PageRenderSnapshot {
    match mode {
        GeometryMode::Paginated => {
            snapshot.continuous = None;
        }
        GeometryMode::Scroll => {
            snapshot.scene = Arc::new(LayoutResult {
                pages: Vec::new(),
                scenes: Vec::new(),
                resolved_fonts: snapshot.scene.resolved_fonts.clone(),
                fallback_chain: snapshot.scene.fallback_chain.clone(),
                missing_glyphs: snapshot.scene.missing_glyphs,
            });
        }
    }
    snapshot
}

fn estimate_layout_bytes(layout: &ChapterLayout) -> usize {
    std::mem::size_of::<ChapterLayout>()
        + layout.pages.len() * std::mem::size_of::<xy_reader_model::PageSpan>()
}

/// 几何占用估算：原文/行起点/场景与连续布局条目/字形；字体缓冲用 Arc 共享，不重复计。
pub fn estimate_snapshot_bytes(snapshot: &PageRenderSnapshot) -> usize {
    const STRUCT_OVERHEAD: usize = 256;
    let mut bytes = STRUCT_OVERHEAD;
    bytes += snapshot.chapter_text.len();
    bytes += snapshot.line_starts.len() * std::mem::size_of::<usize>();
    bytes += snapshot.chapter_title.len() + snapshot.font_fingerprint.len();
    bytes += snapshot.primary_font.len().min(64) + 128; // 仅元数据，不重复计共享字体字节
    if snapshot.fallback_font.is_some() {
        bytes += 128;
    }
    bytes += estimate_scene_bytes(&snapshot.scene);
    if let Some(continuous) = &snapshot.continuous {
        bytes += estimate_continuous_bytes(continuous);
    }
    bytes
}

fn estimate_item_bytes(item: &PageItem) -> usize {
    match item {
        PageItem::Line(line) => estimate_line_bytes(line),
        PageItem::Image(image) => 96 + image.id.len(),
        PageItem::Divider(_) => 48,
    }
}

fn estimate_line_bytes(line: &TextLine) -> usize {
    std::mem::size_of::<TextLine>()
        + line.text.len()
        + line.glyphs.len() * std::mem::size_of::<crate::PositionedGlyph>()
}

fn estimate_scene_bytes(layout: &LayoutResult) -> usize {
    128 + layout.pages.len() * std::mem::size_of::<PageIndex>()
        + layout
            .scenes
            .iter()
            .map(estimate_page_scene_bytes)
            .sum::<usize>()
        + (layout.resolved_fonts.len() + layout.fallback_chain.len()) * 160
}

fn estimate_page_scene_bytes(scene: &PageScene) -> usize {
    std::mem::size_of::<PageScene>() + scene.items.iter().map(estimate_item_bytes).sum::<usize>()
}

fn estimate_continuous_bytes(layout: &ContinuousLayout) -> usize {
    128 + layout.items.iter().map(estimate_item_bytes).sum::<usize>()
        + (layout.resolved_fonts.len() + layout.fallback_chain.len()) * 160
}

#[cfg(test)]
#[path = "geometry_cache_tests.rs"]
mod tests;
