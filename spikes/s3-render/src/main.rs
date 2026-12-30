//! S3 渲染后端对比：tiny-skia + swash vs vello_cpu
//!
//! 输入是 `xy-reader-text` 产出的 `PageScene`（绝对坐标、字形 id、字号、基线），
//! 本 spike 只负责把场景光栅化为 RGBA8/PNG，并对比单页 1080×2400 耗时。

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use serde::Serialize;
use swash::scale::{Render, ScaleContext, Source};
use swash::FontRef;
use tiny_skia::{Color as TsColor, Paint, Pixmap, Rect as TsRect, Transform};
use vello_cpu::kurbo::{Affine, Rect as VelloRect};
use vello_cpu::peniko::{Blob, Color as VelloColor, FontData};
use vello_cpu::{Glyph as VelloGlyph, Pixmap as VelloPixmap, RenderContext, Resources};
use xy_reader_text::{
    ChapterDoc, FontFace, FontSource, FontStack, LayoutOptions, PageItem, PageScene,
    ParleyLayoutEngine, SYSTEM_DEFAULT_FONT_ID,
};

const BG: (u8, u8, u8) = (0xF5, 0xEF, 0xE3);
const INK: (u8, u8, u8) = (0x2B, 0x2B, 0x2B);
const IMG_FILL: (u8, u8, u8) = (0xC9, 0xD7, 0xE6);
const IMG_STROKE: (u8, u8, u8) = (0x8A, 0xA4, 0xC0);

fn main() {
    let out_dir = std::env::args()
        .skip_while(|a| a != "--out")
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("spikes/s3-render/out"));
    std::fs::create_dir_all(&out_dir).unwrap();
    let font_path =
        std::env::var("XY_FONT").unwrap_or_else(|_| "assets/fonts/XingYueTestSans.otf".into());
    let font_path = font_path.as_str();
    let font = std::fs::read(font_path).unwrap();
    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        font.clone(),
        0,
    )
    .unwrap();
    let mut engine =
        ParleyLayoutEngine::new(FontStack::system_default_only(face).unwrap()).unwrap();

    // 1) 示例章节 → 双后端 PNG
    let doc = sample_doc();
    let opts = LayoutOptions::default();
    let res = engine.try_layout(&doc, &opts).unwrap();
    println!("sample: {} pages", res.page_count());
    let vello_font = FontData::new(Blob::new(Arc::new(font.clone())), 0);
    for scene in res.scenes.iter().take(3) {
        let t0 = Instant::now();
        let ts = render_tiny_skia(scene, &font);
        let ts_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        let vc = render_vello(scene, &vello_font);
        let vc_ms = t1.elapsed().as_secs_f64() * 1000.0;
        println!(
            "page {}: tiny-skia {:.1}ms, vello_cpu {:.1}ms",
            scene.page, ts_ms, vc_ms
        );
        write_png(
            &ts,
            scene.width as u32,
            scene.height as u32,
            &out_dir.join(format!("s3-tiny-skia-p{}.png", scene.page + 1)),
        );
        write_png_from_vello(
            &vc,
            &out_dir.join(format!("s3-vello-p{}.png", scene.page + 1)),
        );
    }

    // 2) 基准：3000 字布局 + 1080×2400 光栅
    let long = long_doc(3000);
    let mut layout_ms = Vec::new();
    let mut res3000 = None;
    for _ in 0..7 {
        let t = Instant::now();
        let r = engine.try_layout(&long, &opts).unwrap();
        layout_ms.push(t.elapsed().as_secs_f64() * 1000.0);
        res3000 = Some(r);
    }
    let res3000 = res3000.unwrap();
    let scene0 = &res3000.scenes[0];
    let mut ts_times = Vec::new();
    let mut vc_times = Vec::new();
    for i in 0..9 {
        let t = Instant::now();
        let _ = render_tiny_skia(scene0, &font);
        if i > 0 {
            ts_times.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        let t = Instant::now();
        let _ = render_vello(scene0, &vello_font);
        if i > 0 {
            vc_times.push(t.elapsed().as_secs_f64() * 1000.0);
        }
    }
    // 2b) 20 万字：布局耗时与页缓存内存估算（S3-D）
    let huge = long_doc(200_000);
    let rss_before = rss_mb();
    let t_huge = Instant::now();
    let res_huge = engine.try_layout(&huge, &opts).unwrap();
    let layout_200k_ms = t_huge.elapsed().as_secs_f64() * 1000.0;
    let rss_after = rss_mb();
    let page_index_bytes = res_huge.page_index_json().len();
    let scenes_json_bytes = serde_json::to_string(&res_huge.scenes)
        .map(|s| s.len())
        .unwrap_or(0);
    println!(
        "200k chars: {:.1}ms, {} pages, page_index={:.1}KB, scenes_json={:.1}MB, rss_delta={:.1}MB",
        layout_200k_ms,
        res_huge.page_count(),
        page_index_bytes as f64 / 1024.0,
        scenes_json_bytes as f64 / 1048576.0,
        rss_after - rss_before
    );

    let bench = BenchReport {
        layout_3000_chars_ms_median: median(&mut layout_ms),
        layout_3000_chars_ms_all: layout_ms.clone(),
        layout_pages: res3000.page_count(),
        tiny_skia_render_ms_median: median(&mut ts_times),
        tiny_skia_render_ms_all: ts_times.clone(),
        vello_cpu_render_ms_median: median(&mut vc_times),
        vello_cpu_render_ms_all: vc_times.clone(),
        page_pixels: (scene0.width as u64) * (scene0.height as u64),
        layout_200k_chars_ms: layout_200k_ms,
        layout_200k_pages: res_huge.page_count(),
        page_index_200k_kb: page_index_bytes as f64 / 1024.0,
        scenes_json_200k_mb: scenes_json_bytes as f64 / 1048576.0,
        rss_delta_200k_mb: rss_after - rss_before,
    };
    let js = serde_json::to_string_pretty(&bench).unwrap();
    std::fs::write(out_dir.join("s3-bench.json"), &js).unwrap();
    println!("{js}");

    // 3) 导出 PageIndex JSON（跨端一致性比对输入）
    std::fs::write(
        out_dir.join("page-index-sample.json"),
        res.page_index_json(),
    )
    .unwrap();
    let fp = xy_reader_text::layout_fingerprint_sha256(&res);
    std::fs::write(out_dir.join("layout-fingerprint.txt"), &fp).unwrap();
    println!("layout_fingerprint_sha256 = {fp}");
}

