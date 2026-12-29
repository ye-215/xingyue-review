use super::*;
use xy_reader_model::{ChapterLayoutPort, LayoutSpec};
use xy_reader_text::{FontFace, FontSource, FontStack, LayoutOptions, TextChapterLayout};

fn load_font() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/fonts/XingYueTestSans.otf"
    );
    std::fs::read(path).expect("read test font")
}

#[test]
fn thumbnail_placeholder_then_upgrade_full_page() {
    let stack = FontStack::new(
        FontFace::new(
            xy_reader_text::SYSTEM_DEFAULT_FONT_ID,
            "",
            FontSource::System,
            load_font(),
            0,
        )
        .unwrap(),
        None,
    );
    let layout = Arc::new(
        TextChapterLayout::with_font_stack(LayoutOptions::default(), stack, "test-opencc").unwrap(),
    );
    let base = "星阅缩略占位与异步升级测试：翻回旧页时先用相邻缩略页占位，再升级为原图。";
    let mut text = String::new();
    for i in 0..160 {
        text.push_str(&format!("{}{}\n", i % 97, base.repeat(3)));
    }
    let chapter = layout
        .layout_chapter("缩略占位", &text, 0, &LayoutSpec::default())
        .unwrap();
    assert!(chapter.pages.len() >= 2);
    let mut bridge = ReaderPageRenderer::new(layout);
    let theme = RenderTheme::paper();
    let first = bridge
        .render_page_with_placeholder("缩略占位", 0, 1.0, &theme)
        .unwrap()
        .unwrap();
    assert!(!first.placeholder);
    let second = bridge
        .render_page_with_placeholder("缩略占位", 1, 1.0, &theme)
        .unwrap()
        .unwrap();
    assert!(!second.placeholder);
    // 翻回第 0 页：原图已在翻到第 1 页时降采样为缩略页，本帧直接返回 0.5× 占位。
    let back = bridge
        .render_page_with_placeholder("缩略占位", 0, 1.0, &theme)
        .unwrap()
        .unwrap();
    assert!(back.placeholder);
    assert_eq!(back.width, (first.width / 2).max(1));
    let upgraded = bridge
        .upgrade_page("缩略占位", 0, 1.0, &theme)
        .unwrap()
        .unwrap();
    assert!(!upgraded.placeholder);
    assert_eq!(upgraded.width, first.width);
    assert_eq!(upgraded.rgba.len(), first.rgba.len());
    let again = bridge
        .render_page_with_placeholder("缩略占位", 0, 1.0, &theme)
        .unwrap()
        .unwrap();
    assert!(!again.placeholder);
}
