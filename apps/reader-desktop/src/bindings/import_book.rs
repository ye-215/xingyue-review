use crate::navigation::Route;
use crate::*;

/// 登记导入页回调（XY-IMPL-020 R-2c）：本地 TXT 与网络地址导入。
pub(crate) fn install_import_book_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_import(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.import_mut().clear_message();
            window.set_import_message("".into());
            window.set_import_error("".into());
            window.set_import_txt_path("".into());
            window.set_import_book_url("".into());
            reset_route_to_shelf(&state, &window);
            state.borrow_mut().routes.push(Route::Import);
            window.set_current_route(Route::Import.code());
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_import(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            reset_route_to_shelf(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_import_local_txt(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let path = window.get_import_txt_path().to_string();
            let now = state.borrow().host.now_ms();
            let outcome = state.borrow_mut().host.import_mut().import_txt(&path, now);
            let snapshot = state.borrow().host.import().snapshot();
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            window.set_import_message(snapshot.message.unwrap_or_default().into());
            window.set_import_error(snapshot.error.unwrap_or_default().into());
            if outcome.is_ok() {
                window.set_import_txt_path("".into());
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_add_book_url(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let url = window.get_import_book_url().to_string();
            let now = state.borrow().host.now_ms();
            let outcome = state.borrow_mut().host.import_mut().add_by_url(&url, now);
            let snapshot = state.borrow().host.import().snapshot();
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            window.set_import_message(snapshot.message.unwrap_or_default().into());
            window.set_import_error(snapshot.error.unwrap_or_default().into());
            if outcome.is_ok() {
                window.set_import_book_url("".into());
            }
        });
    }
}