fn sample_doc() -> ChapterDoc {
    xy_reader_text::phase0_sample_doc()
}

fn long_doc(chars: usize) -> ChapterDoc {
    xy_reader_text::long_doc(chars)
}

fn rss_mb() -> f64 {
    if let Ok(s) = std::fs::read_to_string("/proc/self/statm") {
        if let Some(rss_pages) = s
            .split_whitespace()
            .nth(1)
            .and_then(|v| v.parse::<f64>().ok())
        {
            return rss_pages * 4096.0 / 1048576.0;
        }
    }
    0.0
}

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn ts_paint(rgb: (u8, u8, u8)) -> Paint<'static> {
    Paint {
        shader: tiny_skia::Shader::SolidColor(TsColor::from_rgba8(rgb.0, rgb.1, rgb.2, 255)),
        anti_alias: true,
        ..Default::default()
    }
}

fn blit_mask(
    dst: &mut [u8],
    w: usize,
    h: usize,
    alpha: &[u8],
    x: i32,
    y: i32,
    mw: usize,
    mh: usize,
    rgb: (u8, u8, u8),
) {
    let (sr, sg, sb) = (rgb.0 as f32, rgb.1 as f32, rgb.2 as f32);
    for row in 0..mh {
        let dy = y + row as i32;
        if dy < 0 || dy >= h as i32 {
            continue;
        }
        for col in 0..mw {
            let dx = x + col as i32;
            if dx < 0 || dx >= w as i32 {
                continue;
            }
            let a = alpha[row * mw + col] as f32 / 255.0;
            if a <= 0.0 {
                continue;
            }
            let idx = (dy as usize * w + dx as usize) * 4;
            dst[idx] = (sr * a + dst[idx] as f32 * (1.0 - a)).round() as u8;
            dst[idx + 1] = (sg * a + dst[idx + 1] as f32 * (1.0 - a)).round() as u8;
            dst[idx + 2] = (sb * a + dst[idx + 2] as f32 * (1.0 - a)).round() as u8;
            dst[idx + 3] = 255;
        }
    }
}

fn render_tiny_skia(scene: &PageScene, font: &[u8]) -> Vec<u8> {
    let w = scene.width as u32;
    let h = scene.height as u32;
    let mut pixmap = Pixmap::new(w, h).unwrap();
    pixmap.fill(TsColor::from_rgba8(BG.0, BG.1, BG.2, 255));

    for item in &scene.items {
        match item {
            PageItem::Divider(d) => {
                if let Some(r) =
                    TsRect::from_xywh(d.x, d.y - d.thickness / 2.0, d.width, d.thickness.max(1.0))
                {
                    pixmap.fill_rect(
                        r,
                        &ts_paint((0x88, 0x88, 0x88)),
                        Transform::identity(),
                        None,
                    );
                }
            }
            PageItem::Image(im) => {
                if let Some(r) = TsRect::from_xywh(im.x, im.y, im.width, im.height) {
                    pixmap.fill_rect(r, &ts_paint(IMG_FILL), Transform::identity(), None);
                }
                let stroke = ts_paint(IMG_STROKE);
                let mut path = tiny_skia::PathBuilder::new();
                path.push_rect(TsRect::from_xywh(im.x, im.y, im.width, im.height).unwrap());
                if let Some(p) = path.finish() {
                    pixmap.stroke_path(
                        &p,
                        &stroke,
                        &tiny_skia::Stroke::default(),
                        Transform::identity(),
                        None,
                    );
                }
            }
            PageItem::Line(line) => {
                let mut scale_cx = ScaleContext::new();
                let Some(font_ref) = FontRef::from_index(font, 0) else {
                    continue;
                };
                let mut scaler = scale_cx
                    .builder(font_ref)
                    .size(line.font_size)
                    .hint(true)
                    .build();
                let renderer = Render::new(&[Source::Outline]);
                for g in &line.glyphs {
                    let Some(image) = renderer.render(&mut scaler, g.glyph_id as u16) else {
                        continue;
                    };
                    let (mw, mh) = (
                        image.placement.width as usize,
                        image.placement.height as usize,
                    );
                    if mw == 0 || mh == 0 {
                        continue;
                    }
                    if image.data.len() != mw * mh {
                        continue;
                    }
                    let gx = (g.x + image.placement.left as f32).round() as i32;
                    let gy = (g.y - image.placement.top as f32).round() as i32; // swash 底左原点：top 为基线上方高度
                    blit_mask(
                        pixmap.data_mut(),
                        w as usize,
                        h as usize,
                        &image.data,
                        gx,
                        gy,
                        mw,
                        mh,
                        INK,
                    );
                }
            }
        }
    }
    pixmap.data().to_vec()
}

