//! 阅读页内存窗口编排（XY-PLAN-025 §7）：分页位图窗口、分页/滚动互斥清理、
//! 切章/切书清理与分页渲染入口。布局/光栅核心仍留在 `reader_render.rs`。

use std::sync::Arc;

use xy_reader_render::{
    cache_key_with, PageItem, RenderContextKey, RenderTheme, SharedPageFrame,
};
use xy_reader_text::{GeometryMode, PageRenderSnapshot};

use super::{hash_label, RenderedPage, ReaderPageRenderer, ReaderPageGeometry};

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
        let generation = self.bitmap.set_window(key);
        Ok(Some((scene, key, geometry, has_images, dpr_value, generation)))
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
mod tests {
    use super::*;
    use xy_reader_model::{ChapterLayoutPort, LayoutSpec};
    use xy_reader_text::{FontFace, FontSource, FontStack, LayoutOptions, TextChapterLayout};

    fn load_font() -> Vec<u8> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/XingYueTestSans.otf"
        );
        std::fs::read(path).expect("read test font")
    }

    #[test]
    fn thumbnail_placeholder_then_upgrade_full_page() {
        let stack = FontStack::new(
            FontFace::new(
                xy_reader_text::SYSTEM_DEFAULT_FONT_ID,
                "",
                FontSource::System,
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
        let base = "星阅缩略占位与异步升级测试：翻回旧页时先用相邻缩略页占位，再升级为原图。";
        let mut text = String::new();
        for i in 0..160 {
            text.push_str(&format!("{}{}\n", i % 97, base.repeat(3)));
        }
        let chapter = layout
            .layout_chapter("缩略占位", &text, 0, &LayoutSpec::default())
            .unwrap();
        assert!(chapter.pages.len() >= 2);
        let mut bridge = ReaderPageRenderer::new(layout);
        let theme = RenderTheme::paper();
        let first = bridge
            .render_page_with_placeholder("缩略占位", 0, 1.0, &theme)
            .unwrap()
            .unwrap();
        assert!(!first.placeholder);
        let second = bridge
            .render_page_with_placeholder("缩略占位", 1, 1.0, &theme)
            .unwrap()
            .unwrap();
        assert!(!second.placeholder);
        // 翻回第 0 页：原图已在翻到第 1 页时降采样为缩略页，本帧直接返回 0.5× 占位。
        let back = bridge
            .render_page_with_placeholder("缩略占位", 0, 1.0, &theme)
            .unwrap()
            .unwrap();
        assert!(back.placeholder);
        assert_eq!(back.width, (first.width / 2).max(1));
        let upgraded = bridge
            .upgrade_page("缩略占位", 0, 1.0, &theme)
            .unwrap()
            .unwrap();
        assert!(!upgraded.placeholder);
        assert_eq!(upgraded.width, first.width);
        assert_eq!(upgraded.rgba.len(), first.rgba.len());
        let again = bridge
            .render_page_with_placeholder("缩略占位", 0, 1.0, &theme)
            .unwrap()
            .unwrap();
        assert!(!again.placeholder);
    }
}
