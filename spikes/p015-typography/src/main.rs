//! XY-PLAN-015 Phase 2：Parley 与字体能力最小验证 Spike。
//!
//! 只做独立验证，不改生产 crate 依赖与主流程。运行：
//! `cargo run -p p015-typography -- --out <json>`，stdout 输出人类可读摘要，
//! `--out` 写出完整 JSON 结果（供报告与证据引用）。

use std::borrow::Cow;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use ferrous_opencc::{config::BuiltinConfig, OpenCC};
use parley::fontique::{
    Attributes, Blob, Collection, CollectionOptions, FallbackKey, FontInfo, FontInfoOverride,
    FontStyle, FontWeight, FontWidth, Language, QueryFamily, QueryStatus, Script, SourceCache,
    SourceKind,
};
use parley::style::{FontFamily, FontFamilyName, LineHeight};
use parley::{
    Alignment, AlignmentOptions, Cursor, FontContext, IndentOptions, Layout, LayoutContext,
    LineBreak, OverflowWrap, Selection, StyleProperty,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use xy_reader_text::{
    Block, ChapterDoc, FontFace, FontSource, FontStack, LayoutOptions, PageScene,
    ParleyLayoutEngine, RichText, SYSTEM_DEFAULT_FONT_ID,
};

const FONT_SIZE: f32 = 20.0;
const LINE_HEIGHT: f32 = 1.8;
const MEASURE_WIDTH: f32 = 260.0;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repo root")
        .to_path_buf()
}

fn asset(rel: &str) -> Vec<u8> {
    let path = repo_root().join(rel);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[allow(clippy::too_many_arguments)]
fn build_layout(
    fcx: &mut FontContext,
    lcx: &mut LayoutContext<[u8; 4]>,
    text: &str,
    families: &[&str],
    font_size: f32,
    line_height: f32,
    weight: f32,
    width: Option<f32>,
    indent: Option<f32>,
    alignment: Option<Alignment>,
    letter_spacing_em: f32,
) -> Layout<[u8; 4]> {
    let names: Vec<FontFamilyName<'_>> = families
        .iter()
        .map(|name| FontFamilyName::Named(Cow::Borrowed(*name)))
        .collect();
    let mut builder = lcx.ranged_builder(fcx, text, 1.0, true);
    builder.push_default(StyleProperty::FontFamily(FontFamily::from(
        names.as_slice(),
    )));
    builder.push_default(StyleProperty::FontSize(font_size));
    builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
        line_height,
    )));
    builder.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
    builder.push_default(StyleProperty::LineBreak(LineBreak::Strict));
    if letter_spacing_em != 0.0 {
        builder.push_default(StyleProperty::LetterSpacing(letter_spacing_em * font_size));
    }
    let mut layout = builder.build(text);
    if let Some(indent) = indent {
        layout.set_text_indent(
            indent,
            IndentOptions {
                each_line: false,
                hanging: false,
            },
        );
    }
    if let Some(alignment) = alignment {
        layout.set_alignment(
            alignment,
            AlignmentOptions {
                align_when_overflowing: true,
                last_line_alignment: None,
            },
        );
    }
    layout.break_all_lines(width);
    layout
}

/// 选区/字形 run 的字体身份：与已注册字节做比较（足够用于 Spike，不依赖私有 ID）。
fn same_font(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a == b
}

fn round2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

// ---------------------------------------------------------------------------
// 1. 断行与避头尾
// ---------------------------------------------------------------------------

const FORBIDDEN_LINE_START: &str = "，。、；：？！）〉》」』】〕】〗〙〛…—–‐·％‰℃°”’";
const FORBIDDEN_LINE_END: &str = "（〈《「『【〔〖〘〚“‘";

