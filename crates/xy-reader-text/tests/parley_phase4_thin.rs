//! XY-PLAN-015 Phase 4：中文薄规则与对齐/段距回归。

use xy_reader_text::*;

mod parley_support;
use parley_support::*;

#[test]
fn thin_rule_paired_dash_and_ellipsis_never_split() {
    let mut o = opts();
    o.viewport = (170.0, 700.0);
    o.margins = EdgeInsets::all(25.0);
    o.font_size_px = 24.0;
    o.first_line_indent_em = 0.0;
    let text = "甲乙丙丁——戊己庚辛……壬癸甲乙丙丁——戊己庚辛……壬癸甲乙丙丁——戊己庚辛".repeat(2);
    let res = engine().try_layout(&doc(&[text.as_str()]), &o).unwrap();
    let ls = lines(&res);
    assert!(ls.len() >= 4);
    for line in &ls {
        let first = line.text.chars().next().unwrap();
        let last = line.text.chars().last().unwrap();
        assert!(
            !NO_LINE_START.contains(first),
            "line starts {first:?}: {}",
            line.text
        );
        assert!(
            !NO_LINE_END.contains(last),
            "line ends {last:?}: {}",
            line.text
        );
    }
    for pair in ls.windows(2) {
        let prev = pair[0].text.as_str();
        let next = pair[1].text.as_str();
        assert!(
            !(prev.ends_with('—') && next.starts_with('—')),
            "dash split"
        );
        assert!(
            !(prev.ends_with('…') && next.starts_with('…')),
            "ellipsis split"
        );
    }
    let joined: String = ls.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(joined, text);
}

#[test]
fn punctuation_compression_applies_only_to_spec_pairs() {
    let mut o = opts();
    o.viewport = (900.0, 400.0);
    o.margins = EdgeInsets::all(20.0);
    o.first_line_indent_em = 0.0;
    o.letter_spacing_em = 0.2;
    let mut compressed_engine = engine();
    let mut plain_engine = engine();
    let mut plain_opts = o.clone();
    plain_opts.punctuation_compression = false;
    let delta = 0.5 * o.font_size_px;
    for (text, compressed) in [
        ("甲，。乙", true),
        ("甲。」乙", true),
        ("甲」？乙", true),
        ("甲，乙", false),
        ("甲“。乙", false),
    ] {
        let d = doc(&[text]);
        let wide = compressed_engine.try_layout(&d, &o).unwrap();
        let plain = plain_engine.try_layout(&d, &plain_opts).unwrap();
        let w_wide = lines(&wide)[0].width;
        let w_plain = lines(&plain)[0].width;
        let expected = if compressed { w_plain - delta } else { w_plain };
        assert!(
            (w_wide - expected).abs() < 0.6,
            "{text}: {w_wide} vs {w_plain}"
        );
        assert_eq!(lines(&wide)[0].text, text);
    }
}

#[test]
fn justify_alignment_and_last_line_not_stretched() {
    let mut o = opts();
    o.viewport = (320.0, 600.0);
    o.margins = EdgeInsets::all(30.0);
    o.alignment = TextAlign::Justify;
    o.first_line_indent_em = 0.0;
    let text =
        "星阅排版引擎需要正确处理中文断行避头尾标点挤压两端对齐与分页锚点映射这是一段测试文本"
            .repeat(2);
    let res = engine().try_layout(&doc(&[text.as_str()]), &o).unwrap();
    let ls = lines(&res);
    assert!(ls.len() >= 3);
    let right = o.margins.left + (o.viewport.0 - o.margins.left - o.margins.right);
    for line in &ls[..ls.len() - 1] {
        assert!(
            (line.x + line.width - right).abs() < 0.8,
            "justify right {}",
            line.x + line.width
        );
    }
    let last = ls.last().unwrap();
    assert!(
        last.width < (right - o.margins.left) - 1.0,
        "last line stretched"
    );
    assert!((last.x - o.margins.left).abs() < 0.05);
}

#[test]
fn indent_paragraph_spacing_and_page_top_suppression() {
    let mut o = opts();
    o.viewport = (320.0, 140.0);
    o.margins = EdgeInsets::all(20.0); // content_h = 100
    o.first_line_indent_em = 2.0;
    let para = "星阅排版引擎处理中文断行与分页锚点";
    let res = engine()
        .try_layout(&doc(&[para, "第二段正文"]), &o)
        .unwrap();
    let ls = lines(&res);
    assert!(ls.len() >= 3);
    assert!((ls[0].x - (content_left(&o) + 2.0 * o.font_size_px)).abs() < 0.05);
    assert!((ls[1].x - content_left(&o)).abs() < 0.05);
    // 第一段两行占满本页剩余高度，第二段整体换页且页首无段前距、页尾无段后距。
    assert_eq!(res.page_count(), 2);
    let first_page_lines = res.scenes[0]
        .items
        .iter()
        .filter(|i| matches!(i, PageItem::Line(_)))
        .count();
    assert_eq!(first_page_lines, 2);
    assert!((res.pages[0].y_end - (20.0 + 2.0 * 36.0)).abs() < 0.05);
    let next_first = res.scenes[1]
        .items
        .iter()
        .find_map(|i| match i {
            PageItem::Line(l) => Some(l),
            _ => None,
        })
        .unwrap();
    assert!((next_first.y - 20.0).abs() < 0.05);
}

#[test]
fn punctuation_compression_does_not_leak_across_line_break() {
    let mut o = opts();
    o.viewport = (50.0, 320.0);
    o.margins = EdgeInsets::all(0.0);
    o.font_size_px = 24.0;
    o.first_line_indent_em = 0.0;
    o.letter_spacing_em = 0.0;
    o.kinsoku = false;
    let res = engine().try_layout(&doc(&["甲。。乙"]), &o).unwrap();
    let ls = lines(&res);
    assert_eq!(ls.len(), 2, "expected break between the two stops");
    assert_eq!(ls[0].text, "甲。");
    assert_eq!(ls[1].text, "。乙");
    assert!(
        (ls[1].width - 48.0).abs() < 0.6,
        "leading punctuation keeps cross-line compression: {}",
        ls[1].width
    );
}
