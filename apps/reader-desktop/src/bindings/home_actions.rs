//! 首页「查看书架」显式动作与 Esc/系统返回拆分（GAP-018）。
use crate::navigation::Route;
use crate::*;

pub(crate) fn go_home_shelf(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let query = window.get_shelf_query().to_string();
    {
        let mut borrowed = state.borrow_mut();
        borrowed.routes.clear_to(Route::Shelf);
    }
    sync_route_projection(state, window);
    refresh_shelf_view(state, window, &query);
}

pub(crate) fn back_home(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let query = window.get_shelf_query().to_string();
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() == Route::Home {
            borrowed.routes.back();
        } else {
            borrowed.routes.clear_to(Route::Shelf);
        }
    }
    sync_route_projection(state, window);
    if state.borrow().routes.current() == Route::Shelf {
        refresh_shelf_view(state, window, &query);
    }
}
