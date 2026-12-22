//! S3 渲染后端对比：tiny-skia + swash vs vello_cpu
//!
//! 输入是 `xy-text` 产出的 `PageScene`（绝对坐标、字形 id、字号、基线），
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
use xy_text::{Block, ChapterDoc, LayoutEngine, LayoutOptions, PageItem, PageScene, RichText};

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
    let font_path = "assets/fonts/XingYueTestSans.otf";
    let font = std::fs::read(font_path).unwrap();
    let mut engine = LayoutEngine::new(&font).unwrap();

    // 1) 示例章节 → 双后端 PNG
    let doc = sample_doc();
    let opts = LayoutOptions::default();
    let res = engine.layout(&doc, &opts);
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
        let r = engine.layout(&long, &opts);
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
    let res_huge = engine.layout(&huge, &opts);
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
}

fn sample_doc() -> ChapterDoc {
    let mut blocks = vec![Block::Heading {
        level: 1,
        text: RichText::plain("第一章 星阅排版验证"),
    }];
    let paragraphs = [
        "星阅是一款兼容 Legado 生态的跨平台阅读软件。本段用于验证中文断行、首行缩进、标点挤压与两端对齐。“避头尾”规则要求行首不能出现句号、逗号等停顿标点，行尾不能出现前引号或前括号。",
        "第二段继续测试：数字 3.14159 与英文 XingYue Reader 不应被拆开；连续标点（如“。”）应当可以压缩。在较长段落中，排版引擎需要把剩余宽度均匀分配到行内字间，保持左右边缘整齐。",
        "标题、图片、分隔线、页码都与 Block 模型一一对应。每一行都会记录字符区间，供后续进度锚点、划词与笔记定位使用。",
        "当一段文字接近页面底部时，引擎必须避免标题单独留在页尾，也要避免段落的最后一行孤零零落到下一页。若整段放不下，宁可把整段挪到下一页，也不留下孤行。",
        "这一页之后的图片与分隔线用于验证非文本块的分页行为：图片整块移动，若本页剩余空间不足则另起一页，不会从中间截断。",
        "最后一段用来填满页面。中文排版里，两端对齐会拉伸字与字之间的空隙，而不是拉伸标点内部的空白；句号、逗号与前引号之间的挤压可以腾出半字宽度，让行尾更稳定。",
        "再补一些测试文本以便触发第二页。星阅的排版管线分为归一化、样式、字体回退、整形、断行与分页六段；本切片实现的是其中最小但可验证的闭环。",
        "同一段文字在不同平台上必须得到完全一致的断行点与每页字符区间，因此行宽、字距、缩进和避头尾规则都要以确定性的浮点预算固定下来。",
        "这一段继续延长，确保示例文档至少跨两页，方便肉眼检查分页锚点与页首页尾的标点。",
    ];
    for p in paragraphs {
        blocks.push(Block::Paragraph(RichText::plain(p)));
    }
    blocks.push(Block::Divider);
    blocks.push(Block::Image {
        id: "cover-placeholder".into(),
        width_ratio: 0.8,
        height_over_width: 0.5,
    });
    blocks.push(Block::Paragraph(RichText::plain(
        "图片之后应当继续正常排版。",
    )));
    ChapterDoc { blocks }
}

fn long_doc(chars: usize) -> ChapterDoc {
    let base = "星阅排版引擎最小纵向切片用于验证中文断行首行缩进标点挤压两端对齐避头尾规则与分页锚点映射。";
    let unit: String = base.chars().cycle().take(100).collect();
    let n = chars.div_ceil(100);
    let mut blocks = Vec::with_capacity(n + 1);
    blocks.push(Block::Heading {
        level: 1,
        text: RichText::plain("性能基准：三千字"),
    });
    for i in 0..n {
        blocks.push(Block::Paragraph(RichText::plain(format!(
            "{}{}",
            i % 97,
            unit
        ))));
    }
    ChapterDoc { blocks }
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