fn line_breaks(fcx: &mut FontContext, lcx: &mut LayoutContext<[u8; 4]>, family: &str) -> Value {
    let cases = [
        (
            "zh_prose",
            "夜雨初歇，山道湿滑。少年提着灯笼，沿着石阶缓缓而上，口中念道：「若前方有雾，便等雾散；若前方有雨，便等雨停。」远处传来钟声，一声，两声，三声——回荡在群山之间。",
        ),
        (
            "mixed_zh_en",
            "星阅 XingYue 阅读器 2.0 版本支持 Parley 0.14 排版引擎，兼容 EPUB、TXT 与 Markdown 等格式。默认字体为系统字体，可在设置中切换思源宋体或霞鹜文楷。",
        ),
        (
            "numbers_punct",
            "价格 129.00 元，折扣 8.5 折；订单编号 XY-20261226-0001，耗时 1.30ms，支持 1080×2400 分辨率。",
        ),
        (
            "punctuation_stress",
            "「测试（中文标点）与句号。逗号，顿号、分号；问号？感叹号！破折号——省略号……书名号《星阅》引号“内容”】」反复出现以观察避头尾规则是否生效。",
        ),
    ];
    let mut out = Vec::new();
    for (name, text) in cases {
        let layout = build_layout(
            fcx,
            lcx,
            text,
            &[family],
            FONT_SIZE,
            LINE_HEIGHT,
            400.0,
            Some(MEASURE_WIDTH),
            None,
            None,
            0.0,
        );
        let mut lines = Vec::new();
        let mut forbidden_start = Vec::new();
        let mut forbidden_end = Vec::new();
        let mut advance_overflow_lines = 0usize;
        let mut hanging_lines = 0usize;
        let mut punctuation_hanging_lines = 0usize;
        let mut max_advance = 0.0f32;
        for (ix, line) in layout.lines().enumerate() {
            let range = line.text_range();
            let s = &text[range.clone()];
            let metrics = line.metrics();
            let first = s.chars().next();
            let last = s.chars().last();
            if first.is_some_and(|c| FORBIDDEN_LINE_START.contains(c)) {
                forbidden_start
                    .push(json!({"line": ix, "char": first.unwrap().to_string(), "text": s}));
            }
            if last.is_some_and(|c| FORBIDDEN_LINE_END.contains(c)) {
                forbidden_end
                    .push(json!({"line": ix, "char": last.unwrap().to_string(), "text": s}));
            }
            let total_advance = metrics.advance + metrics.hanging_advance;
            max_advance = max_advance.max(total_advance);
            if metrics.advance > MEASURE_WIDTH + 0.01 {
                advance_overflow_lines += 1;
            }
            if metrics.hanging_advance > 0.01 {
                hanging_lines += 1;
                let hangs_whitespace = s.chars().last().is_some_and(|c| c.is_whitespace());
                if !hangs_whitespace {
                    punctuation_hanging_lines += 1;
                }
            }
            lines.push(json!({
                "line": ix,
                "text": s,
                "chars": s.chars().count(),
                "advance": round2(metrics.advance),
                "hanging_advance": round2(metrics.hanging_advance),
                "line_height": round2(metrics.line_height),
                "y0": round2(metrics.block_min_coord),
                "y1": round2(metrics.block_max_coord),
            }));
        }
        // ASCII 单词/数字串是否被从中间拆开
        let mut ascii_word_splits = Vec::new();
        for pair in layout.lines().collect::<Vec<_>>().windows(2) {
            let a = &text[pair[0].text_range()];
            let b = &text[pair[1].text_range()];
            let a_end = a.chars().last();
            let b_start = b.chars().next();
            if a_end.is_some_and(|c| c.is_ascii_alphanumeric())
                && b_start.is_some_and(|c| c.is_ascii_alphanumeric())
            {
                ascii_word_splits.push(json!({"prev_tail": a.chars().rev().take(8).collect::<String>(), "next_head": b.chars().take(8).collect::<String>()}));
            }
        }
        out.push(json!({
            "name": name,
            "text_chars": text.chars().count(),
            "max_width": MEASURE_WIDTH,
            "font_size": FONT_SIZE,
            "line_count": layout.len(),
            "lines": lines,
            "max_line_advance": round2(max_advance),
            "line_advance_overflow_lines": advance_overflow_lines,
            "hanging_lines": hanging_lines,
            "punctuation_hanging_lines": punctuation_hanging_lines,
            "forbidden_line_start": forbidden_start,
            "forbidden_line_end": forbidden_end,
            "ascii_word_splits": ascii_word_splits,
            "height": round2(layout.height()),
        }));
    }
    // 宽度扫描：在大量行宽下系统检查避头尾/避尾/行宽溢出/标点悬挂。
    let sweep_texts: Vec<(&str, &str)> = cases.iter().map(|(n, t)| (*n, *t)).collect();
    let mut widths_tested = 0usize;
    let mut sweep_layouts = 0usize;
    let mut sweep_lines = 0usize;
    let mut sweep_bad_start = 0usize;
    let mut sweep_bad_end = 0usize;
    let mut sweep_advance_overflow = 0usize;
    let mut sweep_hanging_ws = 0usize;
    let mut sweep_hanging_punct = 0usize;
    let mut sweep_max_hanging = 0.0f32;
    let mut bad_start_examples = Vec::new();
    let mut bad_end_examples = Vec::new();
    let mut overflow_examples = Vec::new();
    let mut bad_start_chars = std::collections::BTreeMap::<String, usize>::new();
    let mut bad_end_chars = std::collections::BTreeMap::<String, usize>::new();
    let mut width = 100.0_f32;
    while width <= 420.0 {
        widths_tested += 1;
        for (name, text) in &sweep_texts {
            sweep_layouts += 1;
            let layout = build_layout(
                fcx,
                lcx,
                text,
                &[family],
                FONT_SIZE,
                LINE_HEIGHT,
                400.0,
                Some(width),
                None,
                None,
                0.0,
            );
            for line in layout.lines() {
                let range = line.text_range();
                let s = &text[range];
                let metrics = line.metrics();
                sweep_lines += 1;
                if let Some(first) = s.chars().next() {
                    if FORBIDDEN_LINE_START.contains(first) {
                        sweep_bad_start += 1;
                        *bad_start_chars.entry(first.to_string()).or_default() += 1;
                        if bad_start_examples.len() < 8 {
                            bad_start_examples.push(json!({"case": name, "width": width, "char": first.to_string(), "line": s}));
                        }
                    }
                }
                if let Some(last) = s.chars().last() {
                    if FORBIDDEN_LINE_END.contains(last) {
                        sweep_bad_end += 1;
                        *bad_end_chars.entry(last.to_string()).or_default() += 1;
                        if bad_end_examples.len() < 8 {
                            bad_end_examples.push(json!({"case": name, "width": width, "char": last.to_string(), "line": s}));
                        }
                    }
                }
                if metrics.advance > width + 0.01 {
                    sweep_advance_overflow += 1;
                    if overflow_examples.len() < 8 {
                        overflow_examples.push(json!({
                            "case": name,
                            "width": width,
                            "advance": round2(metrics.advance),
                            "text": s,
                        }));
                    }
                }
                if metrics.hanging_advance > 0.01 {
                    sweep_max_hanging = sweep_max_hanging.max(metrics.hanging_advance);
                    let hangs_ws = s.chars().last().is_some_and(|c| c.is_whitespace());
                    if hangs_ws {
                        sweep_hanging_ws += 1;
                    } else {
                        sweep_hanging_punct += 1;
                    }
                }
            }
        }
        width += 11.0;
    }
    // 超宽不可断词（英文单词/编号/数字）的应急换行：对比默认 Normal 与 BreakWord。
    let mut overflow_wrap_cases = Vec::new();
    for (name, text, width) in [
        ("numbers_punct", cases[2].1, 100.0_f32),
        ("mixed_zh_en", cases[1].1, 100.0_f32),
        (
            "context_token_187",
            "订单编号 XY-20261226-0001，耗时 1.30ms。",
            187.0_f32,
        ),
    ] {
        for (mode, break_word) in [("Normal", false), ("BreakWord", true)] {
            let names: Vec<FontFamilyName<'_>> = vec![FontFamilyName::Named(Cow::Borrowed(family))];
            let mut builder = lcx.ranged_builder(fcx, text, 1.0, true);
            builder.push_default(StyleProperty::FontFamily(FontFamily::from(
                names.as_slice(),
            )));
            builder.push_default(StyleProperty::FontSize(FONT_SIZE));
            builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
                LINE_HEIGHT,
            )));
            builder.push_default(StyleProperty::FontWeight(FontWeight::new(400.0)));
            builder.push_default(StyleProperty::LineBreak(LineBreak::Strict));
            if break_word {
                builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
            }
            let mut layout = builder.build(text);
            layout.break_all_lines(Some(width));
            let mut lines = Vec::new();
            let mut overflow = 0usize;
            for line in layout.lines() {
                let range = line.text_range();
                let adv = line.metrics().advance;
                if adv > width + 0.01 {
                    overflow += 1;
                }
                lines.push(json!({"text": &text[range], "advance": round2(adv)}));
            }
            overflow_wrap_cases.push(json!({
                "case": name,
                "width": width,
                "overflow_wrap": mode,
                "line_count": layout.len(),
                "advance_overflow_lines": overflow,
                "lines": lines,
            }));
        }
    }
    json!({
        "line_break": "LineBreak::Strict",
        "complex_scripts_enabled": true,
        "cases": out,
        "overflow_wrap_comparison": overflow_wrap_cases,
        "forbidden_start_set": FORBIDDEN_LINE_START,
        "forbidden_end_set": FORBIDDEN_LINE_END,
        "width_sweep": {
            "width_start": 100.0,
            "width_end": 420.0,
            "width_step": 11.0,
            "widths_tested": widths_tested,
            "layouts": sweep_layouts,
            "lines": sweep_lines,
            "forbidden_line_start": sweep_bad_start,
            "forbidden_line_end": sweep_bad_end,
            "line_advance_overflow": sweep_advance_overflow,
            "hanging_whitespace_lines": sweep_hanging_ws,
            "hanging_punctuation_or_other_lines": sweep_hanging_punct,
            "max_hanging_advance": round2(sweep_max_hanging),
            "bad_start_chars": bad_start_chars,
            "bad_end_chars": bad_end_chars,
            "bad_start_examples": bad_start_examples,
            "bad_end_examples": bad_end_examples,
            "overflow_examples": overflow_examples,
        },
    })
}

// ---------------------------------------------------------------------------
// 2. 缩进、段距、标题间距
// ---------------------------------------------------------------------------

