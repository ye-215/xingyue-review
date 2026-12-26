//! XY-PLAN-015 Phase 3：Parley 新主链路、字体栈与布局缓存键最小验收。

use xy_text::*;

const SANS: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");
const DEVICE: &[u8] = include_bytes!("../../../assets/fonts/XingYueDeviceSans.otf");

fn system_face() -> FontFace {
    FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        SANS.to_vec(),
        0,
    )
    .unwrap()
}

fn system_only_stack() -> FontStack {
    FontStack::system_default_only(system_face()).unwrap()
}

fn opts() -> LayoutOptions {
    LayoutOptions {
        viewport: (600.0, 800.0),
        margins: EdgeInsets::all(50.0),
        font_family: SYSTEM_DEFAULT_FONT_ID.to_string(),
        font_size_px: 32.0,
        line_height: 1.5,
        paragraph_spacing_em: 1.0,
        first_line_indent_em: 2.0,
        alignment: TextAlign::Left,
        ..LayoutOptions::default()
    }
}

fn lines(res: &LayoutResult) -> Vec<&TextLine> {
    res.scenes
        .iter()
        .flat_map(|scene| scene.items.iter())
        .filter_map(|item| match item {
            PageItem::Line(line) => Some(line),
            _ => None,
        })
        .collect()
}

#[test]
fn parley_pipeline_indent_line_height_and_integrity() {
    let mut engine = ParleyLayoutEngine::new(system_only_stack()).unwrap();
    let text = "星阅排版引擎需要正确处理中文断行避头尾标点挤压两端对齐与分页锚点映射这是一段用于黄金用例的测试文本";
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(text))],
    };
    let res = engine.try_layout(&doc, &opts()).unwrap();
    let ls = lines(&res);
    assert!(ls.len() >= 2);
    assert!(
        (ls[0].x - (50.0 + 64.0)).abs() < 0.05,
        "first x={}",
        ls[0].x
    );
    assert!((ls[1].x - 50.0).abs() < 0.05, "second x={}", ls[1].x);
    let expected_h = 32.0 * 1.5;
    assert!(
        (ls[0].height - expected_h).abs() < 0.05,
        "height={}",
        ls[0].height
    );
    assert!(
        (ls[1].y - ls[0].y - expected_h).abs() < 0.05,
        "y gap={}",
        ls[1].y - ls[0].y
    );
    let page_text: String = ls.iter().map(|l| l.text.as_str()).collect();
    let page_ws: String = page_text.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(page_ws, text);
    assert!(res.missing_glyphs == 0, "missing={}", res.missing_glyphs);
    assert_eq!(res.resolved_fonts.len(), 1);
    assert_eq!(res.resolved_fonts[0].logical_id, SYSTEM_DEFAULT_FONT_ID);
}

#[test]
fn parley_pipeline_keeps_latin_words_and_kinsoku() {
    let mut engine = ParleyLayoutEngine::new(system_only_stack()).unwrap();
    let mut o = opts();
    o.first_line_indent_em = 0.0;
    o.viewport = (280.0, 800.0);
    let text = "前缀 XingYue Reader 兼容 Legado 引擎，包含句号。还有逗号、顿号；分号：问号？叹号！以及右括号）和右引号”还有省略号……和破折号——再来一个句号。".repeat(2);
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(text.clone()))],
    };
    let res = engine.try_layout(&doc, &o).unwrap();
    let ls = lines(&res);
    assert!(ls.len() >= 3);
    for line in &ls {
        let t = line.text.trim();
        if t.contains('X') && t.contains('e') {
            assert!(
                t.contains("XingYue") || !t.contains("Xing"),
                "split XingYue: {t:?}"
            );
        }
        let first = t.chars().next().unwrap();
        // Phase 3 预期与 Phase 2 一致：Parley Strict 对 `——` 可能把后一 `—` 放行首，Phase 4 薄规则修复；
        // 其它闭标点/停顿标点不得出现在行首。
        let allowed_dash = first == '—';
        assert!(
            allowed_dash || !NO_LINE_START.contains(first),
            "line starts with {first:?}: {t:?}"
        );
        let last = t.chars().last().unwrap();
        assert!(
            !NO_LINE_END.contains(last),
            "line ends with {last:?}: {t:?}"
        );
    }
    let joined: String = ls.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(
        joined
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>(),
        text.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    );
}

