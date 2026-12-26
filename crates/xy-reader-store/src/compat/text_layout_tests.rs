use super::*;
use xy_text::{EdgeInsets, LayoutOptions};

fn default_spec() -> LayoutSpec {
    LayoutSpec::default()
}

fn small_layout() -> TextChapterLayout {
    let options = LayoutOptions {
        viewport: (360.0, 640.0),
        margins: EdgeInsets::all(24.0),
        font_size_px: 20.0,
        line_height: 1.6,
        ..LayoutOptions::default()
    };
    TextChapterLayout::with_options(options).unwrap()
}

#[test]
fn page_spans_cover_the_whole_canonical_text() {
    let layout = small_layout();
    let text = (0..60)
        .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
        .collect::<Vec<_>>()
        .join("\n");
    let result = layout
        .layout_chapter("标题", &text, 0, &default_spec())
        .unwrap();
    assert!(result.page_count() > 1);
    assert_eq!(result.char_count, text.chars().count());
    assert_eq!(result.pages.first().unwrap().start_offset, 0);
    assert_eq!(
        result.pages.last().unwrap().end_offset,
        text.chars().count() as i64
    );
    for pair in result.pages.windows(2) {
        assert_eq!(pair[0].end_offset, pair[1].start_offset);
    }
}

#[test]
fn viewport_update_changes_pagination() {
    let layout = small_layout();
    let text = (0..60)
        .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
        .collect::<Vec<_>>()
        .join("\n");
    let narrow_pages = layout
        .layout_chapter("标题", &text, 0, &default_spec())
        .unwrap()
        .page_count();
    layout.update_viewport(720.0, 1200.0).unwrap();
    let wide_pages = layout
        .layout_chapter("标题", &text, 0, &default_spec())
        .unwrap()
        .page_count();
    assert!(wide_pages < narrow_pages);
    assert_eq!(layout.options().unwrap().viewport, (720.0, 1200.0));
}

#[test]
fn layout_spec_changes_pagination() {
    let layout = small_layout();
    let text = (0..60)
        .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut large = default_spec();
    large.font_size_px = 28.0;
    large.line_height = 2.0;
    let small_pages = layout
        .layout_chapter("标题", &text, 0, &default_spec())
        .unwrap()
        .page_count();
    let large_pages = layout
        .layout_chapter("标题", &text, 0, &large)
        .unwrap()
        .page_count();
    assert!(large_pages > small_pages);
}

#[test]
fn serif_font_family_layouts_text() {
    let layout = small_layout();
    let mut spec = default_spec();
    spec.font_family = "serif".into();
    let text = "宋体排版测试：星阅基础阅读设置支持默认字体与宋体。";
    let result = layout.layout_chapter("标题", text, 0, &spec).unwrap();
    assert_eq!(result.char_count, text.chars().count());
    assert_eq!(result.page_count(), 1);
}

#[test]
fn page_for_offset_maps_edges_and_end() {
    let layout = small_layout();
    let text = (0..60)
        .map(|index| format!("第 {index} 段，这是用于验证分页范围的正文内容。"))
        .collect::<Vec<_>>()
        .join("\n");
    let result = layout
        .layout_chapter("标题", &text, 0, &default_spec())
        .unwrap();
    let second = result.page_span(1).unwrap();
    assert_eq!(result.page_for_offset(second.start_offset), 1);
    assert_eq!(
        result.page_for_offset(result.pages.last().unwrap().end_offset),
        result.page_count() - 1
    );
}

#[test]
fn effective_options_forwards_all_layout_spec_fields() {
    let layout = small_layout();
    let mut spec = default_spec();
    spec.font_family = FONT_FAMILY_SOURCE_HAN_SERIF_CN.to_string();
    spec.font_size_px = 21.0;
    spec.line_height = 1.9;
    spec.paragraph_spacing_em = 1.1;
    spec.first_line_indent_em = 1.5;
    spec.letter_spacing_em = 0.2;
    spec.heading_gap_em = 1.8;
    let options = layout.effective_options(&spec).unwrap();
    assert_eq!(options.font_family, SERIF_FONT_FAMILY);
    assert_eq!(options.font_size_px, 21.0);
    assert_eq!(options.line_height, 1.9);
    assert_eq!(options.paragraph_spacing_em, 1.1);
    assert_eq!(options.first_line_indent_em, 1.5);
    assert_eq!(options.letter_spacing_em, 0.2);
    assert_eq!(options.heading_gap_em, 1.8);

    spec.font_family = FONT_FAMILY_SYSTEM_DEFAULT.to_string();
    let options = layout.effective_options(&spec).unwrap();
    assert_eq!(options.font_family, DEFAULT_FONT_FAMILY);
}

#[test]
fn unknown_or_unregistered_font_ids_do_not_silently_fallback() {
    let layout = small_layout();
    for font_id in [
        "",
        "comic",
        "builtin:lxgw-wenkai-gb",
        "builtin:lxgw-wenkai-gb-screen",
        "imported:abc123",
    ] {
        let mut spec = default_spec();
        spec.font_family = font_id.to_string();
        let error = layout.effective_options(&spec).unwrap_err();
        assert!(
            matches!(error, ReadingError::LayoutFailed(_)),
            "font_id={font_id:?} error={error:?}"
        );
    }
}

