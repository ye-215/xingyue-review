//! XY-PLAN-015：章节排版 release 性能基准（Parley 主链路）。
//!
//! 运行：`cargo run --release -p xy-reader-text --example typography_bench -- --chars 3000 --runs 21`
//! 旧自研引擎已删除，本基准仅测量当前 Parley 主链路。

use std::time::Instant;

use xy_reader_text::{
    long_doc, FontFace, FontSource, FontStack, LayoutOptions, ParleyLayoutEngine,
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
    let face =
        FontFace::new(SYSTEM_DEFAULT_FONT_ID, "", FontSource::System, font, 0).expect("font face");
    let stack = FontStack::system_default_only(face).expect("font stack");
    let mut engine = ParleyLayoutEngine::new(stack).expect("parley layout engine");

    for _ in 0..3 {
        engine
            .try_layout(&doc, &options)
            .expect("warmup parley layout");
    }
    let pages = engine
        .try_layout(&doc, &options)
        .expect("parley layout")
        .page_count();

    let mut ms = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        let layout = engine.try_layout(&doc, &options).expect("parley layout");
        std::hint::black_box(layout);
        ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let (min, p50, p90, max) = summarize(ms);
    println!("typography_bench chars={chars} runs={runs} pages={pages}");
    println!("PARLEY ms min={min:.3} p50={p50:.3} p90={p90:.3} max={max:.3}");
    if let Some((rss_kib, hwm_kib)) = read_rss_kib() {
        println!(
            "MEM rss_mib={:.1} peak_rss_mib={:.1}",
            rss_kib as f64 / 1024.0,
            hwm_kib as f64 / 1024.0
        );
    }
}
