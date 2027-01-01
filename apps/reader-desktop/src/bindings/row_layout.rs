//! 窗口宽度跨列数断点时重算虚拟化行模型（XY-PLAN-035 P2）。
//!
//! 只有当前路由的列数发生变化才重投影：书架重建行模型，发现页按新列数重新分行；
//! 列数未变化时本函数只做两次整数比较，不触发模型写入。

use std::cell::RefCell;
use std::rc::Rc;

use crate::navigation::Route;
use crate::*;

/// 窗口尺寸观察器每次检测到逻辑宽度变化时调用；同时覆盖书架与发现/整页书单。
pub(crate) fn refresh_virtual_rows_on_resize(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    width: f32,
) {
    let (route, layout, show_covers, grid_view) = {
        let borrowed = state.borrow();
        (
            borrowed.routes.current(),
            borrowed.layout_class.code(),
            borrowed.host.appearance().show_covers(),
            borrowed.explore_grid_view,
        )
    };
    if route == Route::Shelf {
        let columns = crate::bindings::row_grid::shelf_columns(width, layout, show_covers);
        if window.global::<ShelfUi>().get_shelf_book_columns() != columns {
            let query = window.get_shelf_query().to_string();
            crate::bindings::refresh_shelf_view(state, window, &query);
        }
    }
    if matches!(route, Route::Discover | Route::ExploreBooks) {
        let columns = crate::bindings::row_grid::explore_columns(width, layout, route, grid_view);
        if window.global::<ExploreUi>().get_books_columns() != columns {
            crate::bindings::apply_explore_state(state, window);
        }
    }
}
