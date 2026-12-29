//! 阅读页内存窗口编排（XY-PLAN-025 §7）：分页位图窗口、分页/滚动互斥清理、
//! 切章/切书清理与分页渲染入口。布局/光栅核心仍留在 `reader_render.rs`。

use std::sync::Arc;

use xy_reader_render::{cache_key_with, PageItem, RenderContextKey, RenderTheme, SharedPageFrame};
use xy_reader_text::{GeometryMode, PageRenderSnapshot};

use super::{hash_label, ReaderPageGeometry, ReaderPageRenderer, RenderedPage};

pub(super) struct PreparedPage {
    scene: xy_reader_render::PageScene,
    pub(super) key: xy_reader_render::PageCacheKey,
    geometry: ReaderPageGeometry,
    has_images: bool,
    dpr_value: f32,
}

impl ReaderPageRenderer {
    /// 切换书籍作用域：书名变化立即清空全部阅读页内存缓存并重置章节跟踪。
    pub(crate) fn prepare_book_scope(&mut self, book_title: &str) {
        if self.last_book.as_deref() != Some(book_title) {
            self.layout.clear_geometry_window();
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

    /// 把已排版快照按当前书/模式/章节同步进几何窗口（渲染前调用；标题不匹配的过期快照不覆盖）。
    pub(crate) fn sync_geometry(
        &self,
        book_scope: &str,
        chapter_index: Option<usize>,
        scroll: bool,
        expected_title: &str,
    ) {
        if let Some(index) = chapter_index {
            let mode = if scroll {
                GeometryMode::Scroll
            } else {
                GeometryMode::Paginated
            };
            self.layout
                .sync_current_geometry(book_scope, mode, index, expected_title);
        }
    }

    /// 清空页缓存、滚动瓦片缓存与分页位图窗口（切章/切书/清缓存/切模式/退出）。
    pub(crate) fn clear_reader_memory(&mut self) {
        self.layout.clear_geometry_cache();
        self.reset_reader_memory();
    }

    /// 离开阅读页时彻底释放几何窗口、位图/滚动缓存与章节跟踪。
    pub(crate) fn reset_geometry(&mut self) {
        self.layout.reset_geometry();
        self.reset_reader_memory();
        self.last_book = None;
        self.last_chapter = None;
    }

    pub(super) fn reset_reader_memory(&mut self) {
        self.stream_cache.clear();
        self.bitmap.clear();
        self.scroll_buffer = Arc::new(Vec::new());
    }

    /// 渲染当前章节的指定页；命中当前页原图或窗口缩略页时避免重新光栅化。
    #[cfg(test)]
    pub(crate) fn render_page(
        &mut self,
        expected_chapter_title: &str,
        page: usize,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<Option<RenderedPage>, String> {
        self.render_page_impl(expected_chapter_title, page, dpr, theme, false)
    }

    /// 桌面事件循环入口：若当前页仅有相邻页降采样缩略图，先返回缩略占位帧（placeholder=true），
    /// 由调用方在下一事件循环轮次调用 [`Self::upgrade_page`] 升级原图。
    pub(crate) fn render_page_with_placeholder(
        &mut self,
        expected_chapter_title: &str,
        page: usize,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<Option<RenderedPage>, String> {
        self.render_page_impl(expected_chapter_title, page, dpr, theme, true)
    }

    pub(super) fn finish_prepared_page(
        &mut self,
        _expected_chapter_title: &str,
        prepared: PreparedPage,
        theme: &RenderTheme,
        generation: u64,
        allow_placeholder: bool,
    ) -> Result<Option<RenderedPage>, String> {
        if self.bitmap.full(prepared.key).is_none() && allow_placeholder {
            if let Some(thumb) = self.bitmap.thumbnail(prepared.key) {
                return Ok(Some(RenderedPage {
                    width: thumb.width,
                    height: thumb.height,
                    rgba: thumb.rgba,
                    geometry: prepared.geometry,
                    placeholder: true,
                }));
            }
        }
        let shared = if let Some(shared) = self.bitmap.full(prepared.key) {
            shared
        } else {
            let shared = self.render_shared_page(&prepared.scene, theme, prepared.dpr_value)?;
            if self
                .bitmap
                .insert_full(prepared.key, generation, shared.clone())
            {
                shared
            } else if generation == self.bitmap.generation()
                && matches!(
                    self.bitmap.window_keys(),
                    (Some(left), right)
                        if left == prepared.key || right == Some(prepared.key)
                )
            {
                // 单页超预算等场景不缓存原图，但当前帧仍需如实显示。
                shared
            } else {
                return Ok(None);
            }
        };
        Ok(Some(self.page_from_shared(
            &prepared.scene,
            shared,
            prepared.geometry,
            prepared.has_images,
            prepared.dpr_value,
        )))
    }

    fn render_page_impl(
        &mut self,
        expected_chapter_title: &str,
        page: usize,
        dpr: f32,
        theme: &RenderTheme,
        allow_placeholder: bool,
    ) -> Result<Option<RenderedPage>, String> {
        let (scene, key, geometry, has_images, dpr_value, generation) =
            match self.prepare_page(expected_chapter_title, page, dpr, theme)? {
                Some(prepared) => prepared,
                None => return Ok(None),
            };
        if self.bitmap.full(key).is_none() && allow_placeholder {
            if let Some(thumb) = self.bitmap.thumbnail(key) {
                return Ok(Some(RenderedPage {
                    width: thumb.width,
                    height: thumb.height,
                    rgba: thumb.rgba,
                    geometry,
                    placeholder: true,
                }));
            }
        }
        let shared = if let Some(shared) = self.bitmap.full(key) {
            shared
        } else {
            let shared = self.render_shared_page(&scene, theme, dpr_value)?;
            self.bitmap.insert_full(key, generation, shared.clone());
            shared
        };
        Ok(Some(self.page_from_shared(
            &scene, shared, geometry, has_images, dpr_value,
        )))
    }

    /// 缩略占位帧展示后升级当前页原图；generation/页键变化时不覆盖新页。
    pub(crate) fn upgrade_page(
        &mut self,
        expected_chapter_title: &str,
        page: usize,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<Option<RenderedPage>, String> {
        let (scene, key, geometry, has_images, dpr_value, generation) =
            match self.prepare_page(expected_chapter_title, page, dpr, theme)? {
                Some(prepared) => prepared,
                None => return Ok(None),
            };
        let shared = if let Some(shared) = self.bitmap.full(key) {
            shared
        } else {
            let shared = self.render_shared_page(&scene, theme, dpr_value)?;
            if !self.bitmap.insert_full(key, generation, shared.clone()) {
                return Ok(None);
            }
            shared
        };
        Ok(Some(self.page_from_shared(
            &scene, shared, geometry, has_images, dpr_value,
        )))
    }

    #[allow(clippy::type_complexity)]
    fn prepare_page(
        &mut self,
        expected_chapter_title: &str,
        page: usize,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<
        Option<(
            xy_reader_render::PageScene,
            xy_reader_render::PageCacheKey,
            ReaderPageGeometry,
            bool,
            f32,
            u64,
        )>,
        String,
    > {
        let Some(prepared) = self.prepare_page_scene(expected_chapter_title, page, dpr, theme)?
        else {
            return Ok(None);
        };
        let generation = self.bitmap.set_window(prepared.key);
        Ok(Some((
            prepared.scene,
            prepared.key,
            prepared.geometry,
            prepared.has_images,
            prepared.dpr_value,
            generation,
        )))
    }

    pub(super) fn prepare_page_scene(
        &mut self,
        expected_chapter_title: &str,
        page: usize,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<Option<PreparedPage>, String> {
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
        let scene = self.images.decorate_scene(scene);
        self.prepare_frame_memory(expected_chapter_title, &snapshot, false);
        self.ensure_renderer(&snapshot)?;
        let context = RenderContextKey::new(
            dpr,
            hash_label(&snapshot.font_fingerprint),
            snapshot.script_fingerprint,
        );
        let key = cache_key_with(&scene, theme, context);
        let dpr_value = context.dpr();
        let geometry = ReaderPageGeometry::from_scene(&scene);
        let has_images = scene
            .items
            .iter()
            .any(|item| matches!(item, PageItem::Image(_)));
        Ok(Some(PreparedPage {
            scene,
            key,
            geometry,
            has_images,
            dpr_value,
        }))
    }

    fn page_from_shared(
        &self,
        scene: &xy_reader_render::PageScene,
        shared: SharedPageFrame,
        geometry: ReaderPageGeometry,
        has_images: bool,
        dpr_value: f32,
    ) -> RenderedPage {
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
        RenderedPage {
            width,
            height,
            rgba,
            geometry,
            placeholder: false,
        }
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

#[cfg(test)]
#[path = "reader_memory_tests.rs"]
mod tests;