fn vr(x: f32, y: f32, w: f32, h: f32) -> VelloRect {
    // kurbo::Rect::new 是 (x0, y0, x1, y1)，不要误用为宽高
    let (x, y, w, h) = (x as f64, y as f64, w as f64, h as f64);
    VelloRect::new(x, y, x + w, y + h)
}

fn vc_paint(rgb: (u8, u8, u8)) -> VelloColor {
    VelloColor::from_rgba8(rgb.0, rgb.1, rgb.2, 255)
}

fn render_vello(scene: &PageScene, font_data: &FontData) -> VelloPixmap {
    let w = scene.width as u16;
    let h = scene.height as u16;
    let mut ctx = RenderContext::new(w, h);
    let mut resources = Resources::new();

    ctx.set_transform(Affine::IDENTITY);
    ctx.set_paint(vc_paint(BG));
    ctx.fill_rect(&vr(0.0, 0.0, scene.width, scene.height));

    for item in &scene.items {
        match item {
            PageItem::Divider(d) => {
                ctx.set_paint(vc_paint((0x88, 0x88, 0x88)));
                ctx.fill_rect(&vr(
                    d.x,
                    d.y - d.thickness / 2.0,
                    d.width,
                    d.thickness.max(1.0),
                ));
            }
            PageItem::Image(im) => {
                ctx.set_paint(vc_paint(IMG_FILL));
                ctx.fill_rect(&vr(im.x, im.y, im.width, im.height));
                ctx.set_paint(vc_paint(IMG_STROKE));
                // 细边框用四条填充矩形实现
                let t = 1.5f32;
                ctx.fill_rect(&vr(im.x, im.y, im.width, t));
                ctx.fill_rect(&vr(im.x, im.y + im.height - t, im.width, t));
                ctx.fill_rect(&vr(im.x, im.y, t, im.height));
                ctx.fill_rect(&vr(im.x + im.width - t, im.y, t, im.height));
            }
            PageItem::Line(line) => {
                ctx.set_paint(vc_paint(INK));
                let glyphs: Vec<VelloGlyph> = line
                    .glyphs
                    .iter()
                    .map(|g| VelloGlyph {
                        id: g.glyph_id,
                        x: g.x,
                        y: g.y,
                    })
                    .collect::<Vec<_>>();
                let _ = ctx
                    .glyph_run(&mut resources, font_data)
                    .font_size(line.font_size)
                    .hint(true)
                    .fill_glyphs(glyphs.into_iter());
            }
        }
    }
    let mut pixmap = VelloPixmap::new(w, h);
    ctx.flush();
    ctx.render(&mut pixmap, &mut resources);
    pixmap
}

fn write_png(data: &[u8], w: u32, h: u32, path: &std::path::Path) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    writer.write_image_data(data).unwrap();
}

fn write_png_from_vello(pixmap: &VelloPixmap, path: &std::path::Path) {
    // vello_cpu::Pixmap 暴露 data() / data_as_u8_slice()
    let data = pixmap.data_as_u8_slice();
    let (w, h) = (pixmap.width() as u32, pixmap.height() as u32);
    write_png(data, w, h, path);
}

#[derive(Serialize)]
struct BenchReport {
    layout_3000_chars_ms_median: f64,
    layout_3000_chars_ms_all: Vec<f64>,
    layout_pages: usize,
    tiny_skia_render_ms_median: f64,
    tiny_skia_render_ms_all: Vec<f64>,
    vello_cpu_render_ms_median: f64,
    vello_cpu_render_ms_all: Vec<f64>,
    page_pixels: u64,
    layout_200k_chars_ms: f64,
    layout_200k_pages: usize,
    page_index_200k_kb: f64,
    scenes_json_200k_mb: f64,
    rss_delta_200k_mb: f64,
}