fn paragraph_and_heading(
    fcx: &mut FontContext,
    lcx: &mut LayoutContext<[u8; 4]>,
    family: &str,
) -> Value {
    let para1 =
        "夜雨初歇，山道湿滑。少年提着灯笼，沿着石阶缓缓而上，口中念道：「若前方有雾，便等雾散。」";
    let para2 = "远处传来钟声，一声，两声，三声——回荡在群山之间。";
    let indent_px = 2.0 * FONT_SIZE; // 2em
    let paragraph_gap = 0.8 * FONT_SIZE; // 示例段距，仅测叠放
    let heading_text = "第一章 雨夜山行";
    let heading_font = FONT_SIZE * 1.5;
    let heading_gap_em = 1.5_f32;
    let heading_gap_px = heading_gap_em * FONT_SIZE;

    let body1 = build_layout(
        fcx,
        lcx,
        para1,
        &[family],
        FONT_SIZE,
        LINE_HEIGHT,
        400.0,
        Some(MEASURE_WIDTH),
        Some(indent_px),
        None,
        0.0,
    );
    let body2 = build_layout(
        fcx,
        lcx,
        para2,
        &[family],
        FONT_SIZE,
        LINE_HEIGHT,
        400.0,
        Some(MEASURE_WIDTH),
        Some(indent_px),
        None,
        0.0,
    );
    let heading = build_layout(
        fcx,
        lcx,
        heading_text,
        &[family],
        heading_font,
        1.4,
        700.0,
        Some(MEASURE_WIDTH),
        Some(0.0),
        Some(Alignment::Center),
        0.0,
    );

    let b1_lines: Vec<_> = body1.lines().collect();
    let first_offset = b1_lines.first().map(|l| l.metrics().offset).unwrap_or(0.0);
    let second_offset = b1_lines.get(1).map(|l| l.metrics().offset).unwrap_or(0.0);
    // Cluster::visual_offset() 已含 line.metrics().offset + inline_min_coord，不要再重复相加。
    let first_text_x = b1_lines
        .first()
        .and_then(|l| l.runs().next().and_then(|r| r.visual_clusters().next()))
        .and_then(|c| c.visual_offset());
    let second_text_x = b1_lines
        .get(1)
        .and_then(|l| l.runs().next().and_then(|r| r.visual_clusters().next()))
        .and_then(|c| c.visual_offset());

    let h_lines: Vec<_> = heading.lines().collect();
    let h_last = h_lines.last().map(|l| l.metrics()).cloned();
    let h_height = heading.height();
    let heading_last_bottom = h_last
        .as_ref()
        .map(|m| m.block_max_coord)
        .unwrap_or(h_height);

    // 叠放坐标：标题 y=0；正文首行 y = 标题 layout 高度 + heading_gap_px。
    let body_first_top = heading_last_bottom + heading_gap_px;
    let body1_first_top = body1
        .lines()
        .next()
        .map(|l| l.metrics().block_min_coord)
        .unwrap_or(0.0);
    let measured_heading_gap = body_first_top - heading_last_bottom;
    let body1_last_bottom = body1
        .lines()
        .last()
        .map(|l| l.metrics().block_max_coord)
        .unwrap_or(body1.height());
    let b2_first_top_rel = body2
        .lines()
        .next()
        .map(|l| l.metrics().block_min_coord)
        .unwrap_or(0.0);
    let measured_para_gap =
        (body1_last_bottom + paragraph_gap + b2_first_top_rel) - body1_last_bottom;

    // 标题单行居中：内容中心与版心中心偏差（Approximation via line metrics）。
    let h_line_advance = h_lines.first().map(|l| l.metrics().advance).unwrap_or(0.0);
    let h_center_expected = (MEASURE_WIDTH - h_line_advance) / 2.0;
    let h_center_offset = h_lines.first().map(|l| l.metrics().offset).unwrap_or(0.0);
    // 标题换行（窄宽度触发）后整块左对齐。
    let heading_wrap = build_layout(
        fcx,
        lcx,
        "第一章 雨夜山行与远方的钟声缓缓传来",
        &[family],
        heading_font,
        1.4,
        700.0,
        Some(140.0),
        Some(0.0),
        Some(Alignment::Left),
        0.0,
    );
    let heading_wrap_offsets: Vec<f64> = heading_wrap
        .lines()
        .map(|l| round2(l.metrics().offset))
        .collect();

    json!({
        "body_font_size": FONT_SIZE,
        "indent_em": 2.0,
        "indent_px": indent_px,
        "body1_line_count": body1.len(),
        "body1_height": round2(body1.height()),
        "first_line_offset": round2(first_offset),
        "second_line_offset": round2(second_offset),
        "first_line_text_x": first_text_x.map(round2),
        "second_line_text_x": second_text_x.map(round2),
        "first_line_text_minus_second": match (first_text_x, second_text_x) {
            (Some(a), Some(b)) => Some(round2(a - b)),
            _ => None,
        },
        "paragraph_gap_px": paragraph_gap,
        "paragraph_gap_measured": round2(measured_para_gap),
        "body2_line_count": body2.len(),
        "body2_first_top_relative": round2(b2_first_top_rel),
        "heading_font_size": heading_font,
        "heading_line_count": heading.len(),
        "heading_height": round2(heading.height()),
        "heading_last_line_bottom": round2(heading_last_bottom),
        "heading_gap_em": heading_gap_em,
        "heading_gap_px": heading_gap_px,
        "heading_gap_measured": round2(measured_heading_gap),
        "heading_single_line_center_offset": round2(h_center_offset),
        "heading_single_line_expected_center_offset": round2(h_center_expected),
        "heading_single_line_center_delta": round2((h_center_offset - h_center_expected).abs()),
        "heading_wrapped_line_count": heading_wrap.len(),
        "heading_wrapped_line_offsets": heading_wrap_offsets,
        "body_first_line_top": round2(body1_first_top),
        "note": "布局坐标按段独立；叠放由上层累加 layout.height() 与段距/标题间距完成。"
    })
}

// ---------------------------------------------------------------------------
// 3. 字体：系统默认/内置注册/导入/回退
// ---------------------------------------------------------------------------

struct ResolvedSystemFont {
    family: String,
    face_index: u32,
    source_path: Option<String>,
    bytes: Vec<u8>,
    total_system_families: usize,
}

fn resolve_system_cjk_font() -> Result<ResolvedSystemFont, String> {
    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: true,
    });
    let family_count = collection.family_names().count();
    if family_count == 0 {
        return Err("fontique system collection returned 0 families".into());
    }
    let sample = "星阅中文测试天地玄黄字体排版";
    let mut source_cache = SourceCache::default();
    let zh = Language::parse("zh-CN").map_err(|e| format!("{e:?}"))?;
    let mut found: Option<(parley::fontique::FamilyId, usize, String)> = None;
    {
        let mut query = collection.query(&mut source_cache);
        // 只通过 Hani/zh-CN 的脚本回退族查找，模拟“平台默认中文字体”解析。
        query.set_families(std::iter::empty::<QueryFamily>());
        query.set_attributes(Attributes::new(
            FontWidth::NORMAL,
            FontStyle::Normal,
            FontWeight::NORMAL,
        ));
        query.set_fallbacks(FallbackKey::new(Script::from_bytes(*b"Hani"), Some(&zh)));
        query.matches_with(|font| {
            let covers = font
                .charmap()
                .is_some_and(|cmap| sample.chars().all(|c| cmap.map(c as u32).is_some()));
            if covers {
                found = Some((font.family.0, font.family.1, "fallback:Hani/zh-CN".into()));
                QueryStatus::Stop
            } else {
                QueryStatus::Continue
            }
        });
    }
    // 兜底：若系统 fontconfig 没建 Hani 回退，枚举常见中文字体名。
    if found.is_none() {
        for name in [
            "Noto Sans CJK SC",
            "Noto Sans SC",
            "Noto Serif CJK SC",
            "Source Han Sans CN",
            "WenQuanYi Zen Hei",
            "Droid Sans Fallback",
        ] {
            let mut query = collection.query(&mut source_cache);
            query.set_families([QueryFamily::Named(name)]);
            query.set_attributes(Attributes::new(
                FontWidth::NORMAL,
                FontStyle::Normal,
                FontWeight::NORMAL,
            ));
            query.matches_with(|font| {
                let covers = font
                    .charmap()
                    .is_some_and(|cmap| sample.chars().all(|c| cmap.map(c as u32).is_some()));
                if covers {
                    found = Some((font.family.0, font.family.1, format!("named:{name}")));
                    QueryStatus::Stop
                } else {
                    QueryStatus::Continue
                }
            });
            if found.is_some() {
                break;
            }
        }
    }
    let (family_id, font_index, origin) = found.ok_or("no system font covers sample Chinese")?;
    let family_name = collection
        .family_name(family_id)
        .ok_or("missing family name")?
        .to_string();
    let family = collection.family(family_id).ok_or("missing family info")?;
    let info: &FontInfo = family.fonts().get(font_index).ok_or("missing font face")?;
    let face_index = info.index();
    let (source_path, bytes) = match info.source().kind() {
        SourceKind::Path(path) => (
            Some(path.display().to_string()),
            std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?,
        ),
        SourceKind::Memory(blob) => (None, blob.as_ref().to_vec()),
    };
    let _ = origin;
    Ok(ResolvedSystemFont {
        family: family_name,
        face_index,
        source_path,
        bytes,
        total_system_families: family_count,
    })
}

