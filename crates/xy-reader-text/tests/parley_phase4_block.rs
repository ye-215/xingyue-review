//! XY-PLAN-015 Phase 4：章首标题块、锚点、进度恢复与繁简缓存键回归。

use xy_reader_text::*;

mod parley_support;
use parley_support::*;

#[test]
fn chapter_title_single_line_centered_with_gap_and_not_selectable() {
    let o = opts();
    let title = "第12章 风起青萍";
    let body = "正文第一段从这里开始，继续排出后续的正文内容。";
    let d = doc(&[body]);
    let res = engine().try_layout_with_title(&d, &o, title).unwrap();
    let ls = lines(&res);
    let head = ls[0];
    assert_eq!(head.text, title);
    assert!(head.synthetic);
    assert!((head.font_size - o.font_size_px * 1.5).abs() < 0.01);
    let center = o.viewport.0 / 2.0;
    assert!(
        (head.x + head.width / 2.0 - center).abs() < 2.5,
        "center off: {}",
        head.x + head.width / 2.0
    );
    let first_body = ls[1];
    assert!(!first_body.synthetic);
    let gap = first_body.y - (head.y + head.height);
    assert!(
        (gap - o.heading_gap_em * o.font_size_px).abs() < 0.6,
        "gap={gap}"
    );
    assert!(
        (first_body.x - (o.margins.left + o.first_line_indent_em * o.font_size_px)).abs() < 0.05
    );
    let page_text = res.page_text(0).unwrap();
    assert!(
        !page_text.contains(title),
        "synthetic title entered page_text"
    );
    assert!(res.locate_char_offset(&d, 0).unwrap().line.is_some());
}

#[test]
fn chapter_title_wraps_left_aligned_and_gap_measured_from_last_line() {
    let mut o = opts();
    o.viewport = (260.0, 600.0);
    o.margins = EdgeInsets::all(20.0);
    o.font_size_px = 20.0;
    o.line_height = 1.5;
    let title = "第一百二十三章 风起青萍之末星火燎原于东海之滨的漫长标题";
    let d = doc(&["正文开始。"]);
    let res = engine().try_layout_with_title(&d, &o, title).unwrap();
    let ls = lines(&res);
    let title_lines: Vec<&TextLine> = ls.iter().copied().filter(|l| l.synthetic).collect();
    assert!(
        title_lines.len() >= 2,
        "title did not wrap: {}",
        title_lines.len()
    );
    for line in &title_lines {
        assert!(
            (line.x - o.margins.left).abs() < 0.1,
            "wrapped title centered: {}",
            line.x
        );
        assert!((line.font_size - o.font_size_px * 1.5).abs() < 0.01);
    }
    let last_title = title_lines.last().unwrap();
    let first_body = ls.iter().copied().find(|l| !l.synthetic).unwrap();
    let gap = first_body.y - (last_title.y + last_title.height);
    assert!(
        (gap - o.heading_gap_em * o.font_size_px).abs() < 0.6,
        "gap={gap}"
    );
}

#[test]
fn dedup_first_body_line_as_title_block_preserves_offsets() {
    let o = opts();
    let d = doc(&["第12章 风起青萍", "正文第一段。", "正文第二段。"]);
    let res = engine()
        .try_layout_with_title(&d, &o, " 第12章  风起青萍 ")
        .unwrap();
    let ls = lines(&res);
    let head = ls[0];
    assert!(!head.synthetic, "dedup title should be real block 0");
    assert_eq!(head.block_idx, 0);
    assert!((head.font_size - o.font_size_px * 1.5).abs() < 0.01);
    assert!(ls
        .iter()
        .all(|l| l.text != "第12章 风起青萍" || l.font_size > o.font_size_px));
    assert_eq!(res.pages[0].first, Anchor::new(0, 0));
    let start = res.locate_char_offset(&d, 0).unwrap();
    assert_eq!(start.page, 0);
    let start_line = start.line.unwrap();
    assert_eq!((start_line.block_idx, start_line.start_char), (0, 0));
    let bookmark = res.locate_anchor(&d, Anchor::new(1, 2)).unwrap();
    assert_eq!(bookmark.anchor, Anchor::new(1, 2));
    let located = bookmark.line.unwrap();
    assert_eq!(located.block_idx, 1);
    assert!(located.start_char <= 2 && 2 < located.end_char);
}