#[test]
fn primary_font_falls_back_only_to_system_default() {
    let system = system_face();
    let primary = FontFace::new(
        "imported:device-test",
        "",
        FontSource::Imported,
        DEVICE.to_vec(),
        0,
    )
    .unwrap();
    let stack = FontStack::new(primary, Some(system));
    assert_eq!(stack.fallback_chain().len(), 2);
    let mut engine = ParleyLayoutEngine::new(stack).unwrap();
    // 龘 不在 DEVICE 子集(342 字)中，但系统默认测试子集包含，应回退到系统默认。
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain("星阅龘"))],
    };
    let res = engine.try_layout(&doc, &opts()).unwrap();
    assert!(
        res.resolved_fonts
            .iter()
            .any(|f| f.logical_id == "imported:device-test"),
        "resolved fonts: {:?}",
        res.resolved_fonts
    );
    assert!(
        res.resolved_fonts
            .iter()
            .any(|f| f.logical_id == SYSTEM_DEFAULT_FONT_ID),
        "should fallback to system-default: {:?}",
        res.resolved_fonts
    );
    assert_eq!(res.missing_glyphs, 0);
    let joined: String = lines(&res).iter().map(|l| l.text.as_str()).collect();
    assert_eq!(joined, "星阅龘");
}

#[test]
fn missing_glyph_is_kept_and_counted_without_third_font() {
    let face = system_face();
    let mut engine =
        ParleyLayoutEngine::new(FontStack::system_default_only(face).unwrap()).unwrap();
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain("ཀ"))],
    };
    let res = engine.try_layout(&doc, &opts()).unwrap();
    assert!(res.missing_glyphs >= 1, "missing={}", res.missing_glyphs);
    assert_eq!(res.resolved_fonts.len(), 1);
    assert_eq!(res.resolved_fonts[0].logical_id, SYSTEM_DEFAULT_FONT_ID);
    let ls = lines(&res);
    assert!(!ls.is_empty());
    assert!(ls[0].glyphs.iter().any(|g| g.glyph_id == 0));
}

#[test]
fn cache_key_changes_with_font_stack_and_script_identity() {
    let o = opts();
    let text = "星阅排版缓存键";
    let sys = system_only_stack();
    let primary = FontFace::new(
        "imported:device-test",
        "",
        FontSource::Imported,
        DEVICE.to_vec(),
        0,
    )
    .unwrap();
    let mixed = FontStack::new(primary, Some(system_face()));

    let e_sys = ParleyLayoutEngine::new(sys).unwrap();
    let e_mixed = ParleyLayoutEngine::new(mixed).unwrap();
    let s1 = ScriptIdentity::default();
    let k1 = e_sys.cache_key_sha256(text, &o, &s1).unwrap();
    let k2 = e_sys
        .cache_key_sha256(
            text,
            &o,
            &ScriptIdentity {
                mode: "traditional".into(),
                convert: true,
                opencc_version: "opencc-0.4.0".into(),
            },
        )
        .unwrap();
    assert_ne!(k1, k2);
    let k3 = e_mixed.cache_key_sha256(text, &o, &s1).unwrap();
    assert_ne!(k1, k3);
    let mut o2 = o.clone();
    o2.letter_spacing_em = 0.1;
    let k4 = e_sys.cache_key_sha256(text, &o2, &s1).unwrap();
    assert_ne!(k1, k4);
    let k5 = e_sys.cache_key_sha256("另一段文本", &o, &s1).unwrap();
    assert_ne!(k1, k5);
}

#[test]
fn empty_chapter_yields_single_empty_page() {
    let mut engine = ParleyLayoutEngine::new(system_only_stack()).unwrap();
    let res = engine.try_layout(&ChapterDoc::default(), &opts()).unwrap();
    assert_eq!(res.page_count(), 1);
    assert!(res.scenes[0].items.is_empty());
}

#[test]
fn inspect_font_rejects_invalid_bytes_and_reports_family() {
    assert!(inspect_font(&[0u8; 64]).is_err());
    let meta = inspect_font(SANS).unwrap();
    assert!(!meta.family_name.is_empty());
    assert_eq!(meta.style, "normal");
}
