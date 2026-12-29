use sha2::{Digest, Sha256};
use xy_reader_model::{PageFrame, ReaderSurface};
use xy_reader_render::{
    cache_key, cache_key_with, render_single_page, CachedFrame, CpuReaderSurface, PageCache,
    PageRenderer, RenderContextKey, RenderError, RenderTheme, DEFAULT_PAGE_CACHE_BYTES,
};
use xy_reader_text::{
    layout_fingerprint_sha256, phase0_sample_doc, DividerBox, ImageBox, LayoutEngine,
    LayoutOptions, PageItem, PageScene,
};

const PHASE0_LAYOUT_FINGERPRINT: &str =
    "e7b294a6d938d4de5d72a540d7cd3b0fc125cc9412214ce0a005b3c4fa829d1c";
const S3_PAGE1_PIXEL_SHA256: &str =
    "7a4e29e8421431f365f151b65f4b597ff4eec1f122851aeb8014b2fe6da7f75c";
const S3_PAGE2_PIXEL_SHA256: &str =
    "163c51a407b78e4efb4117208751bf55303bb8e191cc148fa7da55ef82c17a86";

fn test_font() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/fonts/XingYueTestSans.otf"
    );
    std::fs::read(path).expect("read test font")
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn sample_scenes() -> Vec<PageScene> {
    let font = test_font();
    let mut engine = LayoutEngine::new(&font).unwrap();
    let layout = engine.layout(&phase0_sample_doc(), &LayoutOptions::default());
    assert!(
        layout.page_count() >= 2,
        "Phase 0 sample should have at least 2 pages"
    );
    layout.scenes
}

fn tiny_frame(byte_len: usize, fill: u8) -> PageFrame {
    PageFrame {
        width: 1,
        height: (byte_len / 4) as u32,
        rgba: vec![fill; byte_len],
    }
}

fn key(n: u64) -> xy_reader_render::PageCacheKey {
    xy_reader_render::PageCacheKey {
        scene_hash: n,
        theme_hash: n,
        page: n as usize,
        dpr_bits: 1000,
        font_hash: 0,
        script_hash: 0,
    }
}

#[test]
fn multi_font_renderer_uses_fallback_slot_and_rejects_bad_dpr() {
    let font = test_font();
    let scenes = sample_scenes();
    let mut renderer = PageRenderer::new_with_fallback(&font, Some(&font)).unwrap();
    assert_eq!(renderer.font_count(), 2);
    assert_eq!(renderer.font_bytes(), font.len() * 2);

    let mut styled = scenes[0].clone();
    if let Some(PageItem::Line(line)) = styled
        .items
        .iter_mut()
        .find(|i| matches!(i, PageItem::Line(_)))
    {
        if let Some(g) = line.glyphs.first_mut() {
            g.font_slot = 1;
        }
    }
    assert_ne!(
        xy_reader_render::scene_fingerprint(&styled),
        xy_reader_render::scene_fingerprint(&scenes[0])
    );
    let rendered = renderer
        .render_scene(&styled, &RenderTheme::paper())
        .unwrap();
    assert_eq!((rendered.width, rendered.height), (1080, 2400));
    assert_eq!(
        renderer
            .render_scene_with_dpr(&scenes[0], &RenderTheme::paper(), 0.0)
            .unwrap_err(),
        RenderError::InvalidDpr(0.0)
    );

    let single = PageRenderer::new(&font).unwrap();
    assert_eq!(single.font_count(), 1);
}

#[test]
fn dpr_scales_canvas_and_cache_isolation_tracks_font_and_script() {
    let font = test_font();
    let scenes = sample_scenes();
    let mut renderer = PageRenderer::new(&font).unwrap();
    let logical = renderer
        .render_scene(&scenes[0], &RenderTheme::paper())
        .unwrap();
    let hi = renderer
        .render_scene_with_dpr(&scenes[0], &RenderTheme::paper(), 2.0)
        .unwrap();
    assert_eq!((logical.width, logical.height), (1080, 2400));
    assert_eq!((hi.width, hi.height), (2160, 4800));
    assert_eq!(hi.rgba.len(), 2160 * 4800 * 4);

    let base = cache_key_with(
        &scenes[0],
        &RenderTheme::paper(),
        RenderContextKey::default(),
    );
    let dpr = cache_key_with(
        &scenes[0],
        &RenderTheme::paper(),
        RenderContextKey::new(2.0, 0, 0),
    );
    let font_change = cache_key_with(
        &scenes[0],
        &RenderTheme::paper(),
        RenderContextKey::new(1.0, 7, 0),
    );
    let script_change = cache_key_with(
        &scenes[0],
        &RenderTheme::paper(),
        RenderContextKey::new(1.0, 0, 9),
    );
    assert_ne!(base, dpr);
    assert_ne!(base, font_change);
    assert_ne!(base, script_change);
    assert_eq!(RenderContextKey::new(f32::NAN, 0, 0).dpr_millis, 1000);
}

