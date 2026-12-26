//! T16：锚点章节级 char_offset 映射、跨字号恢复与公共 API（LayoutOptions/字体/一次性布局）。

use xy_reader_text::*;

const FONT: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");

fn long_cn(n: usize) -> String {
    "星阅排版引擎需要正确处理中文断行避头尾标点挤压两端对齐与分页锚点映射这是一段用于黄金用例的测试文本"
        .chars()
        .cycle()
        .take(n)
        .collect()
}

fn opts_small() -> LayoutOptions {
    LayoutOptions {
        viewport: (600.0, 800.0),
        margins: EdgeInsets {
            top: 50.0,
            right: 50.0,
            bottom: 50.0,
            left: 50.0,
        },
        font_size_px: 32.0,
        line_height: 1.5,
        paragraph_spacing_em: 1.0,
        first_line_indent_em: 2.0,
        alignment: TextAlign::Left,
        ..LayoutOptions::default()
    }
}

fn all_lines(res: &LayoutResult) -> Vec<(usize, LineLocation)> {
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

fn mixed_doc() -> ChapterDoc {
    ChapterDoc {
        blocks: vec![
            Block::Heading {
                level: 1,
                text: RichText::plain("第一章 锚点与恢复"),
            },
            Block::Paragraph(RichText::plain(long_cn(130))),
            Block::Paragraph(RichText::plain("第二段短文本。")),
            Block::Image {
                id: "img-1".into(),
                width_ratio: 0.6,
                height_over_width: 0.5,
            },
            Block::Paragraph(RichText::plain(long_cn(90))),
            Block::Divider,
            Block::Paragraph(RichText::plain("最后一段。")),
        ],
    }
}

#[test]
fn chapter_anchor_roundtrip_covers_all_offsets() {
    let doc = mixed_doc();
    let plain = doc.plain_text();
    let total = doc.char_len();
    assert_eq!(total, plain.chars().count());
    assert_eq!(total, doc.blocks.iter().map(Block::char_len).sum::<usize>());
    // 非文本块不贡献定位字符。
    assert_eq!(doc.blocks[3].char_len(), 0);
    assert_eq!(doc.blocks[5].char_len(), 0);

    for off in 0..=total {
        let anchor = doc.anchor_for_char_offset(off);
        let back = doc
            .char_offset_for_anchor(anchor)
            .unwrap_or_else(|| panic!("offset {off} → anchor {anchor:?} 无法回映"));
        assert_eq!(back, off, "offset {off} 往返不一致 (anchor={anchor:?})");
        if off < total {
            let block_text = doc.blocks[anchor.block_idx]
                .text()
                .expect("非章末锚点应落在文本块");
            assert!(
                anchor.char_offset < block_text.char_len(),
                "offset {off} 的块内偏移越界"
            );
            assert_eq!(
                block_text.text().chars().nth(anchor.char_offset),
                plain.chars().nth(off),
                "offset {off} 映射到不同字符"
            );
        }
    }

    // 边界：块起点归属下一个文本块；章末归属最后一个文本块的块末偏移。
    assert_eq!(doc.anchor_for_char_offset(0), Anchor::new(0, 0));
    let block0_len = doc.blocks[0].char_len();
    assert_eq!(
        doc.anchor_for_char_offset(block0_len),
        Anchor::new(1, 0),
        "文本块边界应映射到下一个文本块起点"
    );
    let last_text_idx = doc.blocks.iter().rposition(|b| b.char_len() > 0).unwrap();
    assert_eq!(
        doc.anchor_for_char_offset(total),
        Anchor::new(last_text_idx, doc.blocks[last_text_idx].char_len())
    );
    assert_eq!(
        doc.char_offset_for_anchor(Anchor::new(1, usize::MAX)),
        Some(doc.blocks[0].char_len() + doc.blocks[1].char_len())
    );
    assert_eq!(doc.char_offset_for_anchor(Anchor::new(99, 0)), None);
}

#[test]
fn locate_char_offset_hits_expected_line_and_page_for_line_starts_and_interior() {
    let mut engine = LayoutEngine::new(FONT).unwrap();
    let opts = opts_small();
    let doc = mixed_doc();
    let res = engine.try_layout(&doc, &opts).unwrap();
    assert!(res.page_count() >= 2);

    let lines = all_lines(&res);
    assert!(!lines.is_empty());
    for (page, line) in &lines {
        let line_off = doc
            .char_offset_for_anchor(Anchor::new(line.block_idx, line.start_char))
            .unwrap();
        let mut probes = vec![line_off];
        assert!(line.end_char > line.start_char, "空文本行不应出现在场景中");
        let mid = line.start_char + (line.end_char - line.start_char) / 2;
        let last = line.end_char - 1;
        for local in [mid, last] {
            probes.push(
                doc.char_offset_for_anchor(Anchor::new(line.block_idx, local))
                    .unwrap(),
            );
        }
        for off in probes {
            let loc = res
                .locate_char_offset(&doc, off)
                .unwrap_or_else(|| panic!("offset {off} 定位失败"));
            assert_eq!(loc.chapter_char_offset, off);
            assert_eq!(loc.page, *page, "offset {off} 页码不符");
            let located = loc.line.as_ref().expect("文本偏移应有行定位");
            assert_eq!(located.page, *page);
            assert_eq!(located.block_idx, line.block_idx);
            assert_eq!(located.line_idx, line.line_idx);
            assert!(
                located.start_char <= loc.anchor.char_offset
                    && loc.anchor.char_offset < located.end_char,
                "offset {off} 未落在定位行的字符区间内: anchor={:?} line={:?}",
                loc.anchor,
                located
            );
        }
    }
}

#[test]
fn locate_anchor_normalizes_block_end_chapter_end_and_empty_docs() {
    let mut engine = LayoutEngine::new(FONT).unwrap();
    let opts = opts_small();
    let doc = mixed_doc();
    let res = engine.try_layout(&doc, &opts).unwrap();
    let block0_len = doc.blocks[0].char_len();
    let block0_last_anchor = Anchor::new(0, block0_len - 1);
    let expected_page = res.page_for_anchor(block0_last_anchor).unwrap();
    let loc = res.locate_anchor(&doc, Anchor::new(0, block0_len)).unwrap();
    assert_eq!(loc.page, expected_page, "非末块块末应按块内最后字符定位");
    let line = loc.line.as_ref().unwrap();
    assert_eq!(line.block_idx, 0);
    assert_eq!(line.end_char, block0_len);
    assert_eq!(
        loc.chapter_char_offset,
        doc.char_offset_for_anchor(Anchor::new(0, block0_len))
            .unwrap()
    );

    // 块内偏移超长会被夹到块末，不会 panic。
    let huge = res.locate_anchor(&doc, Anchor::new(1, usize::MAX)).unwrap();
    assert_eq!(huge.anchor, Anchor::new(1, doc.blocks[1].char_len()));

    // 章末：落到最后一页，并保留章末 chapter_char_offset。
    let total = doc.char_len();
    let end = res.locate_char_offset(&doc, total).unwrap();
    assert_eq!(end.chapter_char_offset, total);
    assert_eq!(end.page, res.pages.last().unwrap().page);
    assert_eq!(end.anchor, doc.anchor_for_char_offset(total));
    let end2 = res.locate_char_offset(&doc, total + 999).unwrap();
    assert_eq!(end2, end, "超过章末的偏移应夹到章末");

    // 空文档仍有一页，定位 0 不崩溃。
    let empty = ChapterDoc::default();
    let er = engine.try_layout(&empty, &opts).unwrap();
    assert_eq!(er.page_count(), 1);
    let eloc = er.locate_char_offset(&empty, 0).unwrap();
    assert_eq!(eloc.page, 0);
    assert!(eloc.line.is_none());
    assert!(er.locate_anchor(&empty, Anchor::new(0, 0)).is_some());
    assert!(er.locate_anchor(&empty, Anchor::new(1, 0)).is_none());

    // 越界块锚点返回 None；非文本块有页码但无行。
    assert!(res.locate_anchor(&doc, Anchor::new(999, 0)).is_none());
    let image_anchor = Anchor::new(3, 0);
    let ioff = doc.char_offset_for_anchor(image_anchor).unwrap();
    assert!(ioff > 0);
    let iloc = res.locate_anchor(&doc, image_anchor).unwrap();
    assert_eq!(iloc.chapter_char_offset, ioff);
    assert!(iloc.line.is_none() || iloc.line.as_ref().unwrap().block_idx != 3);
}

#[test]
fn anchor_survives_font_size_and_line_height_change_and_roundtrips_same_layout() {
    let mut engine = LayoutEngine::new(FONT).unwrap();
    let opts_small = opts_small();
    let doc = mixed_doc();
    let r1 = engine.try_layout(&doc, &opts_small).unwrap();
    assert!(r1.page_count() >= 2);

    // 选一个位于非首页文本行中部的章节字符偏移作为“阅读进度”。
    let target_line = all_lines(&r1)
        .into_iter()
        .find(|(page, l)| *page >= 1 && l.end_char > l.start_char + 1)
        .expect("应存在非首页文本行");
    let local = target_line.1.start_char + (target_line.1.end_char - target_line.1.start_char) / 2;
    let saved_offset = doc
        .char_offset_for_anchor(Anchor::new(target_line.1.block_idx, local))
        .unwrap();
    let loc1 = r1.locate_char_offset(&doc, saved_offset).unwrap();
    assert_eq!(loc1.page, target_line.0);
    assert_eq!(loc1.line.as_ref().unwrap().line_idx, target_line.1.line_idx);

    // 换字号/行距重排：同一章节 offset 应落到包含该字符的新页/新行，不越界、不漂移。
    let opts_big = opts_small
        .clone()
        .with_font_size(44.0)
        .with_line_height(1.9)
        .with_font_family(DEFAULT_FONT_FAMILY);
    let r2 = engine.try_layout(&doc, &opts_big).unwrap();
    assert!(
        r2.page_count() > r1.page_count(),
        "字号/行距变大后页数应增加: {} vs {}",
        r2.page_count(),
        r1.page_count()
    );
    let loc2 = r2.locate_char_offset(&doc, saved_offset).unwrap();
    assert_eq!(loc2.chapter_char_offset, saved_offset);
    assert!(loc2.page < r2.page_count());
    let line2 = loc2.line.as_ref().expect("重排后仍应有行定位");
    assert_eq!(line2.page, loc2.page);
    assert!(
        line2.start_char <= loc2.anchor.char_offset && loc2.anchor.char_offset < line2.end_char
    );
    assert!((line2.height - 44.0 * 1.9).abs() < 0.01);
    let (_, content_y, _, content_h) = opts_big.content_rect();
    assert!(line2.y >= content_y - 0.01 && line2.y + line2.height <= content_y + content_h + 0.01);
    // 定位到的字符内容与保存 offset 对应的章节字符一致。
    let block_text = doc.blocks[line2.block_idx].text().unwrap().text();
    assert_eq!(
        block_text.chars().nth(loc2.anchor.char_offset),
        doc.plain_text().chars().nth(saved_offset)
    );

    // 恢复原设置后，同一引擎应得到与第一次完全一致的定位（布局确定性）。
    let r1_again = engine.try_layout(&doc, &opts_small).unwrap();
    let loc1_again = r1_again.locate_char_offset(&doc, saved_offset).unwrap();
    assert_eq!(loc1_again, loc1, "换字号再恢复后锚点定位应完全回到原页原行");
}

#[test]
fn layout_options_builders_validation_and_single_shot_layout_api() {
    let opts = LayoutOptions::default()
        .with_font_size(36.0)
        .with_line_height(1.8)
        .with_font_family("XingYueAnchorTest")
        .with_viewport(600.0, 800.0)
        .with_margins(EdgeInsets::all(40.0))
        .with_alignment(TextAlign::Justify)
        .with_heading_gap(1.8);
    assert_eq!(opts.font_size_px, 36.0);
    assert_eq!(opts.line_height, 1.8);
    assert_eq!(opts.font_family, "XingYueAnchorTest");
    assert_eq!(opts.viewport, (600.0, 800.0));
    assert_eq!(opts.alignment, TextAlign::Justify);
    assert_eq!(opts.letter_spacing_em, 0.0);
    assert_eq!(opts.heading_gap_em, 1.8);
    assert_eq!(LayoutOptions::default().heading_gap_em, 1.5);
    opts.validate().unwrap();

    let bad_letter_spacing = LayoutOptions {
        letter_spacing_em: 0.6,
        ..LayoutOptions::default()
    };
    assert!(matches!(
        bad_letter_spacing.validate(),
        Err(LayoutError::InvalidOptions(_))
    ));
    let bad_heading_gap = LayoutOptions {
        heading_gap_em: 0.5,
        ..LayoutOptions::default()
    };
    assert!(matches!(
        bad_heading_gap.validate(),
        Err(LayoutError::InvalidOptions(_))
    ));

    let bad_size = LayoutOptions::default().with_font_size(0.0);
    assert!(matches!(
        bad_size.validate(),
        Err(LayoutError::InvalidOptions(_))
    ));
    let bad_line = LayoutOptions::default().with_line_height(f32::NAN);
    assert!(matches!(
        bad_line.validate(),
        Err(LayoutError::InvalidOptions(_))
    ));
    let bad_cols = LayoutOptions {
        columns: 2,
        ..LayoutOptions::default()
    };
    assert!(matches!(
        bad_cols.validate(),
        Err(LayoutError::InvalidOptions(_))
    ));
    let bad_margins = LayoutOptions::default()
        .with_viewport(100.0, 100.0)
        .with_margins(EdgeInsets::all(60.0));
    assert!(matches!(
        bad_margins.validate(),
        Err(LayoutError::InvalidOptions(_))
    ));

    let doc = ChapterDoc {
        blocks: vec![
            Block::Heading {
                level: 1,
                text: RichText::plain("公共 API 测试"),
            },
            Block::Paragraph(RichText::plain(long_cn(80))),
        ],
    };

    // 一次性入口：用 opts.font_family 覆盖注册字体族并完成布局。
    let r = layout_chapter(FONT, &doc, &opts).unwrap();
    assert!(!r.scenes.is_empty());
    assert!(!all_lines(&r).is_empty());
    assert!(all_lines(&r).iter().all(|(_, l)| l.end_char > l.start_char));

    // 引擎字体族：with_family 覆盖注册；默认选项也使用引擎注册的字体族。
    let mut engine = LayoutEngine::with_family(FONT, "XingYueEngineFont").unwrap();
    assert_eq!(engine.font_family(), "XingYueEngineFont");
    let er = engine.try_layout(&doc, &LayoutOptions::default()).unwrap();
    assert!(!all_lines(&er).is_empty());
    let er2 = engine
        .try_layout(
            &doc,
            &LayoutOptions::default().with_font_family("XingYueEngineFont"),
        )
        .unwrap();
    assert_eq!(er.pages.len(), er2.pages.len());

    // 错误入口：空字体与非法选项走 Result，不 panic。
    assert!(matches!(
        LayoutEngine::new(&[]),
        Err(LayoutError::EmptyFont)
    ));
    assert!(matches!(
        LayoutEngine::with_family(FONT, "   "),
        Err(LayoutError::InvalidOptions(_))
    ));
    assert!(matches!(
        layout_chapter(FONT, &doc, &bad_size),
        Err(LayoutError::InvalidOptions(_))
    ));
    assert!(matches!(
        layout_chapter(&[], &doc, &LayoutOptions::default()),
        Err(LayoutError::EmptyFont)
    ));
}