#[test]
fn inline_heading_is_left_aligned_and_uses_heading_gap() {
    let mut o = opts();
    o.alignment = TextAlign::Justify;
    let d = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain(
                "前一段正文，用来观察标题前段距与小标题对齐。",
            )),
            Block::Heading {
                level: 2,
                text: RichText::plain("小节标题"),
            },
            Block::Paragraph(RichText::plain("标题后的正文段落，用于检查间距和左对齐。")),
        ],
    };
    let res = engine().try_layout(&d, &o).unwrap();
    let ls = lines(&res);
    let head = ls
        .iter()
        .copied()
        .find(|l| l.font_size > o.font_size_px)
        .unwrap();
    assert!(!head.synthetic);
    assert_eq!(head.block_idx, 1);
    assert!(
        (head.x - o.margins.left).abs() < 0.1,
        "inline heading not left: {}",
        head.x
    );
    let after = ls.iter().copied().find(|l| l.block_idx == 2).unwrap();
    let gap = after.y - (head.y + head.height);
    assert!(
        (gap - o.heading_gap_em * o.font_size_px).abs() < 0.6,
        "gap={gap}"
    );
    let before = ls.iter().copied().find(|l| l.block_idx == 0).unwrap();
    let _ = before;
}

#[test]
fn heading_block_stays_together_with_next_paragraph() {
    let mut o = opts();
    o.viewport = (260.0, 220.0);
    o.margins = EdgeInsets::all(20.0); // content_h = 180
    o.font_size_px = 20.0;
    o.first_line_indent_em = 0.0;
    let d = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain("前文一行")),
            Block::Heading {
                level: 1,
                text: RichText::plain("第二章星火燎原东海之滨"),
            },
            Block::Paragraph(RichText::plain("标题后的正文首行必须和标题在同一页。")),
        ],
    };
    let res = engine().try_layout(&d, &o).unwrap();
    assert!(res.page_count() >= 2);
    let head_lines: Vec<&TextLine> = lines(&res)
        .into_iter()
        .filter(|l| l.block_idx == 1)
        .collect();
    assert!(head_lines.len() >= 2, "heading should wrap in narrow width");
    let page = res
        .scenes
        .iter()
        .find(|s| {
            s.items
                .iter()
                .any(|i| matches!(i, PageItem::Line(l) if l.block_idx == 1))
        })
        .unwrap()
        .page;
    for line in &head_lines {
        assert!(res.page_text(page).unwrap().contains(&line.text));
    }
    let same_page = |block: usize| {
        res.scenes[page]
            .items
            .iter()
            .any(|i| matches!(i, PageItem::Line(l) if l.block_idx == block))
    };
    assert!(same_page(2), "first body line not kept on heading page");
    // 标题块所有行必须在同一页。
    let pages_with_heading = res
        .scenes
        .iter()
        .filter(|s| {
            s.items
                .iter()
                .any(|i| matches!(i, PageItem::Line(l) if l.block_idx == 1))
        })
        .count();
    assert_eq!(pages_with_heading, 1);
}

#[test]
fn oversize_title_falls_back_to_title_only_page() {
    let mut o = opts();
    o.viewport = (300.0, 140.0);
    o.margins = EdgeInsets::all(20.0); // content_h = 100
    let title = "第12章 风起青萍";
    let d = doc(&["正文内容必须从下一页开始。"]);
    let res = engine().try_layout_with_title(&d, &o, title).unwrap();
    assert!(res.page_count() >= 2);
    let first_items: Vec<&PageItem> = res.scenes[0].items.iter().collect();
    assert!(!first_items.is_empty());
    assert!(first_items
        .iter()
        .all(|i| matches!(i, PageItem::Line(l) if l.synthetic)));
    let first_body = lines(&res).into_iter().find(|l| !l.synthetic).unwrap();
    assert!((first_body.y - 20.0).abs() < 0.05);
    assert_eq!(res.scenes.iter().position(|s| s.page == 0), Some(0));
}

