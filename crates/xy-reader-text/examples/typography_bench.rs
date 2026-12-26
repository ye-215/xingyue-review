//! XY-PLAN-015 Phase 6：章节排版 release 性能基准（旧自研断行 vs Parley 新主链路）。
//!
//! 运行：`cargo run --release -p xy-reader-text --example typography_bench -- --chars 3000 --runs 21`
//! 对照口径：同一字体、同一 `ChapterDoc`、同一 `LayoutOptions`；旧链路为 Phase 0 基线实现，
//! 新链路为 Phase 3–5 的 Parley 主链路。P50 劣化超过 15% 时退出码为 1。

use std::time::Instant;

use xy_reader_text::{
    long_doc, FontFace, FontSource, FontStack, LayoutEngine, LayoutOptions, ParleyLayoutEngine,
    SYSTEM_DEFAULT_FONT_ID,
};

fn read_rss_kib() -> Option<(u64, u64)> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let mut rss = None;
    let mut hwm = None;
    for line in status.lines() {
        if let Some(value) = line.strip_prefix("VmRSS:") {
            rss = value.split_whitespace().next()?.parse::<u64>().ok();
        } else if let Some(value) = line.strip_prefix("VmHWM:") {
            hwm = value.split_whitespace().next()?.parse::<u64>().ok();
        }
    }
    Some((rss?, hwm?))
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    let index = ((sorted.len() as f64) * fraction).ceil() as usize;
    sorted[index.saturating_sub(1).min(sorted.len() - 1)]
}

fn summarize(mut values: Vec<f64>) -> (f64, f64, f64, f64) {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let min = values[0];
    let p50 = percentile(&values, 0.50);
    let p90 = percentile(&values, 0.90);
    let max = values[values.len() - 1];
    (min, p50, p90, max)
}

fn main() {
    let mut chars = 3000usize;
    let mut runs = 21usize;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--chars" => chars = args.next().and_then(|v| v.parse().ok()).expect("chars"),
            "--runs" => runs = args.next().and_then(|v| v.parse().ok()).expect("runs"),
            other => panic!("unknown argument: {other}"),
        }
    }
    let font_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/fonts/XingYueTestSans.otf"
    );
    let font = std::fs::read(font_path).expect("read test font");
    let doc = long_doc(chars);
    let options = LayoutOptions::default();

    let mut old_engine = LayoutEngine::new(&font).expect("old layout engine");
    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        font.clone(),
        0,
    )
    .expect("font face");
    let stack = FontStack::system_default_only(face).expect("font stack");
    let mut new_engine = ParleyLayoutEngine::new(stack).expect("parley layout engine");

    for _ in 0..3 {
        old_engine.layout(&doc, &options);
        new_engine
            .try_layout(&doc, &options)
            .expect("warmup parley");
    }
    let old_pages = old_engine.layout(&doc, &options).page_count();
    let new_result = new_engine
        .try_layout(&doc, &options)
        .expect("parley layout");
    let new_pages = new_result.page_count();

    let mut old_ms = Vec::with_capacity(runs);
    let mut new_ms = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        let old = old_engine.layout(&doc, &options);
        std::hint::black_box(old);
        old_ms.push(start.elapsed().as_secs_f64() * 1000.0);

        let start = Instant::now();
        let new = new_engine
            .try_layout(&doc, &options)
            .expect("parley layout");
        std::hint::black_box(new);
        new_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let (old_min, old_p50, old_p90, old_max) = summarize(old_ms);
    let (new_min, new_p50, new_p90, new_max) = summarize(new_ms);
    let ratio = new_p50 / old_p50;
    let rss = read_rss_kib();
    println!(
        "typography_bench chars={chars} runs={runs} old_pages={old_pages} new_pages={new_pages}"
    );
    println!("OLD ms min={old_min:.3} p50={old_p50:.3} p90={old_p90:.3} max={old_max:.3}");
    println!("NEW ms min={new_min:.3} p50={new_p50:.3} p90={new_p90:.3} max={new_max:.3}");
    println!("RATIO new_p50/old_p50={ratio:.3} (threshold 1.150)");
    if let Some((rss_kib, hwm_kib)) = rss {
        println!(
            "MEM rss_mib={:.1} peak_rss_mib={:.1}",
            rss_kib as f64 / 1024.0,
            hwm_kib as f64 / 1024.0
        );
    }
    if ratio > 1.15 {
        eprintln!("FAIL: Parley chapter layout P50 degraded more than 15% vs old baseline");
        std::process::exit(1);
    }
    println!("PASS");
}