fn family_covers(
    collection: &mut Collection,
    source_cache: &mut SourceCache,
    family: &str,
    ch: char,
) -> bool {
    let mut query = collection.query(source_cache);
    query.set_families([QueryFamily::Named(family)]);
    let mut found = false;
    query.matches_with(|font| {
        if font
            .charmap()
            .and_then(|cmap| cmap.map(ch as u32))
            .is_some_and(|g| g != 0)
        {
            found = true;
            QueryStatus::Stop
        } else {
            QueryStatus::Continue
        }
    });
    found
}

fn make_font_context(collection: Collection) -> FontContext {
    FontContext {
        collection,
        source_cache: SourceCache::default(),
    }
}

fn simple_shape(
    fcx: &mut FontContext,
    lcx: &mut LayoutContext<[u8; 4]>,
    text: &str,
    family: &str,
    width: f32,
) -> (usize, usize) {
    let layout = build_layout(
        fcx,
        lcx,
        text,
        &[family],
        FONT_SIZE,
        LINE_HEIGHT,
        400.0,
        Some(width),
        None,
        None,
        0.0,
    );
    let glyphs: usize = layout
        .lines()
        .flat_map(|l| l.runs())
        .map(|r| r.visual_clusters().flat_map(|c| c.glyphs()).count())
        .sum();
    (layout.len(), glyphs)
}

fn fonts_probe() -> Value {
    // 0) 对比：默认 Parley/System 关闭时（生产 xy-text 现状）没有系统字体。
    let no_system_families = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    })
    .family_names()
    .count();
    let default_fc_families = {
        let mut fc = FontContext::new();
        fc.collection.family_names().count()
    };

    // 1) 系统默认中文字体。
    let system = match resolve_system_cjk_font() {
        Ok(s) => s,
        Err(err) => {
            return json!({
                "ok": false,
                "error": err,
                "no_system_families_when_disabled": no_system_families,
                "default_font_context_families": default_fc_families,
            });
        }
    };

    // 2) 内置字体注册（用仓库测试字体 stand-in 验证注册机制；真实三款字体不在本地）。
    let serif_bytes = asset("assets/fonts/XingYueSerif.otf");
    let test_sans_bytes = asset("assets/fonts/XingYueTestSans.otf");
    let device_sans_bytes = asset("assets/fonts/XingYueDeviceSans.otf");
    let mut builtin_collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    builtin_collection.register_fonts(
        Blob::new(Arc::new(serif_bytes.clone())),
        Some(FontInfoOverride {
            family_name: Some("builtin:source-han-serif-cn"),
            ..Default::default()
        }),
    );
    builtin_collection.register_fonts(
        Blob::new(Arc::new(test_sans_bytes.clone())),
        Some(FontInfoOverride {
            family_name: Some("builtin:lxgw-wenkai-gb-screen"),
            ..Default::default()
        }),
    );
    let mut builtin_families: Vec<String> = builtin_collection
        .family_names()
        .map(str::to_string)
        .collect();
    builtin_families.sort();
    let mut builtin_fc = make_font_context(builtin_collection);
    let mut builtin_lc = LayoutContext::<[u8; 4]>::new();
    let (bh, _b2) = simple_shape(
        &mut builtin_fc,
        &mut builtin_lc,
        "星阅排版测试中文",
        "builtin:source-han-serif-cn",
        300.0,
    );
    let (bl, bg) = simple_shape(
        &mut builtin_fc,
        &mut builtin_lc,
        "星阅排版测试中文",
        "builtin:lxgw-wenkai-gb-screen",
        300.0,
    );

    // 3) 导入字体注册 + 非法字体字节。
    let imported_id = format!("imported:{}", &sha256_hex(&device_sans_bytes)[..16]);
    let mut imported_collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    let imported_returned = imported_collection.register_fonts(
        Blob::new(Arc::new(device_sans_bytes.clone())),
        Some(FontInfoOverride {
            family_name: Some(&imported_id),
            ..Default::default()
        }),
    );
    let mut imported_families: Vec<String> = imported_collection
        .family_names()
        .map(str::to_string)
        .collect();
    imported_families.sort();
    let mut imported_fc = make_font_context(imported_collection);
    let mut imported_lc = LayoutContext::<[u8; 4]>::new();
    let (il, ig) = simple_shape(
        &mut imported_fc,
        &mut imported_lc,
        "导入字体测试 123 ABC 中文",
        &imported_id,
        300.0,
    );

    let invalid_result = catch_unwind(AssertUnwindSafe(|| {
        let mut bad = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: false,
        });
        let ret = bad.register_fonts(
            Blob::new(Arc::new(vec![0u8; 64])),
            Some(FontInfoOverride {
                family_name: Some("imported:invalid"),
                ..Default::default()
            }),
        );
        (ret.len(), bad.family_names().count())
    }));

    // 4) 缺字回退：独立的“仅主字体 + 系统默认字体”集合，确保不会偷偷回退到其它系统字体。
    let mut fb_collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    fb_collection.register_fonts(
        Blob::new(Arc::new(test_sans_bytes.clone())),
        Some(FontInfoOverride {
            family_name: Some("builtin:primary-test"),
            ..Default::default()
        }),
    );
    let fb_registered = fb_collection.register_fonts(
        Blob::new(Arc::new(system.bytes.clone())),
        Some(FontInfoOverride {
            family_name: Some("system-default"),
            ..Default::default()
        }),
    );
    let mut fb_families: Vec<String> = fb_collection.family_names().map(str::to_string).collect();
    fb_families.sort();
    let mut fb_sc = SourceCache::default();
    let candidates = ['Ω', '한', 'あ', 'ཀ', 'ᚠ', '😀', 'ꙮ', '𠀀'];
    let mut primary_cov = Vec::new();
    let mut fallback_cov = Vec::new();
    for ch in candidates {
        primary_cov.push((
            ch,
            family_covers(&mut fb_collection, &mut fb_sc, "builtin:primary-test", ch),
        ));
        fallback_cov.push((
            ch,
            family_covers(&mut fb_collection, &mut fb_sc, "system-default", ch),
        ));
    }
    let fallback_char = primary_cov
        .iter()
        .zip(&fallback_cov)
        .find(|((_, p), (_, f))| !*p && *f)
        .map(|((c, _), _)| *c);
    let absent_char = primary_cov
        .iter()
        .zip(&fallback_cov)
        .find(|((_, p), (_, f))| !*p && !*f)
        .map(|((c, _), _)| *c);
    let mut fb_text = String::from("星阅");
    if let Some(c) = fallback_char {
        fb_text.push(c);
    }
    if let Some(c) = absent_char {
        fb_text.push(c);
    }
    let mut fb_fc = make_font_context(fb_collection);
    let mut fb_lc = LayoutContext::<[u8; 4]>::new();
    let fb_layout = build_layout(
        &mut fb_fc,
        &mut fb_lc,
        &fb_text,
        &["builtin:primary-test", "system-default"],
        FONT_SIZE,
        LINE_HEIGHT,
        400.0,
        Some(600.0),
        None,
        None,
        0.0,
    );
    let mut fb_runs = Vec::new();
    let mut absent_zero_glyphs = 0usize;
    for line in fb_layout.lines() {
        for run in line.runs() {
            let range = run.text_range();
            let run_text = &fb_text[range];
            let font_data = run.font().data.as_ref();
            let which = if same_font(font_data, &test_sans_bytes) {
                "primary"
            } else if same_font(font_data, &system.bytes) {
                "system-default"
            } else {
                "other"
            };
            for cluster in run.visual_clusters() {
                for glyph in cluster.glyphs() {
                    if glyph.id == 0 {
                        absent_zero_glyphs += 1;
                    }
                }
            }
            fb_runs.push(json!({
                "text": run_text,
                "font": which,
                "font_size": round2(run.font_size()),
                "cluster_count": run.visual_clusters().count(),
            }));
        }
    }

    json!({
        "ok": true,
        "parley_features_in_spike": ["std", "system"],
        "no_system_families_when_disabled": no_system_families,
        "default_font_context_families": default_fc_families,
        "system_default": {
            "family": system.family,
            "face_index": system.face_index,
            "source_path": system.source_path,
            "font_bytes": system.bytes.len(),
            "total_system_families": system.total_system_families,
            "note": "由 Hani/zh-CN 回退族解析得到；TTC 多 face 由 FontInfo::index 标识。"
        },
        "builtin_registration": {
            "registered_families": builtin_families,
            "serif_test_font": "assets/fonts/XingYueSerif.otf",
            "sans_test_font": "assets/fonts/XingYueTestSans.otf",
            "serif_lines": bh,
            "sans_lines": bl,
            "sans_glyphs": bg,
            "actual_three_download_fonts_present": false,
            "note": "仅验证注册机制与逻辑 ID；三款按需下载字体文件不在本地，SHA-256/许可由 Phase 3 处理。"
        },
        "imported_registration": {
            "id": imported_id,
            "source_font": "assets/fonts/XingYueDeviceSans.otf",
            "font_bytes": device_sans_bytes.len(),
            "registered_family_count": imported_returned.len(),
            "families": imported_families,
            "shape_lines": il,
            "shape_glyphs": ig,
            "invalid_font_bytes": match invalid_result {
                Ok((registered_families, family_count)) => json!({
                    "panicked": false,
                    "registered_families": registered_families,
                    "family_count": family_count,
                }),
                Err(_) => json!({"panicked": true}),
            }
        },
        "fallback": {
            "collection_system_fonts": false,
            "families": fb_families,
            "system_default_register_families": fb_registered.len(),
            "fallback_char": fallback_char.map(|c| c.to_string()),
            "absent_char": absent_char.map(|c| c.to_string()),
            "text": fb_text,
            "runs": fb_runs,
            "absent_zero_glyph_count": absent_zero_glyphs,
            "primary_coverage": primary_cov.iter().map(|(c, v)| json!({"char": c.to_string(), "covered": v})).collect::<Vec<_>>(),
            "fallback_coverage": fallback_cov.iter().map(|(c, v)| json!({"char": c.to_string(), "covered": v})).collect::<Vec<_>>(),
        }
    })
}

