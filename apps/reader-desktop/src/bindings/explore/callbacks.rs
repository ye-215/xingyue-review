use super::*;

/// 登记发现页全局 ExploreUi 回调。
pub(crate) fn install_explore_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_navigate_discover(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_discover_view(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_close_discover(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if window.global::<ExploreUi>().get_edit_visible() {
                resume_explore_exit(&state, &window, ExploreExitAction::CloseDiscover, false);
                return;
            }
            reset_route_to_shelf(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_retry_entries(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.explore_mut().load();
            apply_explore_state(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_search_submit(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = window
                .global::<ExploreUi>()
                .get_discover_search_query()
                .to_string();
            open_search_from_discover(&state, &window, &query);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_select_group(move |group| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let filter = if group.as_str() == "全部" {
                None
            } else {
                Some(group.to_string())
            };
            state
                .borrow_mut()
                .host
                .explore_mut()
                .set_group_filter(filter);
            apply_explore_state(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_toggle_source(move |source_id| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let next = {
                    let mut borrowed = state.borrow_mut();
                    let result = borrowed
                        .host
                        .explore_mut()
                        .begin_toggle_source(source_id.as_str());
                    if result.is_none() {
                        RequestGenerations::next(&mut borrowed.generations.explore_books);
                    }
                    result
                };
                if let Some((need_categories, cached_first)) = next {
                    if need_categories {
                        spawn_categories_load(&state, &window, source_id.to_string(), false);
                    } else if let Some(category_key) = cached_first {
                        spawn_books_load(
                            &state,
                            &window,
                            source_id.to_string(),
                            category_key,
                            1,
                            false,
                            false,
                        );
                    }
                }
                apply_explore_state(&state, &window);
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_select_source(move |source_id| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                begin_source_selection(&state, &window, source_id.as_str());
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_refresh_source(move |source_id| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let (books_refresh, category_key) = {
                    let mut borrowed = state.borrow_mut();
                    let books_refresh = borrowed
                        .host
                        .explore_mut()
                        .begin_refresh_source(source_id.as_str())
                        .unwrap_or(false);
                    let category_key = borrowed
                        .host
                        .explore()
                        .snapshot()
                        .selected_category_key
                        .clone();
                    (books_refresh, category_key)
                };
                spawn_categories_load(&state, &window, source_id.to_string(), true);
                if books_refresh {
                    if let Some(category_key) = category_key {
                        spawn_books_load(
                            &state,
                            &window,
                            source_id.to_string(),
                            category_key,
                            1,
                            false,
                            true,
                        );
                    }
                }
                apply_explore_state(&state, &window);
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_pin_source(move |source_id, pinned| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let result = state
                    .borrow_mut()
                    .host
                    .explore_mut()
                    .set_pinned(source_id.as_str(), pinned);
                refresh_source_after_pin_error(&state, &window, result);
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_edit_source(move |source_id| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                open_explore_editor(&state, &window, source_id.as_str());
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_open_category(move |source_id, category_key| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                open_explore_books(&state, &window, source_id.as_str(), category_key.as_str());
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_open_sources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if window.global::<ExploreUi>().get_edit_visible() {
                resume_explore_exit(&state, &window, ExploreExitAction::OpenSources, false);
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                borrowed.explore_editing_source_id = None;
                borrowed.explore_form_baseline = None;
            }
            window.invoke_open_sources();
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_refresh_books(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let target = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.explore_mut().begin_refresh_books()
            };
            if let Some((source_id, category_key)) = target {
                spawn_books_load(&state, &window, source_id, category_key, 1, false, true);
            }
            apply_explore_state(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_load_more(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let target = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.explore_mut().begin_load_more_books()
            };
            if let Some((source_id, category_key, page)) = target {
                spawn_books_load(&state, &window, source_id, category_key, page, true, false);
            }
            apply_explore_state(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_retry_books(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let target = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.explore_mut().begin_refresh_books()
            };
            if let Some((source_id, category_key)) = target {
                spawn_books_load(&state, &window, source_id, category_key, 1, false, true);
            }
            apply_explore_state(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_load_more_entries(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.explore_mut().load_more_entries();
            apply_explore_state(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_open_book(move |detail_key| {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                open_explore_book(&state, &window, detail_key.as_str());
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_close_explore_books(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                close_explore_books(&state, &window);
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_save_source_edit(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            save_explore_editor(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.global::<ExploreUi>().on_cancel_source_edit(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            resume_explore_exit(&state, &window, ExploreExitAction::CancelEdit, false);
        });
    }
    {
        let ui_weak = window.as_weak();
        window
            .global::<ExploreUi>()
            .on_toggle_edit_explore(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                let ui = window.global::<ExploreUi>();
                let next = !ui.get_edit_explore();
                ui.set_edit_explore(next);
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        // XY-SPEC-003 v2.3：视图模式由 Binder 持有；切换后按新列数重新分行投影。
        window.global::<ExploreUi>().on_toggle_books_view(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.explore_grid_view = !borrowed.explore_grid_view;
            }
            apply_explore_state(&state, &window);
        });
    }
}
