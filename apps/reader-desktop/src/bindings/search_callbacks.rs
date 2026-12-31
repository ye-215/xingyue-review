use crate::async_tasks::RequestGenerations;
use crate::navigation::{DetailOrigin, Route};
use crate::*;

use super::search::{
    clear_search_detail, continue_search, execute_search, open_search_view, pause_search,
    refresh_search_projection, search_group_options, stop_search,
};

/// 登记搜索页回调和搜索历史/精确搜索/分组筛选回调。
pub(crate) fn install_search_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_search_view(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = window.get_shelf_query().to_string();
            {
                let mut borrowed = state.borrow_mut();
                RequestGenerations::next(&mut borrowed.generations.search);
                borrowed.host.search_mut().cancel_search_session();
                borrowed.search_started_at = None;
                borrowed.search_detail = false;
                borrowed.detail_origin = None;
                if borrowed.routes.current() == Route::Search {
                    borrowed.routes.back();
                } else {
                    borrowed.routes.clear_to(Route::Shelf);
                }
            }
            let route = state.borrow().routes.current();
            if matches!(route, Route::Discover | Route::ExploreBooks) {
                apply_explore_state(&state, &window);
            }
            sync_route_projection(&state, &window);
            if route == Route::Shelf {
                refresh_shelf_view(&state, &window, &query);
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_run_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = window.get_search_query().to_string();
            execute_search(&state, &window, &query);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<SearchUi>().on_pause_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            pause_search(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<SearchUi>().on_continue_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            continue_search(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<SearchUi>().on_stop_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            stop_search(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_select_search_result(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let detail_key = {
                let borrowed = state.borrow();
                borrowed
                    .search_detail_keys
                    .get(index.max(0) as usize)
                    .cloned()
            };
            let Some(detail_key) = detail_key else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.search_detail = false;
                if borrowed.routes.current() == Route::Search {
                    borrowed.routes.push(Route::BookDetail);
                } else {
                    borrowed.routes.replace(Route::BookDetail);
                }
            }
            load_detail_key(&state, &window, &detail_key, DetailOrigin::Search);
            window.set_detail_back_label("← 搜索".into());
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<SearchUi>().on_toggle_exact_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.search_exact = !borrowed.search_exact;
                refresh_search_projection(&mut borrowed, &window);
            }
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<SearchUi>()
            .on_select_search_group(move |group| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let group = group.to_string();
                {
                    let mut borrowed = state.borrow_mut();
                    if !search_group_options(&borrowed)
                        .iter()
                        .any(|item| item == &group)
                    {
                        return;
                    }
                    borrowed.search_group = group;
                    refresh_search_projection(&mut borrowed, &window);
                }
                sync_route_projection(&state, &window);
            });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<SearchUi>()
            .on_use_search_history(move |entry| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                window.set_search_query(entry.into());
                let query = window.get_search_query().to_string();
                execute_search(&state, &window, &query);
            });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<SearchUi>()
            .on_clear_search_history(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let mut borrowed = state.borrow_mut();
                borrowed.search_history.clear();
                refresh_search_projection(&mut borrowed, &window);
            });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<SearchUi>().on_clear_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                RequestGenerations::next(&mut borrowed.generations.search);
                borrowed.host.search_mut().reset();
                borrowed.search_started_at = None;
                borrowed.search_detail_keys.clear();
                borrowed.search_all_results.clear();
                clear_search_detail(&mut borrowed, &window);
                window.set_search_query("".into());
                refresh_search_projection(&mut borrowed, &window);
            }
            sync_route_projection(&state, &window);
            let next = window.get_search_focus_tick().saturating_add(1);
            window.set_search_focus_tick(next);
        });
    }
}
