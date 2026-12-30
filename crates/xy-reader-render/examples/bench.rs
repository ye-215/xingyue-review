//! T17 性能基准：3000 字排版后的 1080×2400 单页 vello_cpu 光栅耗时。
//!
//! 运行：`cargo run --release -p xy-reader-render --example bench`
//! DoD：P90 ≤ 30 ms（Linux 主机代理；K40 真机 Phase 0 已测得 P90 10.2 ms）。

use std::time::Instant;

use xy_reader_render::{PageRenderer, RenderTheme};
use xy_reader_text::{
    long_doc, FontFace, FontSource, FontStack, LayoutOptions, ParleyLayoutEngine,
    SYSTEM_DEFAULT_FONT_ID,
};

fn main() {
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
    let mut engine = ParleyLayoutEngine::new(stack).expect("layout engine");
    let doc = long_doc(3000);
    let layout = engine
        .try_layout(&doc, &LayoutOptions::default())
        .expect("layout");
    let scene = &layout.scenes[0];
    assert_eq!((scene.width, scene.height), (1080.0, 2400.0));

    let mut renderer = PageRenderer::new(&font).expect("renderer");
    let theme = RenderTheme::paper();

    // 预热（字体/字形缓存、分配器）
    for _ in 0..3 {
        let frame = renderer.render_scene(scene, &theme).expect("warmup render");
        assert_eq!(frame.rgba.len(), 1080 * 2400 * 4);
    }

    let runs = 30usize;
    let mut ms = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        let frame = renderer.render_scene(scene, &theme).expect("render");
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(frame.rgba.len(), 1080 * 2400 * 4);
        ms.push(elapsed);
    }
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p50 = ms[runs / 2];
    let p90_index = ((runs as f64) * 0.90).ceil() as usize - 1;
    let p90 = ms[p90_index.min(runs - 1)];
    let max = ms[runs - 1];
    println!(
        "xy-reader-render 1080x2400 vello_cpu: n={runs}, P50={p50:.2}ms, P90={p90:.2}ms, max={max:.2}ms (threshold 30ms)"
    );
    if p90 > 30.0 {
        eprintln!("FAIL: P90 {p90:.2}ms > 30ms");
        std::process::exit(1);
    }
    println!("PASS");
}
