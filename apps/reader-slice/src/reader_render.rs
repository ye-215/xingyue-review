//! 壳层渲染桥：从最近章节排版快照取当前页场景，经 `xy-reader-render` 输出 RGBA 页图。
//!
//! 属于组合根/壳层职责（XY-ARCH-007 G7）：Core 不依赖 `xy-reader-text`/`xy-reader-render`，
//! `ReaderUiState` 不携带 `PageScene`；核心进度仍由 `ChapterLayout` 管理。

use std::sync::Arc;

use xy_reader_render::{
    cache_key_with, stream_cache_key, PageCache, PageRenderer, RenderContextKey, RenderTheme,
    StreamCache, DEFAULT_PAGE_CACHE_BYTES, DEFAULT_STREAM_CACHE_BYTES,
};
use xy_reader_text::{PageRenderSnapshot, TextChapterLayout};

use crate::reader_page::ReaderPageGeometry;

/// 已光栅化的当前页（RGBA8 整页 + 同坐标系选区几何）。
pub(crate) struct RenderedPage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub geometry: ReaderPageGeometry,
}

/// 滚动模式固定瓦片逻辑高度；视口由 1–2 张瓦片拼接，滑出后由 LRU 回收。
pub(crate) const SCROLL_TILE_HEIGHT: f32 = 512.0;

pub(crate) struct ReaderPageRenderer {
    layout: Arc<TextChapterLayout>,
    renderer: Option<PageRenderer>,
    renderer_key: String,
    cache: PageCache,
    stream_cache: StreamCache,
}

impl ReaderPageRenderer {
    pub(crate) fn new(layout: Arc<TextChapterLayout>) -> Self {
        Self {
            layout,
            renderer: None,
            renderer_key: String::new(),
            cache: PageCache::new(DEFAULT_PAGE_CACHE_BYTES),
            stream_cache: StreamCache::new(DEFAULT_STREAM_CACHE_BYTES),
        }
    }

