//! Phase 6 繁简转换性能基准（XY-PLAN-015）。
//!
//! 运行：`cargo run --release -q -p xy-reader-app --example script_bench`
//! 对照口径：Phase 0 尚无繁简转换实现，Phase 6 记录真实转换/缓存命中耗时，
//! 要求转换成功且缓存命中不重新执行 OpenCC。

use std::time::Instant;

use xy_reader_app::shared::{convert_text, ScriptConversionCache};
use xy_reader_model::ScriptMode;

fn p50_ms(samples: &mut [f64]) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    samples[samples.len() / 2]
}

fn p90_ms(samples: &mut [f64]) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((samples.len() as f64) * 0.90).ceil() as usize - 1;
    samples[idx.min(samples.len() - 1)]
}

fn mem_mib() -> (f64, f64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let read = |key: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|v| v.trim().split_whitespace().next())
            .and_then(|v| v.parse::<f64>().ok())
            .map(|kib| kib / 1024.0)
            .unwrap_or(0.0)
    };
    (read("VmRSS:"), read("VmHWM:"))
}

fn main() {
    // 3000 字繁体/简体混合长文，按 100 字换行分段，贴近章节转换规模。
    let base = "星閱排版轉換測試用於驗證繁體與簡體切換效能以及偏移映射保留原文換行。";
    let unit: String = base.chars().cycle().take(100).collect();
    let text: String = (0..30).map(|i| format!("{}{}\n", i % 97, unit)).collect();

    // 预热 OpenCC 词典加载（首次转换含一次性初始化成本）。
    let warm = convert_text(&text, ScriptMode::Traditional, true);
    assert!(!warm.fallback_to_source, "OpenCC 初始化失败");
    let t2s_warm = convert_text(&text, ScriptMode::Simplified, true);
    assert!(!t2s_warm.fallback_to_source);
    assert_eq!(warm.opencc_version, "ferrous-opencc 0.4.0");

    let runs = 21usize;
    let mut s2t = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        let out = convert_text(&text, ScriptMode::Traditional, true);
        assert!(!out.fallback_to_source);
        std::hint::black_box(out);
        s2t.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let mut t2s = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        let out = convert_text(&text, ScriptMode::Simplified, true);
        assert!(!out.fallback_to_source);
        std::hint::black_box(out);
        t2s.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let mut off = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        let out = convert_text(&text, ScriptMode::Simplified, false);
        std::hint::black_box(out);
        off.push(t.elapsed().as_secs_f64() * 1000.0);
    }

    let mut cache = ScriptConversionCache::default();
    let first = cache.convert(&text, ScriptMode::Traditional, true);
    assert!(!first.fallback_to_source);
    let hit_runs = 100usize;
    let t = Instant::now();
    for _ in 0..hit_runs {
        let hit = cache.convert(&text, ScriptMode::Traditional, true);
        std::hint::black_box(hit);
    }
    let cache_hit_us = t.elapsed().as_secs_f64() * 1_000_000.0 / hit_runs as f64;

    println!(
        "script_bench chars={} runs={runs} s2t_p50={:.3}ms s2t_p90={:.3}ms t2s_p50={:.3}ms t2s_p90={:.3}ms off_p50={:.3}ms cache_hit_avg={:.3}us cache_entries={}",
        text.chars().count(),
        p50_ms(&mut s2t),
        p90_ms(&mut s2t),
        p50_ms(&mut t2s),
        p90_ms(&mut t2s),
        p50_ms(&mut off),
        cache_hit_us,
        cache.len(),
    );
    let (rss, peak) = mem_mib();
    println!("MEM rss_mib={rss:.1} peak_rss_mib={peak:.1}");
    println!("PASS");
}
