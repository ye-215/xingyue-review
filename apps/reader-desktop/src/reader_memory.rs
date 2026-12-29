//! 阅读页内存窗口编排（XY-PLAN-025 §7）：分页位图窗口、分页/滚动互斥清理、
//! 切章/切书清理与分页渲染入口。布局/光栅核心仍留在 `reader_render.rs`。

use std::sync::Arc;

use xy_reader_render::{
    cache_key_with, PageCacheKey, RenderContextKey, RenderTheme, SharedPageFrame,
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
        self.cache.clear();
        self.stream_cache.clear();
        self.bitmap.clear();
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
        let generation = self.bitmap.set_window(key);
        let (width, height, mut rgba) = if let Some(shared) = self.bitmap.full(key) {
            (shared.width, shared.height, shared.rgba.to_vec())
        } else {
            let rendered = self.render_into_page_cache(scene, theme, key, dpr_value)?;
            let shared = SharedPageFrame {
                width: rendered.0,
                height: rendered.1,
                rgba: Arc::from(rendered.2.clone()),
            };
            self.bitmap.insert_full(key, generation, shared);
            rendered
        };
        self.images
            .composite_into(scene, &mut rgba, width, height, 0.0, dpr_value);
        Ok(Some(RenderedPage {
            width,
            height,
            rgba,
            geometry,
        }))
    }

    fn render_into_page_cache(
        &mut self,
        scene: &xy_reader_render::PageScene,
        theme: &RenderTheme,
        key: PageCacheKey,
        dpr_value: f32,
    ) -> Result<(u32, u32, Vec<u8>), String> {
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
        Ok((cached.width, cached.height, cached.rgba.clone()))
    }
}
