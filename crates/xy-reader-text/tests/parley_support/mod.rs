//! Phase 4 Parley 测试共用夹具。
#![allow(dead_code)]

use xy_reader_text::*;

const SANS: &[u8] = include_bytes!("../../../../assets/fonts/XingYueTestSans.otf");

pub fn stack() -> FontStack {
    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        SANS.to_vec(),
        0,
    )
    .unwrap();
    FontStack::system_default_only(face).unwrap()
}

pub fn engine() -> ParleyLayoutEngine {
    ParleyLayoutEngine::new(stack()).unwrap()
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
