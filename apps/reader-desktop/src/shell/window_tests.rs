use super::window_state::{parse_window_memory, resolve_startup_from_content};
use crate::layout::WindowWorkArea;

fn area() -> WindowWorkArea {
    WindowWorkArea {
        x: 0.0,
        y: 0.0,
        width: 1536.0,
        height: 824.0,
        scale_factor: 1.25,
    }
}

#[test]
fn parse_and_restore_legacy_default_migrates_and_keeps_navigation() {
    let content = "width=1280\nheight=800\nmaximized=false\nroute=1\nbook_id=book-1\n";
    let (w, h, pos, scale, _) =
        resolve_startup_from_content(content, Some(area()), &[(0, 0, 1920, 1030)]);
    assert_eq!((w, h), (1050.0, 660.0));
    assert_eq!(pos, Some((303, 102)));
    assert_eq!(scale, 1.25);
    let parsed = parse_window_memory(content);
    assert_eq!(parsed.saved_navigation.route, 1);
    assert_eq!(parsed.saved_navigation.book_id.as_deref(), Some("book-1"));
}

#[test]
fn parse_and_restore_v1_custom_size_is_clamped_and_centered() {
    let content = "width=1596\nheight=1023\nroute=1\n";
    let (w, h, pos, _, _) =
        resolve_startup_from_content(content, Some(area()), &[(0, 0, 1920, 1030)]);
    assert_eq!((w, h), (1382.0, 741.0));
    assert_eq!(pos, Some((96, 52)));
}

#[test]
fn parse_and_restore_v2_offscreen_position_is_rejected() {
    let content = "version=2\nwidth=1000\nheight=700\nx=-5000\ny=0\nscale_factor=1.0\nroute=1\n";
    let (_, _, pos, _, _) =
        resolve_startup_from_content(content, Some(area()), &[(0, 0, 1920, 1030)]);
    assert_eq!(pos, Some((335, 77)));
}

#[test]
fn parse_and_restore_v2_visible_position_is_kept_and_maximized_preserved() {
    let content = "version=2\nwidth=1000\nheight=700\nx=2500\ny=200\nscale_factor=1.25\nmaximized=true\nroute=1\n";
    let (w, h, pos, scale, maximized) = resolve_startup_from_content(
        content,
        Some(area()),
        &[(0, 0, 1920, 1030), (1920, 0, 1920, 1030)],
    );
    assert_eq!((w, h), (1000.0, 700.0));
    assert_eq!(pos, Some((2500, 200)));
    assert_eq!(scale, 1.25);
    assert!(maximized);
}

#[test]
fn parse_and_restore_without_work_area_falls_back_to_default() {
    let (w, h, pos, _, _) = resolve_startup_from_content("", None, &[]);
    assert_eq!((w, h), (1050.0, 660.0));
    assert_eq!(pos, None);
}