#[test]
fn parley_mode_uses_injected_font_stack_and_maps_pages() {
    use xy_reader_model::ScriptMode;
    use xy_text::{FontFace, FontSource, SYSTEM_DEFAULT_FONT_ID};

    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        DEFAULT_FONT_DATA.to_vec(),
        0,
    )
    .unwrap();
    let stack = FontStack::new(face.clone(), Some(face));
    let options = LayoutOptions {
        viewport: (360.0, 640.0),
        margins: EdgeInsets::all(24.0),
        font_size_px: 20.0,
        line_height: 1.6,
        ..LayoutOptions::default()
    };
    let layout = TextChapterLayout::with_font_stack(options, stack, "test-opencc").unwrap();
    assert!(layout.is_parley());
    let text = (0..30)
        .map(|i| format!("第 {i} 段，星阅 Parley 排版主链路验证正文。"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut spec = default_spec();
    spec.script_mode = ScriptMode::Simplified;
    spec.script_convert = true;
    let result = layout.layout_chapter("标题", &text, 0, &spec).unwrap();
    assert!(result.page_count() > 1);
    assert_eq!(result.char_count, text.chars().count());
    assert_eq!(result.pages.first().unwrap().start_offset, 0);
    assert_eq!(
        result.pages.last().unwrap().end_offset,
        text.chars().count() as i64
    );
    for pair in result.pages.windows(2) {
        assert_eq!(pair[0].end_offset, pair[1].start_offset);
    }

    // 视口变化后重新分页（Parley 适配器透传 update_viewport）。
    layout.update_viewport(720.0, 1200.0).unwrap();
    let wide = layout.layout_chapter("标题", &text, 0, &spec).unwrap();
    assert!(wide.page_count() < result.page_count());
    assert_eq!(layout.options().unwrap().viewport, (720.0, 1200.0));
}

#[test]
fn parley_mode_rejects_unknown_or_mismatched_font_ids() {
    use xy_text::{FontFace, FontSource, SYSTEM_DEFAULT_FONT_ID};

    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        DEFAULT_FONT_DATA.to_vec(),
        0,
    )
    .unwrap();
    let stack = FontStack::new(face.clone(), Some(face));
    let layout =
        TextChapterLayout::with_font_stack(LayoutOptions::default(), stack, "test-opencc").unwrap();
    for font_id in ["", "comic", "imported:missing"] {
        let mut spec = default_spec();
        spec.font_family = font_id.to_string();
        let err = layout.layout_chapter("标题", "测试", 0, &spec).unwrap_err();
        assert!(
            matches!(err, ReadingError::LayoutFailed(_)),
            "font_id={font_id:?}"
        );
    }
    // 固定栈是系统默认字体，切到宋体逻辑 ID 时提供器不静默替换。
    let mut spec = default_spec();
    spec.font_family = FONT_FAMILY_SOURCE_HAN_SERIF_CN.to_string();
    let err = layout.layout_chapter("标题", "测试", 0, &spec).unwrap_err();
    assert!(matches!(err, ReadingError::LayoutFailed(_)));
}

#[test]
fn parley_mode_uses_directory_title_and_dedups_first_body_line() {
    use xy_text::{FontFace, FontSource, SYSTEM_DEFAULT_FONT_ID};

    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        DEFAULT_FONT_DATA.to_vec(),
        0,
    )
    .unwrap();
    let stack = FontStack::new(face.clone(), Some(face));
    let options = LayoutOptions {
        viewport: (200.0, 120.0),
        margins: EdgeInsets::all(20.0),
        font_size_px: 20.0,
        line_height: 1.5,
        ..LayoutOptions::default()
    };
    let layout = TextChapterLayout::with_font_stack(options, stack, "test-opencc").unwrap();
    let title = "很长很长的章节标题用于验证章首标题去重与独立分页";
    let spec = default_spec();
    // 正文首行与目录标题规范化后相同：视为标题块，不再合成第二份。
    let dedup = layout.layout_chapter(title, title, 0, &spec).unwrap();
    assert_eq!(dedup.char_count, title.chars().count());
    assert_eq!(dedup.page_count(), 1);
    assert_eq!(dedup.pages[0].start_offset, 0);
    assert_eq!(dedup.pages[0].end_offset, title.chars().count() as i64);
    // 否则由排版输入提供非锚点合成标题：标题过高独占一页，正文从下一页开始且偏移覆盖正文。
    let with_body = layout.layout_chapter(title, "正文", 0, &spec).unwrap();
    assert!(with_body.page_count() >= 2);
    assert_eq!(with_body.char_count, 2);
    assert_eq!(with_body.pages.first().unwrap().start_offset, 0);
    assert_eq!(with_body.pages.last().unwrap().end_offset, 2);
    for pair in with_body.pages.windows(2) {
        assert_eq!(pair[0].end_offset, pair[1].start_offset);
    }
}
