//! `TextChapterLayout`：Parley 单一真源章节排版适配器（XY-PLAN-015 Phase 3/8）。
//!
//! Phase 8 已删除旧兼容排版引擎回退路径：生产与测试都只经 `ParleyChapterAdapter`
//! 产出分页 `ChapterLayout`、页图场景与整章连续布局，不再内嵌旧排版字体或按环境变量切换。

use std::sync::{Arc, Mutex};

use super::parley_adapter::{FontStackProvider, ParleyChapterAdapter, ParleyChapterOutput};
use crate::{ContinuousLayout, FontStack, LayoutOptions};

#[path = "text_geometry.rs"]
mod text_geometry;
use text_geometry::GeometryState;
use xy_reader_model::{
    ChapterImageRef, ChapterLayout, ChapterLayoutPort, LayoutSpec, ReadingError,
};

/// 最近一次成功章节排版的渲染快照（Phase 5 渲染桥）。
///
/// 只保留场景、字体字节与身份指纹，不反向进入 ReaderUiState；进度仍由 `ChapterLayout` 管理。
#[derive(Clone)]
pub struct PageRenderSnapshot {
    pub chapter_title: String,
    pub scene: Arc<crate::LayoutResult>,
    /// 整章连续布局（当前唯一 Parley 链路始终产出；保留 `Option` 以表达尚无快照语义）。
    pub continuous: Option<Arc<ContinuousLayout>>,
    /// 章节块起点表与原文：滚动偏移 ↔ 正文字符偏移 / 选区文本共用。
    pub line_starts: Arc<Vec<usize>>,
    pub chapter_text: Arc<str>,
    pub primary_font: Arc<[u8]>,
    pub fallback_font: Option<Arc<[u8]>>,
    pub font_fingerprint: String,
    pub script_fingerprint: u64,
}

impl PageRenderSnapshot {
    pub fn page_count(&self) -> usize {
        self.scene.scenes.len()
    }

    pub fn page_scene(&self, page: usize) -> Option<&crate::PageScene> {
        self.scene.scenes.iter().find(|scene| scene.page == page)
    }

    pub fn char_count(&self) -> usize {
        self.chapter_text.chars().count()
    }

    /// 滚动模式总高度（整章连续布局）；尚无快照时返回 `None`。
    pub fn continuous_height(&self) -> Option<f32> {
        self.continuous.as_ref().map(|layout| layout.height)
    }

    /// 视口顶部可滚动上限。
    pub fn continuous_max_scroll(&self, viewport_height: f32) -> Option<f32> {
        self.continuous
            .as_ref()
            .map(|layout| layout.max_scroll(viewport_height))
    }

    /// 原文锚点（章节字符偏移）→ 滚动视口 y；用于模式切换、恢复阅读与设置/宽度重排。
    pub fn continuous_scroll_y_for_offset(
        &self,
        char_offset: usize,
        viewport_height: f32,
    ) -> Option<f32> {
        let layout = self.continuous.as_ref()?;
        layout.scroll_y_for_char_offset(char_offset, &self.line_starts, viewport_height)
    }

    /// 滚动视口 y → 视口顶部正文行的章节字符偏移。
    pub fn continuous_offset_for_scroll_y(&self, scroll_y: f32) -> Option<usize> {
        let layout = self.continuous.as_ref()?;
        Some(layout.char_offset_for_scroll_y(scroll_y, &self.line_starts, self.char_count()))
    }

    /// 按滚动偏移切片当前视口场景；不重排整章，只克隆可见行盒/图片/分隔线。
    pub fn continuous_viewport_scene(
        &self,
        scroll_y: f32,
        viewport_height: f32,
    ) -> Option<crate::PageScene> {
        let layout = self.continuous.as_ref()?;
        Some(layout.viewport_scene(scroll_y, viewport_height, 0))
    }

    /// 按章节字符偏移取原文子串（滚动选区跨出视口时仍取完整原文）。
    pub fn chapter_text_range(&self, start: usize, end: usize) -> String {
        let total = self.char_count();
        let start = start.min(total);
        let end = end.min(total).max(start);
        self.chapter_text
            .chars()
            .skip(start)
            .take(end - start)
            .collect()
    }
}

