//! 发现书单 / 书架行网格的列数计算（XY-PLAN-035 P2、XY-SPEC-003 v2.3 §2.13.4 补充）。
//!
//! 列数唯一来源在 Binder：按窗口逻辑宽度、LayoutClass 与既有断点计算每行最多几条，
//! Slint 只按注入的列数均分可用宽度并用 ListView 渲染可见行，不在页面内重复计算。

use crate::navigation::Route;

/// 书架每行列数：`show_covers=true` 为 3:4 卡片，`false` 为多列列表（XY-DESIGN-005 §10.3）。
pub(crate) fn shelf_columns(window_width: f32, layout_code: i32, show_covers: bool) -> i32 {
    // 与 app.slint / BookshelfPage 的页面宽度口径一致：桌面让出 72px 导航，页边距 30/16。
    let page_width = (window_width - if layout_code == 0 { 0.0 } else { 72.0 }).max(0.0);
    let content = (page_width - if layout_code >= 2 { 60.0 } else { 32.0 }).max(0.0);
    if show_covers {
        grid_columns(content)
    } else {
        shelf_list_columns(content)
    }
}

/// 发现页每行列数：宽屏右栏按 `V = 窗口宽 - 420px` 计算；窄屏整页书单按 `窗口宽 - 32px`。
/// 窄屏整页列表固定单列，网格才按断点分列（与 ExploreBooksPage 既有行为一致）。
pub(crate) fn explore_columns(
    window_width: f32,
    layout_code: i32,
    route: Route,
    grid_view: bool,
) -> i32 {
    if layout_code < 2 && route == Route::ExploreBooks {
        if !grid_view {
            return 1;
        }
        return narrow_grid_columns((window_width - 32.0).max(0.0));
    }
    let books_width = (window_width - 420.0).max(0.0);
    if grid_view {
        discover_grid_columns(books_width)
    } else {
        discover_list_columns(books_width)
    }
}

fn grid_columns(content: f32) -> i32 {
    if content >= 1668.0 {
        11
    } else if content >= 1508.0 {
        10
    } else if content >= 1348.0 {
        9
    } else if content >= 1188.0 {
        8
    } else if content >= 1028.0 {
        7
    } else if content >= 868.0 {
        6
    } else if content >= 708.0 {
        5
    } else if content >= 548.0 {
        4
    } else if content >= 388.0 {
        3
    } else if content >= 228.0 {
        2
    } else {
        1
    }
}

fn shelf_list_columns(content: f32) -> i32 {
    if content >= 1638.0 {
        6
    } else if content >= 1338.0 {
        5
    } else if content >= 1038.0 {
        4
    } else if content >= 738.0 {
        3
    } else if content >= 438.0 {
        2
    } else {
        1
    }
}

fn discover_grid_columns(width: f32) -> i32 {
    if width >= 1451.0 {
        10
    } else if width >= 1297.0 {
        9
    } else if width >= 1143.0 {
        8
    } else if width >= 989.0 {
        7
    } else if width >= 835.0 {
        6
    } else if width >= 681.0 {
        5
    } else if width >= 527.0 {
        4
    } else if width >= 373.0 {
        3
    } else if width >= 220.0 {
        2
    } else {
        1
    }
}

fn discover_list_columns(width: f32) -> i32 {
    if width >= 1302.0 {
        5
    } else if width >= 1010.0 {
        4
    } else if width >= 718.0 {
        3
    } else if width >= 426.0 {
        2
    } else {
        1
    }
}

fn narrow_grid_columns(width: f32) -> i32 {
    if width >= 852.0 {
        6
    } else if width >= 708.0 {
        5
    } else if width >= 564.0 {
        4
    } else if width >= 420.0 {
        3
    } else if width >= 276.0 {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelf_columns_follow_window_width_and_view_mode() {
        // 1050×660：导航 72、页边距 60 → 内容 918px，卡片 6 列、列表 3 列。
        assert_eq!(shelf_columns(1050.0, 2, true), 6);
        assert_eq!(shelf_columns(1050.0, 2, false), 3);
        // 窄屏 520px：不让出导航，内容 488px → 卡片 3 列、列表 2 列。
        assert_eq!(shelf_columns(520.0, 0, true), 3);
        assert_eq!(shelf_columns(520.0, 0, false), 2);
    }

    #[test]
    fn explore_columns_respect_route_and_view_mode() {
        // 宽屏发现右栏：1050-420=630px → 网格 4 列、列表 1 列。
        assert_eq!(explore_columns(1050.0, 2, Route::Discover, true), 4);
        assert_eq!(explore_columns(1050.0, 2, Route::Discover, false), 1);
        // 窄屏整页书单：列表固定 1 列；网格按 520-32=488px → 3 列。
        assert_eq!(explore_columns(520.0, 0, Route::ExploreBooks, false), 1);
        assert_eq!(explore_columns(520.0, 0, Route::ExploreBooks, true), 3);
    }
}
