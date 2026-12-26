//! XY-PLAN-015 Phase 7：连续布局与滚动瓦片渲染 release 基准。
//!
//! 运行：`cargo run --release -p xy-reader-render --example scroll_bench -- --runs 15`
//! 记录长章节连续布局、首屏/滚动瓦片渲染、LRU 命中、锚点换算与内存峰值；
//! 目标：滚动不重排整章，单步（16px）p90 ≤ 16.7ms（60fps 帧预算），掉帧计数如实输出。

use std::time::Instant;

use xy_reader_render::{
    stream_cache_key, PageRenderer, RenderContextKey, RenderTheme, StreamCache, StreamCacheKey,
    DEFAULT_STREAM_CACHE_BYTES,
};
use xy_reader_text::{
    long_doc, ContinuousLayout, FontFace, FontSource, FontStack, LayoutOptions, ParleyLayoutEngine,
    SYSTEM_DEFAULT_FONT_ID,
};

const TILE_HEIGHT: f32 = 512.0;
const DPR: f32 = 1.25;
const VIEWPORT_HEIGHT: f32 = 900.0;
const COLUMN_WIDTH: f32 = 720.0;

fn read_rss_mib() -> (f64, f64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let mut rss = 0.0;
    let mut hwm = 0.0;
    for line in status.lines() {
        if let Some(v) = line.strip_prefix("VmRSS:") {
            rss = v
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<f64>().ok())
                .unwrap_or(0.0)
                / 1024.0;
        } else if let Some(v) = line.strip_prefix("VmHWM:") {
            hwm = v
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<f64>().ok())
                .unwrap_or(0.0)
                / 1024.0;
        }
    }
    (rss, hwm)
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() as f64) * fraction).ceil() as usize;
    sorted[index.saturating_sub(1).min(sorted.len() - 1)]
}

fn stats(values: &mut [f64]) -> (f64, f64, f64, f64) {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if values.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    (
        values[0],
        percentile(values, 0.50),
        percentile(values, 0.90),
        values[values.len() - 1],
    )
}

fn tile_key(
    layout: &ContinuousLayout,
    tile: usize,
    context: RenderContextKey,
    theme: &RenderTheme,
) -> StreamCacheKey {
    let scene = layout.tile_scene(tile, TILE_HEIGHT);
    let (first_block, last_block) = scene
        .items
        .iter()
        .filter_map(|item| match item {
            xy_reader_text::PageItem::Line(line) => Some(line.block_idx),
            _ => None,
        })
        .fold((usize::MAX, 0usize), |(lo, hi), block| {
            (lo.min(block), hi.max(block))
        });
    stream_cache_key(
        &scene,
        layout.fingerprint,
        COLUMN_WIDTH,
        if first_block == usize::MAX {
            0
        } else {
            first_block
        },
        last_block,
        tile,
        TILE_HEIGHT,
        theme,
        context,
    )
}