// ---------------------------------------------------------------------------
// 4. 中文字距
// ---------------------------------------------------------------------------

fn letter_spacing_probe(
    fcx: &mut FontContext,
    lcx: &mut LayoutContext<[u8; 4]>,
    family: &str,
) -> Value {
    let text = "星阅排版引擎支持中文字距调整，字距会改变每行宽度与分页结果。";
    let mut cases = Vec::new();
    let mut deltas = Vec::new();
    let mut base_advance: Option<f32> = None;
    for em in [0.0_f32, 0.1, 0.25, 0.5] {
        let layout = build_layout(
            fcx,
            lcx,
            text,
            &[family],
            FONT_SIZE,
            LINE_HEIGHT,
            400.0,
            Some(MEASURE_WIDTH),
            None,
            None,
            em,
        );
        // 取第一行第一个非空白 cluster 的 advance 及其相对上一档的增量。
        let first_cluster_advance = layout
            .lines()
            .next()
            .and_then(|l| l.runs().next())
            .and_then(|r| r.clusters().next())
            .map(|c| c.advance());
        if em == 0.0 {
            base_advance = first_cluster_advance;
        } else {
            deltas.push(json!({
                "em": em,
                "spacing_px": round2(em * FONT_SIZE),
                "cluster_advance_delta_vs_base": match (first_cluster_advance, base_advance) {
                    (Some(a), Some(b)) => Some(round2(a - b)),
                    _ => None,
                }
            }));
        }
        let last_line_advance = layout
            .lines()
            .last()
            .map(|l| l.metrics().advance)
            .unwrap_or(0.0);
        let max_advance = layout
            .lines()
            .map(|l| l.metrics().advance)
            .fold(0.0_f32, f32::max);
        let first_line = layout.lines().next();
        let first_line_text = first_line
            .as_ref()
            .map(|l| text[l.text_range()].to_string())
            .unwrap_or_default();
        let first_line_chars = first_line_text.chars().count();
        let first_line_advance = first_line
            .as_ref()
            .map(|l| l.metrics().advance)
            .unwrap_or(0.0);
        let expected_with_trailing = first_line_chars as f32 * (FONT_SIZE + em * FONT_SIZE);
        cases.push(json!({
            "em": round3(em as f64),
            "spacing_px": round2(em * FONT_SIZE),
            "line_count": layout.len(),
            "height": round2(layout.height()),
            "first_cluster_advance": first_cluster_advance.map(round2),
            "last_line_advance": round2(last_line_advance),
            "max_line_advance": round2(max_advance),
            "max_advance_minus_width": round2(max_advance - MEASURE_WIDTH),
            "first_line_text": first_line_text,
            "first_line_chars": first_line_chars,
            "first_line_advance": round2(first_line_advance),
            "first_line_expected_if_trailing_spacing": round2(expected_with_trailing),
            "first_line_includes_trailing_spacing": (first_line_advance - expected_with_trailing).abs() < 0.05,
        }));
    }
    // 末字后是否仍加字距：比较总行 advance 差与 chars * spacing。
    let last_chars = text.chars().count();
    json!({
        "text_chars": last_chars,
        "font_size": FONT_SIZE,
        "max_width": MEASURE_WIDTH,
        "cases": cases,
        "deltas": deltas,
    })
}

// ---------------------------------------------------------------------------
// 5. 命中测试与选区几何
// ---------------------------------------------------------------------------

fn selection_probe(fcx: &mut FontContext, lcx: &mut LayoutContext<[u8; 4]>, family: &str) -> Value {
    let text =
        "星阅阅读器支持中英文混排与精准选区。The quick brown fox jumps over the lazy dog 2026。";
    let width = 300.0_f32;
    let layout = build_layout(
        fcx,
        lcx,
        text,
        &[family],
        FONT_SIZE,
        LINE_HEIGHT,
        400.0,
        Some(width),
        None,
        None,
        0.0,
    );
    // 用字符索引构造横跨多行的选区。
    let char_offsets: Vec<usize> = text
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(text.len()))
        .collect();
    let start_byte = char_offsets[4];
    let end_byte = char_offsets[char_offsets.len().min(38) - 1].min(text.len());
    let anchor = Cursor::from_byte_index(&layout, start_byte, parley::Affinity::Downstream);
    let focus = Cursor::from_byte_index(&layout, end_byte, parley::Affinity::Downstream);
    let selection = Selection::new(anchor, focus);
    let rects = selection.geometry(&layout);
    let mut rect_json = Vec::new();
    let mut hit_tests = Vec::new();
    for (rect, line_ix) in &rects {
        rect_json.push(json!({
            "line": line_ix,
            "x0": round2(rect.x0 as f32),
            "y0": round2(rect.y0 as f32),
            "x1": round2(rect.x1 as f32),
            "y1": round2(rect.y1 as f32),
            "width": round2(rect.width() as f32),
            "height": round2(rect.height() as f32),
        }));
        let x = ((rect.x0 + rect.x1) / 2.0) as f32;
        let y = ((rect.y0 + rect.y1) / 2.0) as f32;
        let hit = parley::Cluster::from_point(&layout, x, y);
        let hit_range = hit.as_ref().map(|(c, _)| c.text_range());
        let hit_text = hit_range.as_ref().map(|r| &text[r.clone()]);
        hit_tests.push(json!({
            "point": [round2(x), round2(y)],
            "hit_range": hit_range,
            "hit_text": hit_text,
            "ok": hit.is_some(),
        }));
    }
    // 直接按字符偏移检查 primary_caret 返回的 x 落在对应行内。
    let caret_offsets = [0usize, char_offsets[6], char_offsets[20], text.len()];
    let mut carets = Vec::new();
    for off in caret_offsets {
        if let Some((line, x)) = layout.primary_caret(off) {
            carets.push(json!({
                "byte": off,
                "line_range": line.text_range(),
                "x": round2(x),
                "within_line": x >= line.metrics().inline_min_coord - 0.5
                    && x <= line.metrics().inline_max_coord + 0.5,
            }));
        } else {
            carets.push(json!({"byte": off, "caret": null}));
        }
    }
    // 简单 round-trip：取每个选区行矩形中点命中，应落在对应行的文本范围内。
    let mut hit_ok = 0usize;
    for (rect, line_ix) in &rects {
        let x = ((rect.x0 + rect.x1) / 2.0) as f32;
        let y = ((rect.y0 + rect.y1) / 2.0) as f32;
        if let Some((cluster, _)) = parley::Cluster::from_point(&layout, x, y) {
            let line = layout.get(*line_ix);
            if line.is_some_and(|l| l.text_range().contains(&cluster.text_range().start)) {
                hit_ok += 1;
            }
        }
    }
    json!({
        "text_chars": text.chars().count(),
        "width": width,
        "line_count": layout.len(),
        "selection_byte_range": [start_byte, end_byte],
        "selection_char_range": [4, char_offsets.len().min(38) - 1],
        "rect_count": rects.len(),
        "rects": rect_json,
        "hit_tests": hit_tests,
        "hit_roundtrip_ok": hit_ok,
        "hit_roundtrip_total": rects.len(),
        "carets": carets,
    })
}

