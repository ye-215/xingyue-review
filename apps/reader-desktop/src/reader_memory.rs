//! 阅读页内存窗口编排（XY-PLAN-025 §7）：分页位图窗口、分页/滚动互斥清理、
//! 切章/切书清理与分页渲染入口。布局/光栅核心仍留在 `reader_render.rs`。

use std::sync::Arc;

use xy_reader_render::{
    cache_key_with, PageItem, RenderContextKey, RenderTheme, SharedPageFrame,
};
use xy_reader_text::PageRenderSnapshot;

use super::{hash_label, RenderedPage, ReaderPageRenderer, ReaderPageGeometry};

impl ReaderPageRenderer {
    /// 切换书籍作用域：书名变化立即清空全部阅读页内存缓存并重置章节跟踪。
    pub(crate) fn prepare_book_scope(&mut self, book_title: &str) {
        if self.last_book.as_deref() != Some(book_title) {
            self.reset_reader_memory();
            self.last_book = Some(book_title.to_owned());
            self.last_chapter = None;
        }
    }

    /// 进入渲染前整理模式与章节作用域：切模式/切章/切书立即清空全部阅读页内存缓存。
    pub(super) fn prepare_frame_memory(
        &mut self,
        expected_chapter_title: &str,
        snapshot: &PageRenderSnapshot,
        scroll: bool,
    ) {
        if self.scroll_mode != scroll {
            self.scroll_mode = scroll;
            self.reset_reader_memory();
        }
        let title = if !expected_chapter_title.is_empty() {
            expected_chapter_title
        } else {
            snapshot.chapter_title.as_str()
        };
        if self.last_chapter.as_deref() != Some(title) {
            self.reset_reader_memory();
            self.last_chapter = Some(title.to_owned());
        }
    }

    /// 清空页缓存、滚动瓦片缓存与分页位图窗口（切章/切书/清缓存/切模式/退出）。
    pub(crate) fn clear_reader_memory(&mut self) {
        self.reset_reader_memory();
    }

    pub(super) fn reset_reader_memory(&mut self) {
        self.stream_cache.clear();
        self.bitmap.clear();
        self.scroll_buffer = Arc::new(Vec::new());
    }

    /// 渲染当前章节的指定页；命中当前页原图或窗口缩略页时避免重新光栅化。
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
        let scene = &self.images.decorate_scene(scene);
        self.prepare_frame_memory(expected_chapter_title, &snapshot, false);
        self.ensure_renderer(&snapshot)?;
        let context = RenderContextKey::new(
            dpr,
            hash_label(&snapshot.font_fingerprint),
            snapshot.script_fingerprint,
        );
        let key = cache_key_with(scene, theme, context);
        let dpr_value = context.dpr();
        let geometry = ReaderPageGeometry::from_scene(scene);
        let has_images = scene
            .items
            .iter()
            .any(|item| matches!(item, PageItem::Image(_)));
        let generation = self.bitmap.set_window(key);
        let shared = if let Some(shared) = self.bitmap.full(key) {
            shared
        } else {
            let shared = self.render_shared_page(scene, theme, dpr_value)?;
            self.bitmap.insert_full(key, generation, shared.clone());
            shared
        };
        let width = shared.width;
        let height = shared.height;
        let rgba = if has_images {
            // 图片页需在共享原图之上叠加解码图片；复制一份到显示帧，缓存仍保留未叠图的共享原图。
            let mut display = shared.rgba.as_ref().clone();
            self.images
                .composite_into(scene, &mut display, width, height, 0.0, dpr_value);
            Arc::new(display)
        } else {
            shared.rgba
        };
        Ok(Some(RenderedPage {
            width,
            height,
            rgba,
            geometry,
        }))
    }

    fn render_shared_page(
        &mut self,
        scene: &xy_reader_render::PageScene,
        theme: &RenderTheme,
        dpr_value: f32,
    ) -> Result<SharedPageFrame, String> {
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| "页面渲染器未初始化".to_string())?;
        let frame = renderer
            .render_scene_with_dpr(scene, theme, dpr_value)
            .map_err(|error| error.to_string())?;
        Ok(SharedPageFrame::from_page_frame(frame))
    }
}
