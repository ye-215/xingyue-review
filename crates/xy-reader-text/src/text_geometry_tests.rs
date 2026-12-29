use super::*;
use crate::{
    EdgeInsets, FontFace, FontSource, FontStack, GeometryMode, LayoutOptions,
    SYSTEM_DEFAULT_FONT_ID,
};

const TEST_SANS: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");

fn small_layout() -> TextChapterLayout {
    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        TEST_SANS.to_vec(),
        0,
    )
    .unwrap();
    let stack = FontStack::system_default_only(face).unwrap();
    let options = LayoutOptions {
        viewport: (360.0, 640.0),
        margins: EdgeInsets::all(24.0),
        font_size_px: 20.0,
        line_height: 1.6,
        ..LayoutOptions::default()
    };
    TextChapterLayout::with_font_stack(options, stack, "test-opencc").unwrap()
}

#[test]
fn geometry_prelayout_reuses_neighbor_layout_and_rejects_outside_window() {
    let layout = small_layout();
    let spec = LayoutSpec::default();
    let text = "相邻章预排命中测试：后台写入几何窗口，切章直接复用进度映射与页场景。";
    layout.layout_chapter("第一章", text, 0, &spec).unwrap();
    layout.sync_current_geometry("book-a", GeometryMode::Paginated, 0, "第一章");
    ChapterLayoutPort::prelayout_chapter_with_images(
        &layout,
        "book-a",
        1,
        "第二章",
        text,
        &[],
        &spec,
    )
    .unwrap();
    assert_eq!(layout.geometry_summary(), (2, Some(0), true));
    let (cached, _) = layout
        .cached_geometry_layout("第二章", text, &[], &spec)
        .expect("相邻章布局可复用");
    let reused = layout.layout_chapter("第二章", text, 0, &spec).unwrap();
    assert_eq!(reused.page_count(), cached.page_count());
    layout.sync_current_geometry("book-a", GeometryMode::Paginated, 1, "第二章");
    let snapshot = layout.last_render_snapshot().expect("复用预排章节快照");
    assert_eq!(snapshot.chapter_title, "第二章");
    assert_eq!(layout.geometry_summary(), (2, Some(1), true));
    ChapterLayoutPort::prelayout_chapter_with_images(
        &layout,
        "book-a",
        3,
        "第四章",
        text,
        &[],
        &spec,
    )
    .unwrap();
    assert_eq!(layout.geometry_summary().0, 2);
}