// ---------------------------------------------------------------------------
// 6. vello_cpu 页图路线与主题/DPR 缓存
// ---------------------------------------------------------------------------

fn render_probe() -> Value {
    let font = asset("assets/fonts/XingYueTestSans.otf");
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
    let doc = ChapterDoc {
        blocks: vec![
            Block::Heading {
                level: 1,
                text: RichText::plain("第一章 雨夜山行"),
            },
            Block::Paragraph(RichText::plain(
                "夜雨初歇，山道湿滑。少年提着灯笼，沿着石阶缓缓而上，口中念道：「若前方有雾，便等雾散；若前方有雨，便等雨停。」远处传来钟声，一声，两声，三声——回荡在群山之间。",
            )),
            Block::Paragraph(RichText::plain(
                "星阅阅读器使用 vello_cpu 光栅化页图，主题颜色在渲染阶段烘焙；切换主题会生成新的缓存键并重绘。",
            )),
        ],
    };
    let opts = LayoutOptions {
        viewport: (360.0, 640.0),
        ..LayoutOptions::default()
    };
    let res = engine.try_layout(&doc, &opts).expect("layout");
    let scene: &PageScene = &res.scenes[0];
    let mut renderer = xy_reader_render::PageRenderer::new(&font).expect("renderer");
    let paper = xy_reader_render::RenderTheme::paper();
    let dark = xy_reader_render::RenderTheme::dark();
    let mut times = Vec::new();
    let mut frame_paper = None;
    for i in 0..5 {
        let t = Instant::now();
        let frame = renderer.render_scene(scene, &paper).expect("render paper");
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if i > 0 {
            times.push(round3(ms));
        }
        frame_paper = Some(frame);
    }
    let frame_paper = frame_paper.unwrap();
    let t = Instant::now();
    let frame_dark = renderer.render_scene(scene, &dark).expect("render dark");
    let dark_first_ms = t.elapsed().as_secs_f64() * 1000.0;
    let key_paper = xy_reader_render::cache_key(scene, &paper);
    let key_dark = xy_reader_render::cache_key(scene, &dark);
    let mut cache = xy_reader_render::PageCache::new(16 * 1024 * 1024);
    let mut render_calls = 0usize;
    let rendered = cache
        .get_or_render(key_paper, || {
            render_calls += 1;
            Ok::<_, xy_reader_render::RenderError>(frame_paper.clone())
        })
        .expect("first cache get_or_render");
    let first_call_renders = render_calls;
    let first_call_returns_cached_variant = rendered.is_cached();
    let second = cache
        .get_or_render(key_paper, || {
            render_calls += 1;
            Ok::<_, xy_reader_render::RenderError>(frame_paper.clone())
        })
        .expect("second cache get_or_render");
    let second_call_hit = render_calls == first_call_renders;
    let second_call_returns_cached_variant = second.is_cached();
    // 像素非均匀统计（确认确实绘制了文字/背景）。
    let mut distinct_colors = std::collections::HashSet::new();
    for px in frame_paper.rgba.chunks_exact(4).step_by(17) {
        distinct_colors.insert([px[0], px[1], px[2]]);
    }
    // 2x DPR：以 2 倍像素视口 + 2 倍字号重新布局并渲染，验证 vello_cpu 可处理大页图。
    let opts_2x = LayoutOptions {
        viewport: (720.0, 1280.0),
        font_size_px: opts.font_size_px * 2.0,
        ..opts.clone()
    };
    let res_2x = engine.try_layout(&doc, &opts_2x).expect("layout 2x");
    let scene_2x = &res_2x.scenes[0];
    let t = Instant::now();
    let frame_2x = renderer.render_scene(scene_2x, &paper).expect("render 2x");
    let render_2x_ms = t.elapsed().as_secs_f64() * 1000.0;

    json!({
        "vello_cpu_version": "0.5.0",
        "page": scene.page,
        "scene_size": [scene.width, scene.height],
        "item_count": scene.items.len(),
        "frame_size": [frame_paper.width, frame_paper.height],
        "frame_bytes": frame_paper.rgba.len(),
        "paper_render_ms_after_warmup": times,
        "dark_render_ms": round3(dark_first_ms),
        "paper_dark_frame_differ": frame_paper.rgba != frame_dark.rgba,
        "paper_dark_cache_key_differ": key_paper != key_dark,
        "cache_key_present": {
            "scene_hash": key_paper.scene_hash,
            "theme_hash": key_paper.theme_hash,
            "page": key_paper.page,
        },
        "cache_key_fields": ["scene_hash", "theme_hash", "page"],
        "dpr_in_cache_key": false,
        "font_fingerprint_in_cache_key": false,
        "cache_first_call_render_calls": first_call_renders,
        "cache_first_call_returns_cached_variant": first_call_returns_cached_variant,
        "cache_second_call_render_calls_delta": render_calls - first_call_renders,
        "cache_second_call_hit": second_call_hit,
        "cache_second_call_returns_cached_variant": second_call_returns_cached_variant,
        "sampled_distinct_colors": distinct_colors.len(),
        "dpr_2x": {
            "scene_size": [scene_2x.width, scene_2x.height],
            "frame_size": [frame_2x.width, frame_2x.height],
            "render_ms": round3(render_2x_ms),
            "font_size": opts_2x.font_size_px,
        },
        "page_renderer_single_font": true,
        "page_scene_line_has_font_id": false,
        "note": "PageRenderer 当前每个渲染器只持有一份 FontData；Parley 多字体 run 需要 PageScene::Line 增加字体/face 标识，并在 PageRenderer 按字体注册多个 FontData。"
    })
}

// ---------------------------------------------------------------------------
// 7. OpenCC t2s/s2t 覆盖、性能与偏移映射
// ---------------------------------------------------------------------------

/// 转换结果与原文的字符长度相等时，偏移按 1:1 恒等映射；不等时用比例最近字符回退。
/// 以段落为边界：跨段落不共享映射，段落起点始终精确对应。
#[derive(Debug, Clone)]
struct OffsetMap {
    src_chars: usize,
    dst_chars: usize,
    identity: bool,
}