#[test]
fn layout_fingerprint_matches_phase0_reference() {
    let font = test_font();
    let mut engine = LayoutEngine::new(&font).unwrap();
    let layout = engine.layout(&phase0_sample_doc(), &LayoutOptions::default());
    assert_eq!(
        layout_fingerprint_sha256(&layout),
        PHASE0_LAYOUT_FINGERPRINT
    );
}

#[test]
fn rendered_pixels_match_s3_vello_reference() {
    let font = test_font();
    let scenes = sample_scenes();
    let mut renderer = PageRenderer::new(&font).unwrap();
    let page1 = renderer
        .render_scene(&scenes[0], &RenderTheme::paper())
        .unwrap();
    let page2 = renderer
        .render_scene(&scenes[1], &RenderTheme::paper())
        .unwrap();

    assert_eq!((page1.width, page1.height), (1080, 2400));
    assert_eq!(page1.rgba.len(), 1080 * 2400 * 4);
    assert_eq!((page2.width, page2.height), (1080, 2400));
    assert_eq!(sha256_hex(&page1.rgba), S3_PAGE1_PIXEL_SHA256);
    assert_eq!(sha256_hex(&page2.rgba), S3_PAGE2_PIXEL_SHA256);

    // 同一输入重复渲染必须逐字节一致。
    let page1_again = renderer
        .render_scene(&scenes[0], &RenderTheme::paper())
        .unwrap();
    assert_eq!(page1.rgba, page1_again.rgba);
}

#[test]
fn render_frame_is_opaque_rgba_and_theme_is_baked() {
    let font = test_font();
    let scenes = sample_scenes();
    let mut renderer = PageRenderer::new(&font).unwrap();

    let paper = renderer
        .render_scene(&scenes[0], &RenderTheme::paper())
        .unwrap();
    assert_eq!(&paper.rgba[0..4], &[0xF5, 0xEF, 0xE3, 0xFF]);

    let dark = renderer
        .render_scene(&scenes[0], &RenderTheme::dark())
        .unwrap();
    assert_eq!(&dark.rgba[0..4], &[0x12, 0x14, 0x17, 0xFF]);
    assert_ne!(paper.rgba, dark.rgba);

    let sepia = renderer
        .render_scene(&scenes[0], &RenderTheme::sepia())
        .unwrap();
    assert_eq!(&sepia.rgba[0..4], &[0xF2, 0xE8, 0xD5, 0xFF]);
    assert_ne!(paper.rgba, sepia.rgba);
    assert_eq!(renderer.font_bytes(), font.len());

    let single = render_single_page(&font, &scenes[0], &RenderTheme::paper()).unwrap();
    assert_eq!(single.rgba, paper.rgba);
}

#[test]
fn renderer_draws_image_and_divider_blocks_with_theme_colors() {
    let scene = PageScene {
        page: 0,
        width: 200.0,
        height: 200.0,
        items: vec![
            PageItem::Divider(DividerBox {
                block_idx: 0,
                x: 20.0,
                y: 50.0,
                width: 160.0,
                thickness: 4.0,
            }),
            PageItem::Image(ImageBox {
                block_idx: 1,
                id: "cover".into(),
                x: 30.0,
                y: 80.0,
                width: 100.0,
                height: 60.0,
            }),
        ],
    };
    let theme = RenderTheme::paper();
    let frame = render_single_page(&test_font(), &scene, &theme).unwrap();
    assert_eq!((frame.width, frame.height), (200, 200));
    let pixel = |x: usize, y: usize| {
        let i = (y * 200 + x) * 4;
        [
            frame.rgba[i],
            frame.rgba[i + 1],
            frame.rgba[i + 2],
            frame.rgba[i + 3],
        ]
    };
    assert_eq!(pixel(0, 0), [0xF5, 0xEF, 0xE3, 0xFF]);
    assert_eq!(pixel(100, 50), [0x88, 0x88, 0x88, 0xFF]);
    assert_eq!(pixel(80, 110), [0xC9, 0xD7, 0xE6, 0xFF]);
    // 图片上边框 1.5px 命中第 80 行。
    assert_eq!(pixel(80, 80), [0x8A, 0xA4, 0xC0, 0xFF]);
}

