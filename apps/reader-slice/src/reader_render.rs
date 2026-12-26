//! 壳层渲染桥：从最近章节排版快照取当前页场景，经 `xy-render` 输出 RGBA 页图。
//!
//! 属于组合根/壳层职责（XY-ARCH-007 G7）：Core 不依赖 `xy-text`/`xy-render`，
//! `ReaderUiState` 不携带 `PageScene`；核心进度仍由 `ChapterLayout` 管理。

use std::sync::Arc;

use xy_reader_store::{PageRenderSnapshot, TextChapterLayout};
use xy_render::{
    cache_key_with, PageCache, PageRenderer, RenderContextKey, RenderTheme,
    DEFAULT_PAGE_CACHE_BYTES,
};

use crate::reader_page::ReaderPageGeometry;

/// 已光栅化的当前页（RGBA8 整页 + 同坐标系选区几何）。
pub(crate) struct RenderedPage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub geometry: ReaderPageGeometry,
}

pub(crate) struct ReaderPageRenderer {
    layout: Arc<TextChapterLayout>,
    renderer: Option<PageRenderer>,
    renderer_key: String,
    cache: PageCache,
}

impl ReaderPageRenderer {
    pub(crate) fn new(layout: Arc<TextChapterLayout>) -> Self {
        Self {
            layout,
            renderer: None,
            renderer_key: String::new(),
            cache: PageCache::new(DEFAULT_PAGE_CACHE_BYTES),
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
        Ok(())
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
    use xy_reader_store::LayoutOptions;

    fn load_font() -> Vec<u8> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/XingYueTestSans.otf"
        );
        std::fs::read(path).expect("read test font")
    }

    #[test]
    fn renders_current_page_from_layout_snapshot() {
        let stack = xy_reader_store::FontStack::new(
            xy_reader_store::FontFace::new(
                xy_reader_store::SYSTEM_DEFAULT_FONT_ID,
                "",
                xy_reader_store::FontSource::System,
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
}
