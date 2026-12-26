//! 排版旧/新模式对比探针（`XY-PLAN-015` Phase 0 脚手架）。
//!
//! 默认使用当前旧排版模式输出固定样例指标；`--mode new` 使用 Phase 3 的
//! Parley 主链路（显式对比模式，不改变默认排版行为），供 `tools/typography_compare.py`
//! 与新模式的 probe 结果做结构化对比。

use std::time::Instant;

use serde::Serialize;
use sha2::{Digest, Sha256};
use xy_reader_text::*;

const FONT: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");

#[derive(Serialize)]
struct ProbeOutput {
    schema_version: u32,
    mode: String,
    font_family: String,
    options: OptionsSummary,
    samples: Vec<SampleMetric>,
}

#[derive(Serialize)]
struct OptionsSummary {
    viewport: (f32, f32),
    margins: (f32, f32, f32, f32),
    font_size_px: f32,
    line_height: f32,
    paragraph_spacing_em: f32,
    first_line_indent_em: f32,
    alignment: String,
    letter_spacing_em: f32,
}

#[derive(Serialize)]
struct PageSummary {
    page: usize,
    first_block: usize,
    first_char: usize,
    last_block: usize,
    last_char: usize,
    line_count: usize,
}

#[derive(Serialize)]
struct SampleMetric {
    name: &'static str,
    page_count: usize,
    line_count: usize,
    char_count: usize,
    doc_sha256: String,
    page_text_sha256: String,
    fingerprint: String,
    first_anchor: Option<(usize, usize)>,
    last_anchor: Option<(usize, usize)>,
    pages: Vec<PageSummary>,
    missing_glyphs: usize,
    elapsed_us: u128,
}

fn standard_options() -> LayoutOptions {
    LayoutOptions {
        viewport: (600.0, 800.0),
        margins: EdgeInsets::all(50.0),
        font_family: DEFAULT_FONT_FAMILY.to_string(),
        font_size_px: 32.0,
        line_height: 1.5,
        paragraph_spacing_em: 1.0,
        first_line_indent_em: 2.0,
        alignment: TextAlign::Justify,
        ..LayoutOptions::default()
    }
}