#[test]
fn empty_chapter_and_empty_title_fallback() {
    let o = opts();
    let mut eng = engine();
    let empty = ChapterDoc::default();
    let res = eng.try_layout(&empty, &o).unwrap();
    assert_eq!(res.page_count(), 1);
    assert!(res.scenes[0].items.is_empty());
    let fallback = eng.try_layout_with_title(&empty, &o, "   ").unwrap();
    let ls = lines(&fallback);
    assert_eq!(ls.len(), 1);
    assert_eq!(ls[0].text, "未命名章节");
    assert!(ls[0].synthetic);
    assert_eq!(fallback.page_text(0).unwrap(), "");
    let loc = fallback.locate_char_offset(&empty, 0).unwrap();
    assert_eq!(loc.page, 0);
    assert!(loc.line.is_none());
}

#[test]
fn resize_and_reflow_restore_original_char_progress_and_bookmarks() {
    let o = opts();
    let paragraphs: Vec<String> = (0..12)
        .map(|i| format!("第{i}段，星阅排版测试正文用于验证字号行距变化后仍可恢复同一字符位置。"))
        .collect();
    let d = doc(&paragraphs.iter().map(String::as_str).collect::<Vec<_>>());
    let title = "第九章 风起";
    let mut eng = engine();
    let res1 = eng.try_layout_with_title(&d, &o, title).unwrap();
    let offset = d.char_len() * 2 / 3;
    let loc1 = res1.locate_char_offset(&d, offset).unwrap();
    let mut o2 = o.clone();
    o2.font_size_px = 30.0;
    o2.line_height = 1.8;
    let res2 = eng.try_layout_with_title(&d, &o2, title).unwrap();
    let loc2 = res2.locate_char_offset(&d, offset).unwrap();
    assert_eq!(loc1.anchor, d.anchor_for_char_offset(offset));
    assert_eq!(loc2.anchor, loc1.anchor);
    assert!(loc2.line.is_some());
    assert_ne!(res1.page_count(), res2.page_count());
    let bookmark = Anchor::new(5, 3);
    let b1 = res1.locate_anchor(&d, bookmark).unwrap();
    let b2 = res2.locate_anchor(&d, bookmark).unwrap();
    assert_eq!(b1.anchor, bookmark);
    assert_eq!(b2.anchor, bookmark);
    assert_eq!(b1.line.unwrap().block_idx, 5);
    assert_eq!(b2.line.unwrap().block_idx, 5);
}

#[test]
fn script_cache_key_distinguishes_mode_switch_and_opencc_version() {
    let o = opts();
    let eng = engine();
    let text = "星阅繁简缓存键";
    let base = ScriptIdentity::default();
    let simplified = ScriptIdentity {
        mode: "simplified".into(),
        convert: true,
        opencc_version: "opencc-0.4.0".into(),
    };
    let traditional = ScriptIdentity {
        mode: "traditional".into(),
        convert: true,
        opencc_version: "opencc-0.4.0".into(),
    };
    let newer = ScriptIdentity {
        mode: "simplified".into(),
        convert: true,
        opencc_version: "opencc-0.4.1".into(),
    };
    let keys = [&base, &simplified, &traditional, &newer]
        .into_iter()
        .map(|id| eng.cache_key_sha256(text, &o, id).unwrap())
        .collect::<Vec<_>>();
    for i in 0..keys.len() {
        for j in i + 1..keys.len() {
            assert_ne!(
                keys[i], keys[j],
                "script identity not in cache key: {i}/{j}"
            );
        }
    }
}