/// 章节排版适配器：进度映射输出 `ChapterLayout`，并保留最近页场景/连续布局供页图渲染。
pub struct TextChapterLayout {
    parley: ParleyChapterAdapter,
    last_render: Mutex<Option<PageRenderSnapshot>>,
    /// 几何窗口缓存（XY-PLAN-025 §7.1）：桌面壳按书/模式/章节同步后作为渲染快照来源。
    geometry: Mutex<GeometryState>,
}

fn snapshot_from_output(chapter_title: &str, output: &ParleyChapterOutput) -> PageRenderSnapshot {
    PageRenderSnapshot {
        chapter_title: chapter_title.to_string(),
        scene: output.scene.clone(),
        continuous: Some(Arc::new(output.continuous.clone())),
        line_starts: output.line_starts.clone(),
        chapter_text: output.chapter_text.clone(),
        primary_font: output.stack.primary().bytes.clone(),
        fallback_font: output.stack.system_default().map(|face| face.bytes.clone()),
        font_fingerprint: output.stack.fingerprint_sha256(),
        script_fingerprint: output.script_fingerprint,
    }
}

impl TextChapterLayout {
    /// Parley 主链路模式：字体逻辑 ID 经 `FontStackProvider`（平台字体注册表）解析为
    /// 受限字体栈（选中字体 + 系统默认回退）；每次按字体指纹复用引擎。
    pub fn with_font_provider(
        options: LayoutOptions,
        provider: Arc<dyn FontStackProvider>,
        opencc_version: impl Into<String>,
    ) -> Result<Self, ReadingError> {
        Ok(Self {
            parley: ParleyChapterAdapter::new(options, provider, opencc_version),
            last_render: Mutex::new(None),
            geometry: Mutex::new(GeometryState::default()),
        })
    }

    /// Parley 主链路固定字体栈便利构造（单字体测试/装配）。
    pub fn with_font_stack(
        options: LayoutOptions,
        stack: FontStack,
        opencc_version: impl Into<String>,
    ) -> Result<Self, ReadingError> {
        Self::with_font_provider(
            options,
            Arc::new(super::parley_adapter::FixedFontStackProvider(stack)),
            opencc_version,
        )
    }

    /// 取最近一次成功排版的页面场景/字体快照；供壳层组合根渲染当前页，不进入核心状态。
    pub fn last_render_snapshot(&self) -> Option<PageRenderSnapshot> {
        if let Some(active) = self.active_geometry_snapshot() {
            return active;
        }
        self.last_render.lock().ok().and_then(|guard| guard.clone())
    }

    fn remember_render(&self, snapshot: PageRenderSnapshot) {
        if let Ok(mut guard) = self.last_render.lock() {
            *guard = Some(snapshot);
        }
    }

    pub fn options(&self) -> Result<LayoutOptions, ReadingError> {
        self.parley.options()
    }
}

impl ChapterLayoutPort for TextChapterLayout {
    fn update_viewport(&self, width: f32, height: f32) -> Result<(), ReadingError> {
        self.clear_geometry_cache();
        self.parley.update_viewport(width, height)
    }

    fn layout_chapter(
        &self,
        chapter_title: &str,
        text: &str,
        requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<ChapterLayout, ReadingError> {
        self.layout_chapter_with_images(chapter_title, text, &[], requested_offset, spec)
    }

    fn layout_chapter_with_images(
        &self,
        chapter_title: &str,
        text: &str,
        images: &[ChapterImageRef],
        requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<ChapterLayout, ReadingError> {
        if let Some((layout, snapshot)) =
            self.cached_geometry_layout(chapter_title, text, images, spec)
        {
            // 命中预排布局时同时带上同次快照，切章同步可迁移到新章节索引，避免窗口外被淘汰后空页。
            self.remember_render(snapshot);
            return Ok(layout);
        }
        let output = self.parley.layout_chapter_with_scene(
            chapter_title,
            text,
            images,
            requested_offset,
            spec,
        )?;
        let snapshot = snapshot_from_output(chapter_title, &output);
        self.remember_render(snapshot);
        Ok(output.chapter)
    }

    fn prelayout_chapter_with_images(
        &self,
        scope: &str,
        chapter_index: usize,
        title: &str,
        text: &str,
        images: &[ChapterImageRef],
        spec: &LayoutSpec,
    ) -> Result<(), ReadingError> {
        self.prelayout_geometry_chapter(scope, chapter_index, title, text, images, spec)
    }
}

#[cfg(test)]
#[path = "text_layout_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "text_geometry_tests.rs"]
mod geometry_tests;
