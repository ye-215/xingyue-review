//! Phase 4 Parley 测试共用夹具。
#![allow(dead_code)]

use xy_reader_text::*;

const SANS: &[u8] = include_bytes!("../../../../assets/fonts/XingYueTestSans.otf");

pub fn font_bytes() -> Vec<u8> {
    SANS.to_vec()
}

pub fn face(family: &str) -> FontFace {
    FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        family,
        FontSource::System,
        SANS.to_vec(),
        0,
    )
    .unwrap()
}

pub fn stack() -> FontStack {
    FontStack::system_default_only(face("")).unwrap()
}

pub fn engine() -> ParleyLayoutEngine {
    ParleyLayoutEngine::new(stack()).unwrap()
}

pub fn engine_with_family(family: &str) -> ParleyLayoutEngine {
    ParleyLayoutEngine::new(FontStack::system_default_only(face(family)).unwrap()).unwrap()
}

pub fn layout(e: &mut ParleyLayoutEngine, doc: &ChapterDoc, opts: &LayoutOptions) -> LayoutResult {
    e.try_layout(doc, opts).unwrap()
}

pub fn long_cn(n: usize) -> String {
    "星阅排版引擎需要正确处理中文断行避头尾标点挤压两端对齐与分页锚点映射这是一段用于黄金用例的测试文本"
        .chars()
        .cycle()
        .take(n)
        .collect()
}

pub fn anchors_opts() -> LayoutOptions {
    LayoutOptions {
        viewport: (600.0, 800.0),
        margins: EdgeInsets::all(50.0),
        font_size_px: 32.0,
        line_height: 1.5,
        paragraph_spacing_em: 1.0,
        first_line_indent_em: 2.0,
        alignment: TextAlign::Left,
        ..LayoutOptions::default()
    }
}

pub fn located_lines(res: &LayoutResult) -> Vec<(usize, LineLocation)> {
    let mut out = Vec::new();
    for scene in &res.scenes {
        for item in &scene.items {
            if let PageItem::Line(l) = item {
                out.push((
                    scene.page,
                    LineLocation {
                        page: scene.page,
                        block_idx: l.block_idx,
                        line_idx: l.line_idx,
                        start_char: l.start_char,
                        end_char: l.end_char,
                        x: l.x,
                        y: l.y,
                        width: l.width,
                        height: l.height,
                        baseline: l.baseline,
                    },
                ));
            }
        }
    }
    out
}

pub fn opts() -> LayoutOptions {
    LayoutOptions {
        viewport: (600.0, 900.0),
        margins: EdgeInsets::all(40.0),
        font_family: SYSTEM_DEFAULT_FONT_ID.to_string(),
        font_size_px: 24.0,
        line_height: 1.5,
        paragraph_spacing_em: 0.8,
        first_line_indent_em: 2.0,
        alignment: TextAlign::Left,
        heading_gap_em: 1.5,
        ..LayoutOptions::default()
    }
}

pub fn doc(paragraphs: &[&str]) -> ChapterDoc {
    ChapterDoc {
        blocks: paragraphs
            .iter()
            .map(|text| Block::Paragraph(RichText::plain(*text)))
            .collect(),
    }
}

pub fn lines(res: &LayoutResult) -> Vec<&TextLine> {
    res.scenes
        .iter()
        .flat_map(|scene| scene.items.iter())
        .filter_map(|item| match item {
            PageItem::Line(line) => Some(line),
            _ => None,
        })
        .collect()
}

pub fn content_left(o: &LayoutOptions) -> f32 {
    o.margins.left
}