    /// 渲染当前章节的指定页；无快照/章节不匹配/页不存在时返回 `None`，不猜测内容。
    pub(crate) fn render_page(
        &mut self,
        expected_chapter_title: &str,
        page: usize,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<Option<RenderedPage>, String> {
        let Some(snapshot) = self.layout.last_render_snapshot() else {
            return Ok(None);
        };
        if !expected_chapter_title.is_empty()
            && !snapshot.chapter_title.is_empty()
            && snapshot.chapter_title != expected_chapter_title
        {
            return Ok(None);
        }
        let Some(scene) = snapshot.page_scene(page) else {
            return Ok(None);
        };
        self.ensure_renderer(&snapshot)?;
        let context = RenderContextKey::new(
            dpr,
            hash_label(&snapshot.font_fingerprint),
            snapshot.script_fingerprint,
        );
        let key = cache_key_with(scene, theme, context);
        let dpr_value = context.dpr();
        let frame = {
            let renderer = self
                .renderer
                .as_mut()
                .ok_or_else(|| "页面渲染器未初始化".to_string())?;
            let cached = self
                .cache
                .get_or_render(key, || {
                    renderer.render_scene_with_dpr(scene, theme, dpr_value)
                })
                .map_err(|error| error.to_string())?;
            (cached.width, cached.height, cached.rgba.clone())
        };
        let geometry = ReaderPageGeometry::from_scene(scene);
        Ok(Some(RenderedPage {
            width: frame.0,
            height: frame.1,
            rgba: frame.2,
            geometry,
        }))
    }

    /// 滚动模式总高度 / 视口高度 / 可滚动上限（仅 Parley 快照可用）。
    pub(crate) fn scroll_metrics(&self, expected_chapter_title: &str) -> Option<(f32, f32, f32)> {
        let snapshot = self.layout.last_render_snapshot()?;
        if !expected_chapter_title.is_empty()
            && !snapshot.chapter_title.is_empty()
            && snapshot.chapter_title != expected_chapter_title
        {
            return None;
        }
        let viewport_height = self.layout.options().ok()?.viewport.1;
        let total = snapshot.continuous_height()?;
        let max_scroll = snapshot.continuous_max_scroll(viewport_height)?;
        Some((total, viewport_height, max_scroll))
    }

    /// 当前章节整章连续布局指纹；用于检测设置/宽度/字体变化后的重排。
    pub(crate) fn scroll_layout_fingerprint(&self, expected_chapter_title: &str) -> Option<u64> {
        let snapshot = self.layout.last_render_snapshot()?;
        if !expected_chapter_title.is_empty()
            && !snapshot.chapter_title.is_empty()
            && snapshot.chapter_title != expected_chapter_title
        {
            return None;
        }
        snapshot
            .continuous
            .as_ref()
            .map(|layout| layout.fingerprint)
    }

    /// 原文锚点 → 滚动偏移；用于进入滚动模式、恢复阅读、设置/宽度重排与目录跳转。
    pub(crate) fn scroll_y_for_offset(
        &self,
        expected_chapter_title: &str,
        char_offset: usize,
    ) -> Option<f32> {
        let snapshot = self.layout.last_render_snapshot()?;
        if !expected_chapter_title.is_empty()
            && !snapshot.chapter_title.is_empty()
            && snapshot.chapter_title != expected_chapter_title
        {
            return None;
        }
        let viewport_height = self.layout.options().ok()?.viewport.1;
        snapshot.continuous_scroll_y_for_offset(char_offset, viewport_height)
    }

    /// 滚动偏移 → 顶部正文行的章节字符偏移（章末后回退最后一个字）。
    pub(crate) fn offset_for_scroll_y(
        &self,
        expected_chapter_title: &str,
        scroll_y: f32,
    ) -> Option<usize> {
        let snapshot = self.layout.last_render_snapshot()?;
        if !expected_chapter_title.is_empty()
            && !snapshot.chapter_title.is_empty()
            && snapshot.chapter_title != expected_chapter_title
        {
            return None;
        }
        snapshot.continuous_offset_for_scroll_y(scroll_y)
    }

    /// 滚动选区文本：直接按章节字符偏移取整章原文（跨出当前视口也完整）。
    pub(crate) fn chapter_text_range(
        &self,
        expected_chapter_title: &str,
        start: usize,
        end: usize,
    ) -> Option<String> {
        let snapshot = self.layout.last_render_snapshot()?;
        if !expected_chapter_title.is_empty()
            && !snapshot.chapter_title.is_empty()
            && snapshot.chapter_title != expected_chapter_title
        {
            return None;
        }
        Some(snapshot.chapter_text_range(start, end))
    }

    /// 滚动模式视口渲染：按当前 `scroll_y` 只渲染/复用可见瓦片并拼成视口帧。
    pub(crate) fn render_scroll_viewport(
        &mut self,
        expected_chapter_title: &str,
        scroll_y: f32,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<Option<RenderedPage>, String> {
        let Some(snapshot) = self.layout.last_render_snapshot() else {
            return Ok(None);
        };
        if !expected_chapter_title.is_empty()
            && !snapshot.chapter_title.is_empty()
            && snapshot.chapter_title != expected_chapter_title
        {
            return Ok(None);
        }
        let Some(continuous) = snapshot.continuous.clone() else {
            return Ok(None);
        };
        let options = self.layout.options().map_err(|error| error.to_string())?;
        let viewport_height = options.viewport.1.max(1.0);
        let scroll_y = scroll_y.clamp(0.0, continuous.max_scroll(viewport_height));
        self.ensure_renderer(&snapshot)?;
        let context = RenderContextKey::new(
            dpr,
            hash_label(&snapshot.font_fingerprint),
            snapshot.script_fingerprint,
        );
        let dpr_value = context.dpr();

        // 输出视口帧；先铺主题背景，瓦片只覆盖与视口相交的像素行。
        let out_w = (continuous.width * dpr_value).round().max(1.0) as usize;
        let out_h = (viewport_height * dpr_value).round().max(1.0) as usize;
        let mut rgba = vec![0u8; out_w * out_h * 4];
        let [br, bg, bb] = theme.background;
        for pixel in rgba.chunks_exact_mut(4) {
            pixel[0] = br;
            pixel[1] = bg;
            pixel[2] = bb;
            pixel[3] = 255;
        }

        let first_tile = (scroll_y / SCROLL_TILE_HEIGHT).floor().max(0.0) as usize;
        let total_tiles = (continuous.height / SCROLL_TILE_HEIGHT).ceil().max(1.0) as usize;
        // 视口底边恰好落在瓦片边界时，下半瓦片不参与当前视口，避免多渲染/多预取空瓦片。
        let last_tile = (((scroll_y + viewport_height) / SCROLL_TILE_HEIGHT).ceil() as usize)
            .saturating_sub(1)
            .min(total_tiles.saturating_sub(1))
            .max(first_tile);

        {
            let Self {
                renderer,
                stream_cache,
                ..
            } = self;
            let renderer = renderer
                .as_mut()
                .ok_or_else(|| "页面渲染器未初始化".to_string())?;
            for tile_index in first_tile..=last_tile {
                let tile_scene = continuous.tile_scene(tile_index, SCROLL_TILE_HEIGHT);
                let (block_first, block_last) = tile_block_range(&tile_scene);
                let key = stream_cache_key(
                    &tile_scene,
                    continuous.fingerprint,
                    continuous.width,
                    block_first,
                    block_last,
                    tile_index,
                    SCROLL_TILE_HEIGHT,
                    theme,
                    context,
                );
                let frame = stream_cache
                    .get_or_render(key, || {
                        renderer.render_scene_with_dpr(&tile_scene, theme, dpr_value)
                    })
                    .map_err(|error| error.to_string())?;
                let frame: &xy_reader_render::PageFrame = frame.as_frame();
                blit_tile_into_viewport(
                    frame,
                    &mut rgba,
                    out_w,
                    out_h,
                    tile_index as f32 * SCROLL_TILE_HEIGHT,
                    scroll_y,
                    viewport_height,
                    dpr_value,
                );
            }
            // 可预取下一块：滚轮继续向下时减少首帧冷启动；不进入当前合成帧。
            let prefetch = last_tile + 1;
            if prefetch < total_tiles {
                let tile_scene = continuous.tile_scene(prefetch, SCROLL_TILE_HEIGHT);
                let (block_first, block_last) = tile_block_range(&tile_scene);
                let key = stream_cache_key(
                    &tile_scene,
                    continuous.fingerprint,
                    continuous.width,
                    block_first,
                    block_last,
                    prefetch,
                    SCROLL_TILE_HEIGHT,
                    theme,
                    context,
                );
                let _ = stream_cache.get_or_render(key, || {
                    renderer.render_scene_with_dpr(&tile_scene, theme, dpr_value)
                });
            }
        }

        let viewport_scene = continuous.viewport_scene(scroll_y, viewport_height, 0);
        let geometry =
            ReaderPageGeometry::from_scene_with_block_bases(&viewport_scene, &snapshot.line_starts);
        Ok(Some(RenderedPage {
            width: out_w as u32,
            height: out_h as u32,
            rgba,
            geometry,
        }))
    }

    fn ensure_renderer(&mut self, snapshot: &PageRenderSnapshot) -> Result<(), String> {
        let key = format!(
            "{}:{}:{}",
            snapshot.font_fingerprint,
            snapshot.primary_font.len(),
            snapshot
                .fallback_font
                .as_ref()
                .map(|bytes| bytes.len())
                .unwrap_or(0)
        );
        if self.renderer.is_some() && self.renderer_key == key {
            return Ok(());
        }
        let renderer = PageRenderer::new_with_fallback(
            &snapshot.primary_font,
            snapshot.fallback_font.as_deref(),
        )
        .map_err(|error| error.to_string())?;
        self.renderer = Some(renderer);
        self.renderer_key = key;
        // 字体/回退链变化后旧瓦片不再复用；布局键同样会隔离，但主动回收更省内存。
        self.stream_cache.clear();
        Ok(())
    }
}

fn tile_block_range(scene: &xy_reader_render::PageScene) -> (usize, usize) {
    let mut first = usize::MAX;
    let mut last = 0usize;
    let mut any = false;
    for item in &scene.items {
        let block = match item {
            xy_reader_render::PageItem::Line(line) => line.block_idx,
            xy_reader_render::PageItem::Image(image) => image.block_idx,
            xy_reader_render::PageItem::Divider(divider) => divider.block_idx,
        };
        first = first.min(block);
        last = last.max(block);
        any = true;
    }
    if any {
        (first, last)
    } else {
        (0, 0)
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_tile_into_viewport(
    tile: &xy_reader_render::PageFrame,
    viewport: &mut [u8],
    out_w: usize,
    out_h: usize,
    tile_top: f32,
    scroll_y: f32,
    viewport_height: f32,
    dpr: f32,
) {
    let visible_top = tile_top.max(scroll_y);
    let visible_bottom = (tile_top + SCROLL_TILE_HEIGHT).min(scroll_y + viewport_height);
    if visible_bottom <= visible_top {
        return;
    }
    let src_row_start = ((visible_top - tile_top) * dpr).round().max(0.0) as usize;
    // 目标行按“相对视口的绝对像素边界”取整，保证相邻瓦片在小数 DPR 下也无缝衔接。
    let dst_row_start = ((visible_top - scroll_y) * dpr).round().max(0.0) as usize;
    let dst_row_end = (((visible_bottom - scroll_y) * dpr).round().max(0.0) as usize).min(out_h);
    let rows = dst_row_end
        .saturating_sub(dst_row_start)
        .min((tile.height as usize).saturating_sub(src_row_start));
    let cols = (tile.width as usize).min(out_w);
    let row_bytes = cols * 4;
    for row in 0..rows {
        let src = (src_row_start + row) * tile.width as usize * 4;
        let dst = (dst_row_start + row) * out_w * 4;
        viewport[dst..dst + row_bytes].copy_from_slice(&tile.rgba[src..src + row_bytes]);
    }
}

fn hash_label(label: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in label.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_model::{ChapterLayoutPort, LayoutSpec};
    use xy_reader_text::LayoutOptions;

    fn load_font() -> Vec<u8> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/XingYueTestSans.otf"
        );
        std::fs::read(path).expect("read test font")
    }

    #[test]
    fn renders_current_page_from_layout_snapshot() {
        let stack = xy_reader_text::FontStack::new(
            xy_reader_text::FontFace::new(
                xy_reader_text::SYSTEM_DEFAULT_FONT_ID,
                "",
                xy_reader_text::FontSource::System,
                load_font(),
                0,
            )
            .unwrap(),
            None,
        );
        let layout = Arc::new(
            TextChapterLayout::with_font_stack(LayoutOptions::default(), stack, "test-opencc")
                .unwrap(),
        );
        let spec = LayoutSpec::default();
        let chapter = layout
            .layout_chapter("Chapter One", "Hello star reader\nSecond line.", 0, &spec)
            .unwrap();
        assert!(!chapter.pages.is_empty());
        let mut bridge = ReaderPageRenderer::new(layout);
        let rendered = bridge
            .render_page("Chapter One", 0, 1.0, &RenderTheme::paper())
            .unwrap()
            .expect("page should render");
        assert_eq!(
            rendered.width as usize * rendered.height as usize * 4,
            rendered.rgba.len()
        );
        assert!(rendered.geometry.cells.len() > 4);
        assert!(bridge
            .render_page("Other Chapter", 0, 1.0, &RenderTheme::paper())
            .unwrap()
            .is_none());
    }

    /// XY-PLAN-015 Phase 7：滚动视口按瓦片合成、锚点定位、选区几何与主题/缓存隔离。
    #[test]
    fn scroll_viewport_renders_tiles_from_continuous_layout() {
        let stack = xy_reader_text::FontStack::new(
            xy_reader_text::FontFace::new(
                xy_reader_text::SYSTEM_DEFAULT_FONT_ID,
                "",
                xy_reader_text::FontSource::System,
                load_font(),
                0,
            )
            .unwrap(),
            None,
        );
        let mut options = LayoutOptions::default();
        options.viewport = (360.0, 480.0);
        let layout = Arc::new(
            TextChapterLayout::with_font_stack(options.clone(), stack, "test-opencc").unwrap(),
        );
        let spec = LayoutSpec::default();
        let base = "星阅滚动视口渲染测试：整章连续布局后按瓦片缓存，滑出回收并预取下一块。";
        let mut text = String::new();
        for i in 0..90 {
            text.push_str(&format!("{}{}\n", i % 89, base.repeat(2)));
        }
        layout.layout_chapter("滚动测试", &text, 0, &spec).unwrap();
        let mut bridge = ReaderPageRenderer::new(layout);
        let title = "滚动测试";
        let (total, viewport_height, max_scroll) = bridge
            .scroll_metrics(title)
            .expect("Parley 快照应提供滚动指标");
        assert!(total > viewport_height, "长章应可滚动");
        assert!(max_scroll > 0.0);
        assert!((viewport_height - 480.0).abs() < 0.01);

        // 章首定位到顶部（包含合成标题），不截掉标题。
        assert_eq!(bridge.scroll_y_for_offset(title, 0), Some(0.0));

        let theme = RenderTheme::paper();
        let first = bridge
            .render_scroll_viewport(title, 0.0, 1.25, &theme)
            .unwrap()
            .expect("章首视口应可渲染");
        assert_eq!(first.width, (360.0f32 * 1.25).round() as u32);
        assert_eq!(first.height, (viewport_height * 1.25).round() as u32);
        assert_eq!(
            first.width as usize * first.height as usize * 4,
            first.rgba.len()
        );
        assert!(!first.geometry.cells.is_empty());
        assert!(!first.geometry.page_text.is_empty());
        // 瓦片渲染背景采样：有内容区域应与主题背景合成（不透明）。
        assert_eq!(first.rgba[3], 255);

        // 滚动到中段：偏移换算闭环 + 顶行字符即视口首字符几何索引。
        let mid_offset = text.chars().count() / 2;
        let mid_y = bridge.scroll_y_for_offset(title, mid_offset).unwrap();
        assert!(mid_y > 0.0 && mid_y <= max_scroll);
        let top_offset = bridge.offset_for_scroll_y(title, mid_y).unwrap();
        let mid = bridge
            .render_scroll_viewport(title, mid_y, 1.25, &theme)
            .unwrap()
            .expect("中段视口应可渲染");
        let first_cell_index = mid.geometry.cells.first().expect("中段有正文").index;
        assert_eq!(
            first_cell_index, top_offset,
            "视口首行几何索引应与偏移换算一致"
        );
        assert!(first_cell_index > 0);
        // 跨视口选区：按章节字符偏移取原文，选区矩形只覆盖当前可见部分。
        let sel_start = top_offset.saturating_sub(20);
        let sel_end = top_offset + 200;
        let selected = bridge
            .chapter_text_range(title, sel_start, sel_end)
            .unwrap();
        assert_eq!(selected.chars().count(), sel_end - sel_start);
        assert!(mid.geometry.selection_rect(sel_start, sel_end).is_some());
        // 选区完全离开视口时不产生残留高亮矩形。
        assert!(mid.geometry.selection_rect(0, 5).is_none());

        // 相同输入命中缓存，结果一致；切换主题重新渲染并与旧帧不同。
        let mid_again = bridge
            .render_scroll_viewport(title, mid_y, 1.25, &theme)
            .unwrap()
            .expect("缓存命中应可渲染");
        assert_eq!(mid.rgba, mid_again.rgba);
        assert!(bridge
            .render_scroll_viewport("其他章节", 0.0, 1.25, &theme)
            .unwrap()
            .is_none());

        // 底部视口（小数 DPR）也必须完整输出且顶部字符偏移接近章末。
        let bottom = bridge
            .render_scroll_viewport(title, max_scroll, 1.25, &theme)
            .unwrap()
            .expect("章末视口应可渲染");
        assert_eq!(
            bottom.rgba.len(),
            bottom.width as usize * bottom.height as usize * 4
        );
        let bottom_offset = bridge.offset_for_scroll_y(title, max_scroll).unwrap();
        assert!(bottom_offset > first_cell_index);
        assert_eq!(
            bottom.geometry.cells.first().map(|cell| cell.index),
            Some(bottom_offset)
        );

        let dark = bridge
            .render_scroll_viewport(title, 0.0, 1.25, &RenderTheme::dark())
            .unwrap()
            .expect("深色主题应可渲染");
        assert_eq!(dark.rgba.len(), first.rgba.len());
        assert_ne!(dark.rgba, first.rgba, "主题变化必须重新渲染而非命中旧瓦片");
    }

    /// Phase 6 性能基准：真实多页章节的翻页（首渲染/缓存命中）与选区拖动几何耗时。
    /// 默认忽略，发布态运行：
    /// `cargo test --release -- --ignored --nocapture phase6_page_turn_and_selection_drag_bench`
    #[test]
    #[ignore = "P015 Phase 6 性能基准，手动按阶段运行"]
    fn phase6_page_turn_and_selection_drag_bench() {
        use std::time::Instant;

        let font = load_font();
        let stack = xy_reader_text::FontStack::new(
            xy_reader_text::FontFace::new(
                xy_reader_text::SYSTEM_DEFAULT_FONT_ID,
                "",
                xy_reader_text::FontSource::System,
                font,
                0,
            )
            .unwrap(),
            None,
        );
        let layout = Arc::new(
            TextChapterLayout::with_font_stack(LayoutOptions::default(), stack, "test-opencc")
                .unwrap(),
        );
        let spec = LayoutSpec::default();
        let base = "星阅排版引擎性能基准用于验证中文翻页选区拖动与缓存命中的响应耗时。";
        let unit: String = base.chars().cycle().take(100).collect();
        let mut text = String::new();
        for i in 0..120 {
            text.push_str(&format!("{}{}\n", i % 97, unit));
        }
        let chapter = layout.layout_chapter("性能基准", &text, 0, &spec).unwrap();
        let page_count = chapter.pages.len();
        assert!(page_count >= 2, "基准章节至少需要两页");
        let mut bridge = ReaderPageRenderer::new(layout);
        let theme = RenderTheme::paper();

        let t = Instant::now();
        let first = bridge
            .render_page("性能基准", 0, 1.0, &theme)
            .unwrap()
            .expect("首页应可渲染");
        let first_page_ms = t.elapsed().as_secs_f64() * 1000.0;
        let geometry = first.geometry.clone();

        // 首次翻到每一页（页图未缓存）。
        let mut cold_turn = Vec::new();
        for page in 1..page_count {
            let t = Instant::now();
            let rendered = bridge
                .render_page("性能基准", page, 1.0, &theme)
                .unwrap()
                .expect("后续页应可渲染");
            assert!(!rendered.rgba.is_empty());
            cold_turn.push(t.elapsed().as_secs_f64() * 1000.0);
        }

        // 缓存命中翻页：来回翻 10 轮，覆盖切页渲染桥 + RGBA 克隆与选区几何重建。
        let mut cached_turn = Vec::new();
        for round in 0..10 {
            for step in 0..page_count {
                let page = if round % 2 == 0 {
                    step
                } else {
                    page_count - 1 - step
                };
                let t = Instant::now();
                let rendered = bridge
                    .render_page("性能基准", page, 1.0, &theme)
                    .unwrap()
                    .expect("缓存页应可渲染");
                std::hint::black_box(rendered.rgba.len() + rendered.geometry.cells.len());
                cached_turn.push(t.elapsed().as_secs_f64() * 1000.0);
            }
        }

        // 选区拖动：锚点固定在首页首字符，鼠标从左上扫到右下，每步做命中 + 选区文本/包围盒。
        let anchor = geometry.cells[0].index as i32;
        let end_cell = geometry.cells.last().expect("非空页几何");
        let max_x = end_cell.x + end_cell.w;
        let max_y = end_cell.y + end_cell.h;
        let steps = 300usize;
        let mut drag_us = Vec::new();
        for step in 0..steps {
            let ratio = step as f32 / (steps - 1) as f32;
            let px = 24.0 + (max_x - 24.0) * ratio;
            let py = 24.0 + (max_y - 24.0) * ratio;
            let t = Instant::now();
            let mut end = anchor;
            if let Some(cell) = geometry.cell_at(px, py) {
                end = cell.index as i32;
            }
            let (start, end) = if anchor <= end {
                (anchor as usize, end as usize + 1)
            } else {
                (end as usize, anchor as usize)
            };
            std::hint::black_box(geometry.selection_text(start, end));
            std::hint::black_box(geometry.selection_rect(start, end));
            drag_us.push(t.elapsed().as_secs_f64() * 1_000_000.0);
        }

        fn pct(samples: &mut [f64], p: f64) -> f64 {
            samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let idx = ((samples.len() as f64) * p).ceil() as usize - 1;
            samples[idx.min(samples.len() - 1)]
        }
        println!(
            "PHASE6_SLICE_PERF pages={page_count} cells={} page_size={}x{}",
            geometry.cells.len(),
            first.width,
            first.height
        );
        println!(
            "PHASE6_SLICE_PERF first_page_ms={first_page_ms:.2} cold_turn_p50={:.2} cold_turn_p90={:.2}",
            pct(&mut cold_turn, 0.5),
            pct(&mut cold_turn, 0.9)
        );
        println!(
            "PHASE6_SLICE_PERF cached_turn_p50={:.2}ms cached_turn_p90={:.2}ms selection_drag_p50={:.1}us selection_drag_p90={:.1}us",
            pct(&mut cached_turn, 0.5),
            pct(&mut cached_turn, 0.9),
            pct(&mut drag_us, 0.5),
            pct(&mut drag_us, 0.9)
        );
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let mem_mib = |key: &str| {
            status
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .and_then(|v| v.trim().split_whitespace().next())
                .and_then(|v| v.parse::<f64>().ok())
                .map(|kib| kib / 1024.0)
                .unwrap_or(0.0)
        };
        println!(
            "PHASE6_SLICE_PERF rss_mib={:.1} peak_rss_mib={:.1} PASS",
            mem_mib("VmRSS:"),
            mem_mib("VmHWM:")
        );
    }
}
