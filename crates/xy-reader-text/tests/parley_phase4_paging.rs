//! XY-PLAN-015 Phase 4：P1–P8 分页回归（首段跨页、孤行控制、图片/分隔线整块挪页）。

use xy_reader_text::*;

mod parley_support;
use parley_support::*;

#[test]
fn first_paragraph_spans_pages_under_title() {
    let mut o = opts();
    o.viewport = (320.0, 340.0);
    o.margins = EdgeInsets::all(20.0);
    o.font_size_px = 20.0;
    let title = "第3章 长段落";
    let body = "星阅排版主链路需要验证首段跨页后标题仍只在第一页出现并且正文连续不断字。".repeat(4);
    let d = doc(&[body.as_str()]);
    let res = engine().try_layout_with_title(&d, &o, title).unwrap();
    assert!(res.page_count() >= 2);
    let page0_has_title = res.scenes[0]
        .items
        .iter()
        .any(|i| matches!(i, PageItem::Line(l) if l.synthetic));
    let page0_body = res.scenes[0]
        .items
        .iter()
        .any(|i| matches!(i, PageItem::Line(l) if !l.synthetic));
    assert!(page0_has_title && page0_body);
    for scene in res.scenes.iter().skip(1) {
        assert!(!scene
            .items
            .iter()
            .any(|i| matches!(i, PageItem::Line(l) if l.synthetic)));
    }
    let joined: String = lines(&res)
        .into_iter()
        .filter(|l| !l.synthetic)
        .map(|l| l.text.as_str())
        .collect();
    assert_eq!(joined, body);
}

#[test]
fn widow_control_moves_paragraph_and_can_be_disabled() {
    let mut measure = opts();
    measure.viewport = (320.0, 900.0);
    measure.margins = EdgeInsets::all(20.0);
    measure.font_size_px = 20.0;
    measure.first_line_indent_em = 0.0;
    let text =
        "段末孤行控制需要验证整段挪页行为星阅排版主链路保持分页规则稳定这是第二段正文".repeat(2);
    let second_lines = lines(
        &engine()
            .try_layout(&doc(&[text.as_str()]), &measure)
            .unwrap(),
    )
    .len();
    assert!(second_lines >= 2);
    let mut o = measure.clone();
    o.viewport = (
        320.0,
        40.0 + 30.0 + 16.0 + (second_lines as f32 - 1.0) * 30.0,
    );
    let d = doc(&["首段一行", text.as_str()]);
    let guarded = engine().try_layout(&d, &o).unwrap();
    assert_eq!(guarded.page_count(), 2);
    let page0_lines = guarded.scenes[0]
        .items
        .iter()
        .filter(|i| matches!(i, PageItem::Line(_)))
        .count();
    assert_eq!(
        page0_lines, 1,
        "whole second paragraph should move to page 2"
    );
    let mut off = o.clone();
    off.widow_control = false;
    let unguarded = engine().try_layout(&d, &off).unwrap();
    let unguarded_page0 = unguarded.scenes[0]
        .items
        .iter()
        .filter(|i| matches!(i, PageItem::Line(_)))
        .count();
    assert_eq!(
        unguarded_page0, second_lines,
        "only last line should remain on page 1"
    );
    assert_eq!(unguarded.page_count(), 2);
}

#[test]
fn image_and_divider_blocks_move_without_splitting() {
    let mut o = opts();
    o.viewport = (300.0, 186.0);
    o.margins = EdgeInsets::all(20.0); // content_h = 146
    o.font_size_px = 20.0;
    o.first_line_indent_em = 0.0;
    let d = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain("一行正文")),
            Block::Image {
                id: "img-1".into(),
                width_ratio: 0.5,
                height_over_width: 1.0,
            },
            Block::Divider,
        ],
    };
    let res = engine().try_layout(&d, &o).unwrap();
    let image_pages: Vec<usize> = res
        .scenes
        .iter()
        .filter(|s| s.items.iter().any(|i| matches!(i, PageItem::Image(_))))
        .map(|s| s.page)
        .collect();
    assert_eq!(image_pages.len(), 1);
    let page = &res.scenes[image_pages[0]];
    assert_eq!(
        page.items.len(),
        1,
        "image should not split or share tight page"
    );
    assert!(matches!(page.items[0], PageItem::Image(ref im) if (im.height - 130.0).abs() < 0.01));
    let divider = res
        .scenes
        .iter()
        .find_map(|s| {
            s.items.iter().find_map(|i| match i {
                PageItem::Divider(d) => Some((s.page, d.clone())),
                _ => None,
            })
        })
        .unwrap();
    assert_ne!(divider.0, image_pages[0]);
    assert!((divider.1.y - (20.0 + 12.0)).abs() < 0.05);
}

#[test]
fn oversized_image_scales_into_content_area() {
    let mut o = opts();
    o.viewport = (300.0, 200.0);
    o.margins = EdgeInsets::all(20.0); // content 260 x 160
    let d = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain("一行正文")),
            Block::Image {
                id: "tall".into(),
                width_ratio: 1.0,
                height_over_width: 2.0,
            },
        ],
    };
    let res = engine().try_layout(&d, &o).unwrap();
    let (page, img) = res
        .scenes
        .iter()
        .find_map(|s| {
            s.items.iter().find_map(|i| match i {
                PageItem::Image(im) => Some((s.page, im)),
                _ => None,
            })
        })
        .expect("图片块应存在");
    assert_eq!(page, 1, "超高图应整块挪到第二页");
    assert!((img.height - 160.0).abs() < 0.01);
    assert!((img.width - 80.0).abs() < 0.01);
    assert!((img.x - 110.0).abs() < 0.01);
    assert!((img.y - 20.0).abs() < 0.01);
    assert!(img.y + img.height <= 20.0 + 160.0 + 0.01);
}