fn strip_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn sha256_text(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    let d = h.finalize();
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn repeat_cn(n: usize) -> String {
    "星阅排版引擎需要正确处理中文断行避头尾标点挤压两端对齐分页锚点映射这是一段用于对比探针的测试文本"
        .chars()
        .cycle()
        .take(n)
        .collect()
}

fn sample_docs() -> Vec<(&'static str, ChapterDoc)> {
    let mut out: Vec<(&'static str, ChapterDoc)> = Vec::new();
    out.push((
        "pure_chinese",
        ChapterDoc {
            blocks: vec![
                Block::Paragraph(RichText::plain(repeat_cn(96))),
                Block::Paragraph(RichText::plain(repeat_cn(72))),
            ],
        },
    ));
    out.push((
        "mixed_latin_numbers",
        ChapterDoc {
            blocks: vec![Block::Paragraph(RichText::plain(
                "星阅 XingYue Reader 2.1 兼容 Legado 生态，圆周率近似为 3.14159，版本号 2026-12-26。\
                 English words should not be split in the middle and numbers stay intact. \
                 末尾再补一些中文，让这一段跨过多个行宽并触发中英混排断行。",
            ))],
        },
    ));
    out.push((
        "punctuation",
        ChapterDoc {
            blocks: vec![Block::Paragraph(RichText::plain(
                "他说：“你好。”随后继续测试标点：句号。逗号，顿号、分号；冒号：问号？叹号！\
                 以及右括号）和右引号”还有省略号……和破折号——再来一个句号。\
                 《书名号》与「直角引号」和（前括号）、【方括号】、%％、, . ; : ? ! ) ] } 混排。"
                    .repeat(2),
            ))],
        },
    ));
    out.push((
        "long_paragraph",
        ChapterDoc {
            blocks: vec![Block::Paragraph(RichText::plain(repeat_cn(600)))],
        },
    ));
    out.push((
        "heading",
        ChapterDoc {
            blocks: vec![
                Block::Heading {
                    level: 1,
                    text: RichText::plain("第十二章 风起青萍"),
                },
                Block::Paragraph(RichText::plain(repeat_cn(120))),
                Block::Paragraph(RichText::plain(repeat_cn(80))),
            ],
        },
    ));
    out.push((
        "image_divider",
        ChapterDoc {
            blocks: vec![
                Block::Paragraph(RichText::plain(repeat_cn(90))),
                Block::Divider,
                Block::Image {
                    id: "fig-1".into(),
                    width_ratio: 0.8,
                    height_over_width: 0.5,
                },
                Block::Paragraph(RichText::plain("图片之后应当继续正常排版。")),
            ],
        },
    ));
    out.push(("empty_chapter", ChapterDoc::default()));
    out.push((
        "missing_glyph",
        ChapterDoc {
            blocks: vec![Block::Paragraph(RichText::plain(
                "缺字测试：龘𠮷🦀 星阅排版保留缺字回退行为。",
            ))],
        },
    ));
    out
}

fn measure(name: &'static str, doc: &ChapterDoc, opts: &LayoutOptions, mode: &str) -> SampleMetric {
    let mut best_us = u128::MAX;
    let mut result: Option<LayoutResult> = None;
    if mode == "new" {
        let face = FontFace::new(
            SYSTEM_DEFAULT_FONT_ID,
            "",
            FontSource::System,
            FONT.to_vec(),
            0,
        )
        .expect("probe new-mode system face");
        let stack = FontStack::system_default_only(face).expect("system-only stack");
        let mut engine = ParleyLayoutEngine::new(stack).expect("probe parley engine");
        let _ = engine.try_layout(doc, opts).expect("probe new layout");
        for _ in 0..3 {
            let started = Instant::now();
            let res = engine.try_layout(doc, opts).expect("probe new layout");
            let elapsed = started.elapsed().as_micros();
            if elapsed < best_us {
                best_us = elapsed;
            }
            result = Some(res);
        }
    } else {
        let mut engine = LayoutEngine::new(FONT).expect("probe test font must load");
        // 第一次布局预热字体/整形缓存，随后取三次中最快耗时作为稳定参考。
        let _ = engine.try_layout(doc, opts).expect("probe layout");
        for _ in 0..3 {
            let started = Instant::now();
            let res = engine.try_layout(doc, opts).expect("probe layout");
            let elapsed = started.elapsed().as_micros();
            if elapsed < best_us {
                best_us = elapsed;
            }
            result = Some(res);
        }
    }
    let res = result.expect("layout result");
    let mut page_text = String::new();
    for page in 0..res.page_count() {
        if let Some(text) = res.page_text(page) {
            page_text.push_str(&text);
        }
    }
    let mut line_count = 0usize;
    let mut missing_glyphs = 0usize;
    for scene in &res.scenes {
        for item in &scene.items {
            if let PageItem::Line(line) = item {
                line_count += 1;
                missing_glyphs += line
                    .glyphs
                    .iter()
                    .filter(|glyph| glyph.glyph_id == 0 || glyph.glyph_id == 0xffff)
                    .count();
            }
        }
    }
    let pages = res
        .pages
        .iter()
        .map(|p| PageSummary {
            page: p.page,
            first_block: p.first.block_idx,
            first_char: p.first.char_offset,
            last_block: p.last.block_idx,
            last_char: p.last.char_offset,
            line_count: p.line_count,
        })
        .collect();
    SampleMetric {
        name,
        page_count: res.page_count(),
        line_count,
        char_count: doc.char_len(),
        doc_sha256: sha256_text(&strip_ws(&doc.plain_text())),
        page_text_sha256: sha256_text(&strip_ws(&page_text)),
        fingerprint: layout_fingerprint_sha256(&res),
        first_anchor: res
            .pages
            .first()
            .map(|p| (p.first.block_idx, p.first.char_offset)),
        last_anchor: res
            .pages
            .last()
            .map(|p| (p.last.block_idx, p.last.char_offset)),
        pages,
        missing_glyphs,
        elapsed_us: best_us,
    }
}

fn main() {
    let mut mode = "old".to_string();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--mode" {
            mode = args.next().unwrap_or_else(|| {
                eprintln!("--mode requires a value (old|new)");
                std::process::exit(2);
            });
        } else if arg == "--help" || arg == "-h" {
            println!("usage: typography_probe [--mode old|new]");
            return;
        } else {
            eprintln!("unknown argument: {arg}");
            std::process::exit(2);
        }
    }
    if mode != "old" && mode != "new" {
        eprintln!("layout mode `{mode}` must be `old` or `new`");
        std::process::exit(2);
    }
    let opts = standard_options();
    let samples = sample_docs()
        .into_iter()
        .map(|(name, doc)| measure(name, &doc, &opts, &mode))
        .collect();
    let output = ProbeOutput {
        schema_version: 1,
        mode,
        font_family: DEFAULT_FONT_FAMILY.to_string(),
        options: OptionsSummary {
            viewport: opts.viewport,
            margins: (
                opts.margins.top,
                opts.margins.right,
                opts.margins.bottom,
                opts.margins.left,
            ),
            font_size_px: opts.font_size_px,
            line_height: opts.line_height,
            paragraph_spacing_em: opts.paragraph_spacing_em,
            first_line_indent_em: opts.first_line_indent_em,
            alignment: "justify".to_string(),
            letter_spacing_em: opts.letter_spacing_em,
        },
        samples,
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&output).expect("serialize probe output")
    );
}
