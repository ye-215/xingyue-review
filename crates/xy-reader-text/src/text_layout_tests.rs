use super::*;
use crate::{
    EdgeInsets, FontFace, FontSource, FontStack, GeometryMode, LayoutOptions,
    SYSTEM_DEFAULT_FONT_ID,
};
use xy_reader_model::{FONT_FAMILY_SOURCE_HAN_SERIF_CN, FONT_FAMILY_SYSTEM_DEFAULT};

const TEST_SANS: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");
const TEST_SERIF: &[u8] = include_bytes!("../../../assets/fonts/XingYueSerif.otf");

fn default_spec() -> LayoutSpec {
    LayoutSpec::default()
}

fn system_stack() -> FontStack {
    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        TEST_SANS.to_vec(),
        0,
    )
    .unwrap();
    FontStack::system_default_only(face).unwrap()
}

fn serif_stack() -> FontStack {
    let system = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        TEST_SANS.to_vec(),
        0,
    )
    .unwrap();
    let serif = FontFace::new(
        FONT_FAMILY_SOURCE_HAN_SERIF_CN,
        "",
        FontSource::Builtin,
        TEST_SERIF.to_vec(),
        0,
    )
    .unwrap();
    FontStack::new(serif, Some(system))
}

fn small_options() -> LayoutOptions {
    LayoutOptions {
        viewport: (360.0, 640.0),
        margins: EdgeInsets::all(24.0),
        font_size_px: 20.0,
        line_height: 1.6,
        ..LayoutOptions::default()
    }
}

fn small_layout() -> TextChapterLayout {
    TextChapterLayout::with_font_stack(small_options(), system_stack(), "test-opencc").unwrap()
}