fn main() {
    let mut runs = 15usize;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--runs" {
            runs = args
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(15)
                .max(3);
        }
    }
    let font_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/fonts/XingYueTestSans.otf"
    );
    let font = std::fs::read(font_path).expect("read test font");
    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        font.clone(),
        0,
    )
    .expect("font face");
    let stack = FontStack::system_default_only(face).expect("font stack");
    let mut engine = ParleyLayoutEngine::new(stack).expect("parley engine");
    let mut options = LayoutOptions::default();
    options.viewport = (COLUMN_WIDTH, VIEWPORT_HEIGHT);

    println!("scroll_bench runs={runs} tile_h={TILE_HEIGHT} dpr={DPR} viewport={COLUMN_WIDTH}x{VIEWPORT_HEIGHT}");
    let mut held: Vec<ContinuousLayout> = Vec::new();
    for chars in [5_000usize, 10_000] {
        let doc = long_doc(chars);
        // 热身后重复排版，统计连续布局耗时。
        let _ = engine
            .try_layout_continuous(&doc, &options)
            .expect("warmup");
        let mut layout_ms = Vec::new();
        let mut slices_ms = Vec::new();
        let mut anchor_ms = Vec::new();
        let mut last_layout = None;
        for _ in 0..runs {
            let start = Instant::now();
            let layout = engine
                .try_layout_continuous(&doc, &options)
                .expect("continuous layout");
            layout_ms.push(start.elapsed().as_secs_f64() * 1000.0);
            let starts: Vec<usize> = layout
                .items
                .iter()
                .filter_map(|item| match item {
                    xy_reader_text::PageItem::Line(line) if !line.synthetic => {
                        Some(line.start_char)
                    }
                    _ => None,
                })
                .scan(0usize, |block_base, start| {
                    let current = *block_base + start;
                    *block_base += start;
                    Some(current)
                })
                .collect();
            let max_scroll = layout.max_scroll(VIEWPORT_HEIGHT);
            let anchor = max_scroll * 0.5;
            let start = Instant::now();
            let _ = layout.viewport_scene(anchor, VIEWPORT_HEIGHT, 0);
            slices_ms.push(start.elapsed().as_secs_f64() * 1000.0);
            let start = Instant::now();
            let offset = layout.char_offset_for_scroll_y(anchor, &starts, chars);
            anchor_ms.push(start.elapsed().as_secs_f64() * 1000.0);
            let _ = offset;
            last_layout = Some(layout);
        }
        let layout = last_layout.expect("layout");
        let (lmin, lp50, lp90, lmax) = stats(&mut layout_ms);
        let (smin, sp50, sp90, smax) = stats(&mut slices_ms);
        let (amin, ap50, ap90, amax) = stats(&mut anchor_ms);
        println!(
            "layout chars={chars} lines={} items={} height={:.1} max_scroll={:.1} p50={lp50:.3}ms p90={lp90:.3}ms min={lmin:.3} max={lmax:.3}",
            layout.visible_lines(0.0, layout.height).len() + layout.items.iter().filter(|i| matches!(i, xy_reader_text::PageItem::Line(l) if l.synthetic)).count(),
            layout.items.len(),
            layout.height,
            layout.max_scroll(VIEWPORT_HEIGHT)
        );
        println!("viewport_scene p50={sp50:.4}ms p90={sp90:.4}ms max={smax:.4}ms (min={smin:.4})");
        println!("anchor_lookup p50={ap50:.5}ms p90={ap90:.5}ms max={amax:.5}ms (min={amin:.4})");
        held.push(layout);
    }

    // 瓦片渲染基准：10k 字长章，按 16px/步 滚动模拟，瓦片 512px，LRU 48MiB，DPR=1.25。
    let layout = held.last().expect("10k layout");
    let mut renderer = PageRenderer::new(&font).expect("renderer");
    let theme = RenderTheme::paper();
    let context = RenderContextKey::new(DPR, 1, 0);
    let mut cache = StreamCache::new(DEFAULT_STREAM_CACHE_BYTES);
    let tiles = (layout.height / TILE_HEIGHT).ceil().max(1.0) as usize;
    let mut cold_ms = Vec::new();
    for tile in 0..tiles.min(12) {
        let key = tile_key(layout, tile, context, &theme);
        let scene = layout.tile_scene(tile, TILE_HEIGHT);
        let start = Instant::now();
        let frame = renderer
            .render_scene_with_dpr(&scene, &theme, DPR)
            .expect("render tile");
        cold_ms.push(start.elapsed().as_secs_f64() * 1000.0);
        cache.insert(key, frame);
    }
    let (cmin, cp50, cp90, cmax) = stats(&mut cold_ms);
    println!(
        "tile_render_cold count={} p50={cp50:.3}ms p90={cp90:.3}ms min={cmin:.3} max={cmax:.3}",
        cold_ms.len()
    );

    // 首屏场景 1 次冷渲染 + 11 次缓存命中。
    let first_scene = layout.tile_scene(0, TILE_HEIGHT);
    let first_key = tile_key(layout, 0, context, &theme);
    let start = Instant::now();
    let first_frame = renderer
        .render_scene_with_dpr(&first_scene, &theme, DPR)
        .expect("first frame");
    let first_cold = start.elapsed().as_secs_f64() * 1000.0;
    let bytes = first_frame.width as usize * first_frame.height as usize * 4;
    println!(
        "first_tile cold={first_cold:.3}ms pixels={}x{} bytes={bytes}",
        first_frame.width, first_frame.height
    );
    let (cached_w, cached_h) = {
        let first = cache
            .get_or_render(first_key, || {
                renderer.render_scene_with_dpr(&first_scene, &theme, DPR)
            })
            .expect("cache hit frame");
        (first.width, first.height)
    };
    let start = Instant::now();
    for _ in 0..11 {
        let _ = cache
            .get_or_render(first_key, || {
                renderer.render_scene_with_dpr(&first_scene, &theme, DPR)
            })
            .expect("cache hit");
    }
    let hit_per = start.elapsed().as_secs_f64() * 1000.0 / 11.0;
    println!(
        "first_cache_hit per={hit_per:.5}ms cached={}x{} bytes_used={}",
        cached_w,
        cached_h,
        cache.used_bytes()
    );

    // 模拟连续滚动 16px/步，统计每步视口所需瓦片是否全命中/需新渲染。
    cache.clear();
    let max_scroll = layout.max_scroll(VIEWPORT_HEIGHT);
    let steps = (max_scroll / 16.0) as usize;
    let mut step_ms = Vec::new();
    let mut misses = 0usize;
    for step in 0..steps {
        let scroll_y = step as f32 * 16.0;
        let start = Instant::now();
        let first_tile = (scroll_y / TILE_HEIGHT).floor() as usize;
        let last_tile = (((scroll_y + VIEWPORT_HEIGHT) / TILE_HEIGHT).ceil() as usize)
            .saturating_sub(1)
            .min(tiles.saturating_sub(1))
            .max(first_tile);
        for tile in first_tile..=last_tile {
            let key = tile_key(layout, tile, context, &theme);
            let scene = layout.tile_scene(tile, TILE_HEIGHT);
            let mut rendered = false;
            let _ = cache
                .get_or_render(key, || {
                    rendered = true;
                    renderer.render_scene_with_dpr(&scene, &theme, DPR)
                })
                .expect("scroll tile");
            if rendered {
                misses += 1;
            }
        }
        step_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let (smin, sp50, sp90, smax) = stats(&mut step_ms);
    let dropped = step_ms.iter().filter(|ms| **ms > 16.7).count();
    let (rss, hwm) = read_rss_mib();
    println!(
        "scroll_sim steps={steps} tile_misses={misses} p50={sp50:.3}ms p90={sp90:.3}ms min={smin:.3} max={smax:.3} >16.7ms={dropped} cache_entries={} cache_bytes={}",
        cache.len(),
        cache.used_bytes()
    );
    println!(
        "memory rss={rss:.1}MiB hwm={hwm:.1}MiB cache_limit={}MiB",
        DEFAULT_STREAM_CACHE_BYTES / (1024 * 1024)
    );
}
