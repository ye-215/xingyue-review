use super::*;

fn work(x: f32, y: f32, width: f32, height: f32, scale: f32) -> WindowWorkArea {
    WindowWorkArea {
        x,
        y,
        width,
        height,
        scale_factor: scale,
    }
}

#[test]
fn breakpoints_match_design_doc() {
    assert_eq!(LayoutClass::from_width(599.0), LayoutClass::Compact);
    assert_eq!(LayoutClass::from_width(600.0), LayoutClass::Medium);
    assert_eq!(LayoutClass::from_width(839.0), LayoutClass::Medium);
    assert_eq!(LayoutClass::from_width(840.0), LayoutClass::Expanded);
    assert_eq!(LayoutClass::from_width(1199.0), LayoutClass::Expanded);
    assert_eq!(LayoutClass::from_width(1200.0), LayoutClass::Large);
    assert_eq!(LayoutClass::from_width(1599.0), LayoutClass::Large);
    assert_eq!(LayoutClass::from_width(1600.0), LayoutClass::ExtraLarge);
}

#[test]
fn reader_viewport_caps_desktop_content_width() {
    assert_eq!(reader_viewport_size(420.0, 760.0), (420.0, 676.0));
    assert_eq!(reader_viewport_size(1280.0, 800.0), (768.0, 716.0));
    assert_eq!(reader_viewport_size(300.0, 100.0), (320.0, 220.0));
}

#[test]
fn double_view_viewport_matches_plan_table_and_falls_back_when_narrow() {
    assert_eq!(reader_spread_viewport_size(1050.0, 660.0), (487.0, 576.0));
    assert_eq!(reader_spread_viewport_size(1280.0, 800.0), (602.0, 716.0));
    assert_eq!(reader_spread_viewport_size(1360.0, 900.0), (620.0, 816.0));
    assert_eq!(reader_spread_viewport_size(840.0, 520.0), (382.0, 436.0));
    assert_eq!(
        reader_viewport_for_view(true, 720.0, 520.0),
        reader_viewport_size(720.0, 520.0)
    );
    assert_eq!(
        reader_viewport_for_view(true, 840.0, 520.0),
        reader_spread_viewport_size(840.0, 520.0)
    );
    assert_eq!(
        reader_viewport_for_view(false, 1280.0, 800.0),
        reader_viewport_size(1280.0, 800.0)
    );
}

#[test]
fn initial_placement_1080p_125_scales_centers_and_fits_work_area() {
    let logical = work(0.0, 0.0, 1536.0, 824.0, 1.25);
    let placement = initial_window_placement(Some(logical));
    assert_eq!((placement.width, placement.height), (1050.0, 660.0));
    // 物理居中：窗口 1312.5→1313、825，工作区 1920×1030 → (303, 102)
    assert_eq!(placement.position, Some((303, 102)));
    assert!((logical.width - 1536.0).abs() < f32::EPSILON);
    assert!((logical.height - 824.0).abs() < f32::EPSILON);
}

#[test]
fn initial_placement_limits_small_work_areas() {
    let hd = initial_window_placement(Some(work(0.0, 0.0, 1366.0, 728.0, 1.0)));
    assert_eq!((hd.width, hd.height), (1050.0, 655.0));
    let small = initial_window_placement(Some(work(0.0, 0.0, 1280.0, 680.0, 1.0)));
    assert_eq!((small.width, small.height), (1050.0, 612.0));
    let tiny = initial_window_placement(Some(work(0.0, 0.0, 720.0, 520.0, 1.0)));
    assert_eq!((tiny.width, tiny.height), (648.0, 468.0));
    let fallback = initial_window_placement(None);
    assert_eq!((fallback.width, fallback.height), (1050.0, 660.0));
    assert_eq!(fallback.position, None);
}

#[test]
fn restored_size_clamps_to_work_area() {
    let area = Some(work(0.0, 0.0, 1536.0, 824.0, 1.25));
    assert_eq!(
        clamp_window_size_to_work_area(1596.0, 1023.0, area),
        (1382.0, 741.0)
    );
    assert_eq!(
        clamp_window_size_to_work_area(900.0, 600.0, area),
        (900.0, 600.0)
    );
    let no_work = clamp_window_size_to_work_area(100.0, 100.0, None);
    assert_eq!(no_work, (DESKTOP_MIN_WIDTH, DESKTOP_MIN_HEIGHT));
}

#[test]
fn legacy_default_detection_uses_two_percent_tolerance() {
    assert!(is_legacy_default_window_size(1280.0, 800.0));
    assert!(is_legacy_default_window_size(1300.0, 810.0));
    assert!(!is_legacy_default_window_size(1310.0, 800.0));
    assert!(!is_legacy_default_window_size(1000.0, 700.0));
}

#[test]
fn offscreen_position_is_rejected_and_partial_visible_accepted() {
    let areas = [(0, 0, 1920, 1040), (1920, 0, 1920, 1040)];
    assert!(!window_position_visible(
        (-3000, 0),
        1050.0,
        660.0,
        1.0,
        &areas
    ));
    assert!(!window_position_visible(
        (5000, 0),
        1050.0,
        660.0,
        1.0,
        &areas
    ));
    assert!(window_position_visible((0, 0), 1050.0, 660.0, 1.0, &areas));
    // 仅 100px 宽可见（<120）且高度足够 → 拒绝
    assert!(!window_position_visible(
        (-950, 100),
        1050.0,
        660.0,
        1.0,
        &areas
    ));
    // 完全落在第二屏
    assert!(window_position_visible(
        (2500, 200),
        1050.0,
        660.0,
        1.0,
        &areas
    ));
    assert!(!window_position_visible((0, 0), 1050.0, 660.0, 1.0, &[]));
}