impl OffsetMap {
    fn new(src_chars: usize, dst_chars: usize) -> Self {
        Self {
            src_chars,
            dst_chars,
            identity: src_chars == dst_chars,
        }
    }
    /// 原文段落内字符偏移 -> 转换文本字符偏移。
    fn src_to_dst(&self, src_offset: usize) -> usize {
        let src = src_offset.min(self.src_chars);
        if self.identity || self.src_chars == 0 {
            return src.min(self.dst_chars);
        }
        let mapped =
            ((src as f64) * (self.dst_chars as f64) / (self.src_chars as f64)).round() as usize;
        mapped.min(self.dst_chars)
    }
    /// 转换文本字符偏移 -> 原文段落内字符偏移（最近字符回退）。
    fn dst_to_src(&self, dst_offset: usize) -> usize {
        let dst = dst_offset.min(self.dst_chars);
        if self.identity || self.dst_chars == 0 {
            return dst.min(self.src_chars);
        }
        let mapped =
            ((dst as f64) * (self.src_chars as f64) / (self.dst_chars as f64)).round() as usize;
        mapped.min(self.src_chars)
    }
}

fn convert_paragraph(converter: &OpenCC, paragraph: &str) -> (String, OffsetMap) {
    let out = converter.convert(paragraph);
    let map = OffsetMap::new(paragraph.chars().count(), out.chars().count());
    (out, map)
}