#[test]
fn renderer_reuses_scratch_and_handles_dimension_changes() {
    let font = test_font();
    let scenes = sample_scenes();
    let mut renderer = PageRenderer::new(&font).unwrap();
    let paper = RenderTheme::paper();
    let full_first = renderer.render_scene(&scenes[0], &paper).unwrap();

    // 渲染小尺寸页面会重建复用缓冲。
    let small_scene = PageScene {
        page: 0,
        width: 200.0,
        height: 120.0,
        items: vec![PageItem::Divider(DividerBox {
            block_idx: 0,
            x: 10.0,
            y: 60.0,
            width: 180.0,
            thickness: 2.0,
        })],
    };
    let small = renderer.render_scene(&small_scene, &paper).unwrap();
    assert_eq!((small.width, small.height), (200, 120));
    assert_eq!(small.rgba.len(), 200 * 120 * 4);

    // 切回原尺寸仍须逐字节复现原页图（重置/复用不能残留旧状态）。
    let full_again = renderer.render_scene(&scenes[0], &paper).unwrap();
    assert_eq!(full_again.rgba, full_first.rgba);
}

#[test]
fn renderer_rejects_bad_input() {
    assert_eq!(PageRenderer::new(&[]).unwrap_err(), RenderError::EmptyFont);
    let font = test_font();
    let mut renderer = PageRenderer::new(&font).unwrap();
    let theme = RenderTheme::paper();

    for (w, h) in [
        (0.0, 100.0),
        (100.0, 0.0),
        (-1.0, 10.0),
        (f32::NAN, 10.0),
        (70_000.0, 10.0),
    ] {
        let scene = PageScene {
            page: 0,
            width: w,
            height: h,
            items: vec![],
        };
        let err = renderer.render_scene(&scene, &theme).unwrap_err();
        assert!(
            matches!(err, RenderError::InvalidDimensions { .. }),
            "unexpected error for {w}x{h}: {err:?}"
        );
    }
}

#[test]
fn cpu_reader_surface_lifecycle() {
    let mut surface = CpuReaderSurface::new();
    assert_eq!(surface.dimensions(), (0, 0));
    assert_eq!(surface.scale(), 1.0);
    assert!(surface.last_frame().is_none());
    assert_eq!(surface.present_count(), 0);

    surface.resize(1080, 2400, 2.75);
    assert_eq!(surface.dimensions(), (1080, 2400));
    assert_eq!(surface.scale(), 2.75);
    assert!(surface.last_frame().is_none());

    let frame = tiny_frame(8, 7);
    surface.present(&frame);
    assert_eq!(surface.present_count(), 1);
    assert_eq!(surface.last_frame().unwrap().rgba, frame.rgba);

    // resize 后旧帧失效，避免展示过期页图。
    surface.resize(720, 1600, 2.0);
    assert!(surface.last_frame().is_none());
    assert_eq!(surface.present_count(), 1);

    surface.present(&frame);
    assert_eq!(surface.present_count(), 2);
    surface.clear();
    assert!(surface.last_frame().is_none());
    assert_eq!(surface.present_count(), 2);

    let with_viewport = CpuReaderSurface::with_viewport(800, 600, 1.5);
    assert_eq!(with_viewport.dimensions(), (800, 600));
    assert_eq!(with_viewport.scale(), 1.5);
}

