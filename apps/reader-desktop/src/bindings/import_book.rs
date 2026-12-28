use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;
use xy_reader_app::BookImportState;

fn apply_import_feedback(window: &ReaderSliceWindow, snapshot: &BookImportState) {
    window.set_import_message(snapshot.message.clone().unwrap_or_default().into());
    window.set_import_error(snapshot.error.clone().unwrap_or_default().into());
}

fn set_import_busy(window: &ReaderSliceWindow, busy: bool) {
    window.global::<SearchUi>().set_import_busy(busy);
}

/// 登记导入页回调（XY-IMPL-020 R-2c / P4 GAP-046）：本地 TXT 与网络地址导入后台化。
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
            let (busy, snapshot) = {
                let mut borrowed = state.borrow_mut();
                if !borrowed.import_busy {
                    borrowed.host.import_mut().clear_message();
                    window.set_import_txt_path("".into());
                    window.set_import_book_url("".into());
                }
                (borrowed.import_busy, borrowed.host.import().snapshot())
            };
            apply_import_feedback(&window, &snapshot);
            set_import_busy(&window, busy);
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
            let (task, snapshot, token) = {
                let mut borrowed = state.borrow_mut();
                if borrowed.import_busy {
                    return;
                }
                let now = borrowed.host.now_ms();
                let token = RequestGenerations::next(&mut borrowed.generations.import);
                let task = borrowed.host.import_mut().prepare_import_txt(&path, now);
                let snapshot = borrowed.host.import().snapshot();
                borrowed.import_busy = true;
                (task, snapshot, token)
            };
            apply_import_feedback(&window, &snapshot);
            set_import_busy(&window, true);
            let spawned = state.borrow().tasks.spawn(
                move || task.run(),
                move |result, state, window| {
                    let (snapshot, accepted, applied) = {
                        let mut borrowed = state.borrow_mut();
                        if borrowed.generations.import != token {
                            return;
                        }
                        borrowed.import_busy = false;
                        let accepted = result.is_ok();
                        let snapshot = borrowed.host.import_mut().apply_import_txt_result(&result);
                        (snapshot, accepted, true)
                    };
                    if !applied {
                        return;
                    }
                    set_import_busy(window, false);
                    let query = window.get_shelf_query().to_string();
                    refresh_shelf_view(state, window, &query);
                    if state.borrow().routes.current() == Route::Import {
                        if accepted {
                            let message = snapshot.message.clone().unwrap_or_default();
                            if !message.is_empty() {
                                window.set_app_toast(message.into());
                            }
                            window.set_import_txt_path("".into());
                            window.set_import_book_url("".into());
                            state.borrow_mut().host.import_mut().clear_message();
                            reset_route_to_shelf(state, window);
                        } else {
                            apply_import_feedback(window, &snapshot);
                        }
                    }
                },
            );
            if !spawned {
                let snapshot = {
                    let mut borrowed = state.borrow_mut();
                    borrowed.import_busy = false;
                    borrowed
                        .host
                        .import_mut()
                        .fail_task("导入任务暂不可用，请稍后重试")
                };
                set_import_busy(&window, false);
                apply_import_feedback(&window, &snapshot);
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
            let (task, snapshot, token) = {
                let mut borrowed = state.borrow_mut();
                if borrowed.import_busy {
                    return;
                }
                let now = borrowed.host.now_ms();
                let token = RequestGenerations::next(&mut borrowed.generations.import);
                let task = borrowed.host.import_mut().prepare_add_by_url(&url, now);
                let snapshot = borrowed.host.import().snapshot();
                borrowed.import_busy = true;
                (task, snapshot, token)
            };
            apply_import_feedback(&window, &snapshot);
            set_import_busy(&window, true);
            let spawned = state.borrow().tasks.spawn(
                move || task.run(),
                move |result, state, window| {
                    let (snapshot, accepted) = {
                        let mut borrowed = state.borrow_mut();
                        if borrowed.generations.import != token {
                            return;
                        }
                        borrowed.import_busy = false;
                        let accepted = result.is_ok();
                        let snapshot = borrowed.host.import_mut().apply_add_by_url_result(&result);
                        (snapshot, accepted)
                    };
                    set_import_busy(window, false);
                    let query = window.get_shelf_query().to_string();
                    refresh_shelf_view(state, window, &query);
                    if state.borrow().routes.current() == Route::Import {
                        if accepted {
                            let message = snapshot.message.clone().unwrap_or_default();
                            if !message.is_empty() {
                                window.set_app_toast(message.into());
                            }
                            window.set_import_txt_path("".into());
                            window.set_import_book_url("".into());
                            state.borrow_mut().host.import_mut().clear_message();
                            reset_route_to_shelf(state, window);
                        } else {
                            apply_import_feedback(window, &snapshot);
                        }
                    }
                },
            );
            if !spawned {
                let snapshot = {
                    let mut borrowed = state.borrow_mut();
                    borrowed.import_busy = false;
                    borrowed
                        .host
                        .import_mut()
                        .fail_task("添加书籍任务暂不可用，请稍后重试")
                };
                set_import_busy(&window, false);
                apply_import_feedback(&window, &snapshot);
            }
        });
    }
}