fn serif_layout() -> TextChapterLayout {
    TextChapterLayout::with_font_stack(small_options(), serif_stack(), "test-opencc").unwrap()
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
    let layout = serif_layout();
    let mut spec = default_spec();
    spec.font_family = "serif".into();
    let text = "宋体排版测试：星阅基础阅读设置支持默认字体与宋体。";
    let result = layout.layout_chapter("标题", text, 0, &spec).unwrap();
    assert_eq!(result.char_count, text.chars().count());
    assert_eq!(result.page_count(), 1);
    let snapshot = layout.last_render_snapshot().expect("render snapshot");
    assert!(
        snapshot.continuous_height().is_some(),
        "Parley 链路始终产出连续布局"
    );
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

/// 替换旧 `effective_options` 白盒测试：直接验证 `LayoutSpec` 的样式字段
/// 经单一 Parley 链路真实作用于排版结果（字距/段距/缩进/标题间距增大 → 整章高度增加）。
#[test]
fn layout_spec_style_fields_affect_layout_geometry() {
    let layout = small_layout();
    let text = (0..24)
        .map(|index| format!("第 {index} 段，验证字距、段距、缩进与标题间距对排版几何的影响。"))
        .collect::<Vec<_>>()
        .join("\n");
    layout
        .layout_chapter("标题", &text, 0, &default_spec())
        .unwrap();
    let base_height = layout
        .last_render_snapshot()
        .unwrap()
        .continuous_height()
        .unwrap();

    let mut wide = default_spec();
    wide.paragraph_spacing_em = 2.0;
    wide.first_line_indent_em = 2.0;
    wide.letter_spacing_em = 0.3;
    wide.heading_gap_em = 1.8;
    layout.layout_chapter("标题", &text, 0, &wide).unwrap();
    let wide_height = layout
        .last_render_snapshot()
        .unwrap()
        .continuous_height()
        .unwrap();
    assert!(
        wide_height > base_height,
        "样式字段增大后整章高度应增加：base={base_height}, wide={wide_height}"
    );
}

/// 替换旧 `effective_options` 字体 ID 校验测试：固定字体栈仍接受旧别名，
/// 并拒绝未知/未安装逻辑 ID，不静默替换字体。
#[test]
fn parley_stack_accepts_legacy_font_aliases_and_rejects_unknown() {
    let system_layout = small_layout();
    let mut spec = default_spec();
    spec.font_family = "default".into();
    assert!(system_layout
        .layout_chapter("标题", "测试", 0, &spec)
        .is_ok());
    spec.font_family = FONT_FAMILY_SYSTEM_DEFAULT.into();
    assert!(system_layout
        .layout_chapter("标题", "测试", 0, &spec)
        .is_ok());
    spec.font_family = "comic".into();
    assert!(matches!(
        system_layout.layout_chapter("标题", "测试", 0, &spec),
        Err(ReadingError::LayoutFailed(_))
    ));

    let serif_layout = serif_layout();
    let mut spec = default_spec();
    spec.font_family = "serif".into();
    assert!(serif_layout
        .layout_chapter("标题", "测试", 0, &spec)
        .is_ok());
    spec.font_family = FONT_FAMILY_SOURCE_HAN_SERIF_CN.into();
    assert!(serif_layout
        .layout_chapter("标题", "测试", 0, &spec)
        .is_ok());
    spec.font_family = "builtin:lxgw-wenkai-gb".into();
    assert!(matches!(
        serif_layout.layout_chapter("标题", "测试", 0, &spec),
        Err(ReadingError::LayoutFailed(_))
    ));
}

#[test]
fn parley_mode_uses_injected_font_stack_and_maps_pages() {
    use xy_reader_model::ScriptMode;

    let options = small_options();
    let layout =
        TextChapterLayout::with_font_stack(options, system_stack(), "test-opencc").unwrap();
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
    let layout =
        TextChapterLayout::with_font_stack(LayoutOptions::default(), system_stack(), "test-opencc")
            .unwrap();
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
    let options = LayoutOptions {
        viewport: (200.0, 120.0),
        margins: EdgeInsets::all(20.0),
        font_size_px: 20.0,
        line_height: 1.5,
        ..LayoutOptions::default()
    };
    let layout =
        TextChapterLayout::with_font_stack(options, system_stack(), "test-opencc").unwrap();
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

#[test]
fn geometry_window_trims_snapshot_by_mode_and_follows_scope() {
    let layout = small_layout();
    let text = "几何窗口接线测试：分页模式丢弃连续布局，滚动模式丢弃分页场景。";
    layout
        .layout_chapter("第一章", text, 0, &default_spec())
        .unwrap();
    layout.sync_current_geometry("book-a", GeometryMode::Paginated, 1, "第一章");
    let paginated = layout.last_render_snapshot().expect("分页几何快照");
    assert!(paginated.continuous.is_none(), "分页模式不保留连续布局");
    assert!(!paginated.scene.scenes.is_empty());
    assert_eq!(layout.geometry_summary(), (1, Some(1), true));

    layout
        .layout_chapter("第一章", text, 0, &default_spec())
        .unwrap();
    layout.sync_current_geometry("book-a", GeometryMode::Scroll, 1, "第一章");
    let scroll = layout.last_render_snapshot().expect("滚动几何快照");
    assert!(scroll.continuous.is_some(), "滚动模式保留连续布局");
    assert!(scroll.scene.scenes.is_empty(), "滚动模式不保留分页场景");

    layout
        .layout_chapter("第二章", text, 0, &default_spec())
        .unwrap();
    layout.sync_current_geometry("book-b", GeometryMode::Paginated, 0, "第二章");
    assert_eq!(layout.geometry_summary(), (1, Some(0), true));
}

#[test]
fn geometry_sync_rejects_mismatched_title_and_clear_keeps_current_frame() {
    let layout = small_layout();
    let text = "过期任务快照不覆盖当前章；清几何缓存保留当前页渲染快照。";
    layout
        .layout_chapter("第一章", text, 0, &default_spec())
        .unwrap();
    layout.sync_current_geometry("book-a", GeometryMode::Paginated, 0, "第一章");
    layout
        .layout_chapter("误加载章", text, 0, &default_spec())
        .unwrap();
    layout.sync_current_geometry("book-a", GeometryMode::Paginated, 0, "第一章");
    let still = layout.last_render_snapshot().expect("保留原当前章");
    assert_eq!(still.chapter_title, "第一章");

    layout.clear_geometry_cache();
    assert_eq!(layout.geometry_summary(), (0, None, false));
    let kept = layout.last_render_snapshot().expect("保留当前页快照");
    assert_eq!(kept.chapter_title, "第一章");
    layout.reset_geometry();
    assert!(layout.last_render_snapshot().is_none());
}