#[test]
fn page_cache_is_lru_by_bytes() {
    let mut cache = PageCache::new(8);
    assert!(cache.is_empty());
    assert_eq!(cache.capacity_bytes(), 8);
    assert_eq!(DEFAULT_PAGE_CACHE_BYTES, 32 * 1024 * 1024);
    assert_eq!(
        PageCache::default().capacity_bytes(),
        DEFAULT_PAGE_CACHE_BYTES
    );

    assert!(cache.insert(key(1), tiny_frame(4, 1)));
    assert!(cache.insert(key(2), tiny_frame(4, 2)));
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.used_bytes(), 8);

    // 访问 key(1) 后，key(2) 变成最久未使用；写入 key(3) 必须淘汰 key(2)。
    assert_eq!(cache.get(key(1)).unwrap().rgba[0], 1);
    assert!(cache.insert(key(3), tiny_frame(4, 3)));
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.used_bytes(), 8);
    assert!(cache.get(key(2)).is_none());
    assert!(cache.get(key(1)).is_some());
    assert!(cache.get(key(3)).is_some());

    // 写入更大的一页时淘汰足够多的旧页；替换同键不重复计费。
    assert!(cache.insert(key(4), tiny_frame(8, 4)));
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.used_bytes(), 8);
    assert!(cache.insert(key(4), tiny_frame(8, 5)));
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.used_bytes(), 8);
    assert_eq!(cache.get(key(4)).unwrap().rgba[0], 5);

    // 单页大于总容量：不缓存。
    assert!(!cache.insert(key(5), tiny_frame(9, 6)));
    assert!(cache.get(key(5)).is_none());
    assert!(cache.get(key(4)).is_some());

    let removed = cache.remove(key(4)).unwrap();
    assert_eq!(removed.rgba[0], 5);
    assert_eq!(cache.used_bytes(), 0);
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.used_bytes(), 0);

    // 容量为 0 时不崩溃且不缓存。
    let mut zero = PageCache::new(0);
    assert!(!zero.insert(key(1), tiny_frame(4, 1)));
    assert!(zero.is_empty());
}

#[test]
fn page_cache_get_or_render_caches_and_handles_oversize() {
    let mut cache = PageCache::new(8);
    let mut renders = 0;

    let first = cache
        .get_or_render(key(1), || {
            renders += 1;
            Ok(tiny_frame(4, 10))
        })
        .unwrap();
    assert!(first.is_cached());
    assert_eq!(first.rgba[0], 10);
    assert_eq!(renders, 1);
    drop(first);

    let second = cache
        .get_or_render(key(1), || {
            renders += 1;
            Ok(tiny_frame(4, 99))
        })
        .unwrap();
    assert!(second.is_cached());
    assert_eq!(second.rgba[0], 10);
    assert_eq!(renders, 1);
    assert_eq!(cache.len(), 1);

    // 渲染失败不写入缓存。
    let err = cache
        .get_or_render(key(2), || Err(RenderError::EmptyFont))
        .unwrap_err();
    assert_eq!(err, RenderError::EmptyFont);
    assert_eq!(cache.len(), 1);

    // 超过容量的页图直接返回本次渲染结果，不缓存。
    let oversized = cache
        .get_or_render(key(3), || {
            renders += 1;
            Ok(tiny_frame(12, 33))
        })
        .unwrap();
    assert!(!oversized.is_cached());
    assert_eq!(oversized.rgba[0], 33);
    assert_eq!(renders, 2);
    let owned = match oversized {
        CachedFrame::Rendered(frame) => frame,
        CachedFrame::Cached(_) => panic!("expected uncached frame"),
    };
    assert_eq!(owned.rgba.len(), 12);
    // 释放返回值的缓存借用后再检查缓存状态。
    assert_eq!(cache.len(), 1);
    assert!(cache.get(key(3)).is_none());
}

#[test]
fn cache_key_tracks_scene_and_theme_changes() {
    let scenes = sample_scenes();
    let paper = RenderTheme::paper();
    let k1 = cache_key(&scenes[0], &paper);
    let k2 = cache_key(&scenes[0], &paper);
    assert_eq!(k1, k2);
    assert_eq!(k1.page, 0);

    let k_other_page = cache_key(&scenes[1], &paper);
    assert_ne!(k1, k_other_page);
    assert_eq!(k_other_page.page, 1);

    let k_dark = cache_key(&scenes[0], &RenderTheme::dark());
    // 只换主题时场景视觉指纹不变，主题指纹与组合键必须变化。
    assert_eq!(k1.scene_hash, k_dark.scene_hash);
    assert_ne!(k1.theme_hash, k_dark.theme_hash);
    assert_ne!(k1, k_dark);

    // 修改场景视觉字段（图片位置等）必须改变场景指纹。
    let mut changed = scenes[0].clone();
    if let Some(PageItem::Image(im)) = changed.items.first_mut() {
        im.x += 1.0;
    } else {
        changed.items.push(PageItem::Divider(DividerBox {
            block_idx: 99,
            x: 1.0,
            y: 1.0,
            width: 2.0,
            thickness: 1.0,
        }));
    }
    assert_ne!(cache_key(&changed, &paper).scene_hash, k1.scene_hash);
}