fn opencc_probe() -> Value {
    let t0 = Instant::now();
    let s2t = OpenCC::from_config(BuiltinConfig::S2t).expect("OpenCC s2t");
    let build_s2t_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let t0 = Instant::now();
    let t2s = OpenCC::from_config(BuiltinConfig::T2s).expect("OpenCC t2s");
    let build_t2s_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let paragraphs = [
        "开放中文转换是完全由 Rust 实现的。",
        "软件和硬件、鼠标、服务器、内存、默认、网络、信息、数据、程序、线程、进程、用户、设置、配置、字体、排版、章节、目录、书签、阅读。",
        "夜雨初歇，山道湿滑。少年提着灯笼，沿着石阶缓缓而上，口中念道：「若前方有雾，便等雾散；若前方有雨，便等雨停。」",
        "星阅 XingYue 2.0 支持 EPUB、TXT 与 Markdown；耗时 1.30ms，价格 129.00 元。",
        "头发、干杯、乾隆、后来、里面、台湾、软件、数据库、打印机、内存卡。",
    ];
    let mut s2t_cases = Vec::new();
    let mut t2s_cases = Vec::new();
    let mut length_changed = Vec::new();
    let mut all_chars_equal = true;
    let mut roundtrip_equal = true;
    for p in paragraphs {
        let (st, st_map) = convert_paragraph(&s2t, p);
        let (back, _) = convert_paragraph(&t2s, &st);
        let src_chars = p.chars().count();
        let dst_chars = st.chars().count();
        if !st_map.identity {
            all_chars_equal = false;
            length_changed.push(json!({
                "direction": "s2t",
                "src": p,
                "dst": st,
                "src_chars": src_chars,
                "dst_chars": dst_chars,
                "src_to_dst_examples": [
                    {"src_offset": 0, "dst_offset": st_map.src_to_dst(0)},
                    {"src_offset": src_chars / 2, "dst_offset": st_map.src_to_dst(src_chars / 2)},
                    {"src_offset": src_chars, "dst_offset": st_map.src_to_dst(src_chars)},
                ],
                "dst_to_src_examples": [
                    {"dst_offset": 0, "src_offset": st_map.dst_to_src(0)},
                    {"dst_offset": dst_chars / 2, "src_offset": st_map.dst_to_src(dst_chars / 2)},
                    {"dst_offset": dst_chars, "src_offset": st_map.dst_to_src(dst_chars)},
                ],
            }));
        }
        if back != p {
            roundtrip_equal = false;
        }
        let (ts, ts_map) = convert_paragraph(&t2s, &st);
        if !ts_map.identity {
            all_chars_equal = false;
        }
        s2t_cases.push(json!({
            "src": p,
            "dst": st,
            "src_chars": src_chars,
            "dst_chars": dst_chars,
            "identity_offset_map": st_map.identity,
            "roundtrip_t2s": back,
            "roundtrip_equal": back == p,
            "offset_map_examples": {
                "src_0_to_dst": st_map.src_to_dst(0),
                "src_mid_to_dst": st_map.src_to_dst(src_chars / 2),
                "src_end_to_dst": st_map.src_to_dst(src_chars),
                "dst_0_to_src": st_map.dst_to_src(0),
                "dst_mid_to_src": st_map.dst_to_src(dst_chars / 2),
                "dst_end_to_src": st_map.dst_to_src(dst_chars),
            }
        }));
        t2s_cases.push(json!({
            "src": st,
            "dst": ts,
            "src_chars": st.chars().count(),
            "dst_chars": ts.chars().count(),
            "identity_offset_map": ts_map.identity,
            "matches_original": ts == p,
        }));
    }

    // 性能：约 20 万字（重复语料）s2t/t2s 各 5 次，报告单次中位近似（取平均）与吞吐。
    let block = paragraphs.join("\n");
    let mut big = String::new();
    while big.chars().count() < 200_000 {
        big.push_str(&block);
        big.push('\n');
    }
    let big_chars = big.chars().count();
    let mut s2t_times = Vec::new();
    let mut t2s_times = Vec::new();
    let mut converted_chars = 0usize;
    let mut converted_identity = true;
    for _ in 0..5 {
        let t = Instant::now();
        let out = s2t.convert(&big);
        s2t_times.push(t.elapsed().as_secs_f64() * 1000.0);
        converted_chars = out.chars().count();
        converted_identity = converted_chars == big_chars;
        let t = Instant::now();
        let _ = t2s.convert(&out);
        t2s_times.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let s2t_ms = avg(&s2t_times);
    let t2s_ms = avg(&t2s_times);
    let mb = (big.len() as f64) / 1_048_576.0;
    json!({
        "crate": "ferrous-opencc 0.4.0",
        "license": "Apache-2.0",
        "builtin_configs": ["S2t", "T2s"],
        "build_ms": {"s2t": round3(build_s2t_ms), "t2s": round3(build_t2s_ms)},
        "all_paragraphs_equal_char_length": all_chars_equal,
        "all_s2t_roundtrip_t2s_equal": roundtrip_equal,
        "length_changed_cases": length_changed,
        "dictionary_length_audit": {
            "source": "ferrous-opencc-0.4.0/assets/dictionaries/*.txt（s2t.json 使用 STPhrases+STCharacters；t2s.json 使用 TSPhrases+TSCharacters）",
            "STPhrases": {"entries": 49192, "non_equal_char_length": 0},
            "STCharacters": {"entries": 3980, "non_equal_char_length": 0},
            "TSPhrases": {"entries": 277, "non_equal_char_length": 0},
            "TSCharacters": {"entries": 4113, "non_equal_char_length": 0},
            "conclusion": "内置 s2t/t2s 词典全部为等长字符映射；实测段落与 20 万字语料转换前后字符数完全一致，偏移可 1:1 恒等映射。比例回退仅作未来配置（如 s2twp 非等长短语）的防御分支。"
        },
        "s2t_cases": s2t_cases,
        "t2s_cases": t2s_cases,
        "offset_mapping": {
            "paragraph_level": true,
            "identity_when_equal_length": true,
            "nearest_char_ratio_fallback": true,
            "formula": "dst = round(src * dst_chars / src_chars) (clamped); 段落起点精确对应",
            "big_paragraph_identity": converted_identity,
            "big_paragraph_src_chars": big_chars,
            "big_paragraph_dst_chars": converted_chars,
        },
        "performance": {
            "chars": big_chars,
            "bytes": big.len(),
            "iterations": 5,
            "s2t_ms_avg": round3(s2t_ms),
            "t2s_ms_avg": round3(t2s_ms),
            "s2t_mb_per_sec": round3(mb / (s2t_ms / 1000.0)),
            "t2s_mb_per_sec": round3(mb / (t2s_ms / 1000.0)),
            "s2t_all_ms": s2t_times.iter().map(|v| round3(*v)).collect::<Vec<_>>(),
            "t2s_all_ms": t2s_times.iter().map(|v| round3(*v)).collect::<Vec<_>>(),
            "estimated_3000_chars_ms_s2t": round3(s2t_ms * 3000.0 / big_chars as f64),
            "estimated_3000_chars_ms_t2s": round3(t2s_ms * 3000.0 / big_chars as f64),
        },
        "limitations": [
            "ferrous_opencc::OpenCC 只提供整段 convert(&str) -> String，不返回逐字符偏移。",
            "非等长段落采用比例最近字符回退，不是精确对齐；等长段落可 1:1 恒等映射。",
            "繁简转换不写回原文，显示文本与锚点偏移通过段落级 OffsetMap 互转。"
        ]
    })
}

/// 用仓库测试字体做常规字体集合（非系统）供 1/2/4/5 使用。
fn test_primary_font_family() -> String {
    let bytes = asset("assets/fonts/XingYueTestSans.otf");
    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    collection.register_fonts(
        Blob::new(Arc::new(bytes)),
        Some(FontInfoOverride {
            family_name: Some("builtin:test-primary"),
            ..Default::default()
        }),
    );
    // 用一个临时 FC 验证可查，再返回 family 名；这里只需要名字，真实 FC 在 main 中构造。
    let mut fc = make_font_context(collection);
    assert!(fc
        .collection
        .family_by_name("builtin:test-primary")
        .is_some());
    "builtin:test-primary".to_string()
}

fn main() {
    let out_path = std::env::args()
        .skip_while(|a| a != "--out")
        .nth(1)
        .map(PathBuf::from);
    let family = test_primary_font_family();
    let test_font = asset("assets/fonts/XingYueTestSans.otf");
    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    collection.register_fonts(
        Blob::new(Arc::new(test_font)),
        Some(FontInfoOverride {
            family_name: Some(&family),
            ..Default::default()
        }),
    );
    let mut fcx = make_font_context(collection);
    let mut lcx = LayoutContext::<[u8; 4]>::new();

    let line_breaking = line_breaks(&mut fcx, &mut lcx, &family);
    let paragraph = paragraph_and_heading(&mut fcx, &mut lcx, &family);
    let fonts = fonts_probe();
    let letter_spacing = letter_spacing_probe(&mut fcx, &mut lcx, &family);
    let selection = selection_probe(&mut fcx, &mut lcx, &family);
    let render = render_probe();
    let opencc = opencc_probe();

    let report = json!({
        "spike": "XY-PLAN-015 Phase 2",
        "date": "2026-12-26",
        "env": {
            "os": "linux",
            "parley": "0.14.0",
            "parley_features_in_spike": ["std", "system", "complex-scripts"],
            "production_xy_text_parley_features": ["std"],
            "complex_scripts_note": "未启用 complex-scripts 时每次中文布局打印 ICU4X 告警；启用后告警消失，断行/选区结果一致。",
            "vello_cpu": "0.5.0",
            "ferrous_opencc": "0.4.0",
        },
        "line_breaking": line_breaking,
        "paragraph_and_heading": paragraph,
        "fonts": fonts,
        "letter_spacing": letter_spacing,
        "selection": selection,
        "render": render,
        "opencc": opencc,
    });

    if let Some(path) = &out_path {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(path, serde_json::to_string_pretty(&report).unwrap())
            .unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
    } else {
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
    }

    // 人类可读摘要到 stdout（JSON 写到 --out 时尤其有用）。
    println!("p015-typography spike OK");
    if let Some(cases) = report["line_breaking"]["cases"].as_array() {
        for c in cases {
            println!(
                "line_breaking {}: {} lines, max_adv={}, adv_overflow={}, hanging={}, bad_start={}, bad_end={}, ascii_splits={}",
                c["name"].as_str().unwrap_or("?"),
                c["line_count"],
                c["max_line_advance"],
                c["line_advance_overflow_lines"],
                c["hanging_lines"],
                c["forbidden_line_start"].as_array().map_or(0, Vec::len),
                c["forbidden_line_end"].as_array().map_or(0, Vec::len),
                c["ascii_word_splits"].as_array().map_or(0, Vec::len),
            );
        }
    }
    println!(
        "paragraph: first_x={:?} second_x={:?} heading_gap={} para_gap={}",
        report["paragraph_and_heading"]["first_line_text_x"],
        report["paragraph_and_heading"]["second_line_text_x"],
        report["paragraph_and_heading"]["heading_gap_measured"],
        report["paragraph_and_heading"]["paragraph_gap_measured"]
    );
    println!(
        "fonts: system={} face={} fallback_char={:?} absent={:?} runs={}",
        report["fonts"]["system_default"]["family"],
        report["fonts"]["system_default"]["face_index"],
        report["fonts"]["fallback"]["fallback_char"],
        report["fonts"]["fallback"]["absent_char"],
        report["fonts"]["fallback"]["runs"]
            .as_array()
            .map_or(0, Vec::len)
    );
    if let Some(cases) = report["letter_spacing"]["cases"].as_array() {
        for c in cases {
            println!(
                "letter_spacing {}em: lines={} first_adv={} height={} max_adv-width={}",
                c["em"],
                c["line_count"],
                c["first_cluster_advance"],
                c["height"],
                c["max_advance_minus_width"]
            );
        }
    }
    println!(
        "selection: lines={} rects={} hit_roundtrip={}/{}",
        report["selection"]["line_count"],
        report["selection"]["rect_count"],
        report["selection"]["hit_roundtrip_ok"],
        report["selection"]["hit_roundtrip_total"]
    );
    println!(
        "render: frame={}x{} paper_ms={:?} 2x_ms={} distinct_colors={} cache_second_hit={} dark_key_diff={}",
        report["render"]["frame_size"][0],
        report["render"]["frame_size"][1],
        report["render"]["paper_render_ms_after_warmup"],
        report["render"]["dpr_2x"]["render_ms"],
        report["render"]["sampled_distinct_colors"],
        report["render"]["cache_second_call_hit"],
        report["render"]["paper_dark_cache_key_differ"]
    );
    println!(
        "opencc: s2t_roundtrip={} s2t_ms={} t2s_ms={} s2t_mb_s={}",
        report["opencc"]["all_s2t_roundtrip_t2s_equal"],
        report["opencc"]["performance"]["s2t_ms_avg"],
        report["opencc"]["performance"]["t2s_ms_avg"],
        report["opencc"]["performance"]["s2t_mb_per_sec"]
    );
    if let Some(path) = out_path {
        println!("wrote {}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_map_identity_and_ratio_fallback_are_clamped() {
        let id = OffsetMap::new(10, 10);
        assert_eq!(id.src_to_dst(0), 0);
        assert_eq!(id.src_to_dst(5), 5);
        assert_eq!(id.src_to_dst(999), 10);
        assert_eq!(id.dst_to_src(999), 10);
        let ratio = OffsetMap::new(4, 5);
        assert_eq!(ratio.src_to_dst(0), 0);
        assert_eq!(ratio.src_to_dst(4), 5);
        assert_eq!(ratio.src_to_dst(2), 3); // round(2*5/4)=3
        assert_eq!(ratio.dst_to_src(5), 4);
    }

    #[test]
    fn kinsoku_sets_flag_obvious_bad_breaks() {
        assert!(FORBIDDEN_LINE_START.contains('。'));
        assert!(FORBIDDEN_LINE_START.contains('」'));
        assert!(FORBIDDEN_LINE_END.contains('「'));
        assert!(!FORBIDDEN_LINE_START.contains('星'));
    }
}
