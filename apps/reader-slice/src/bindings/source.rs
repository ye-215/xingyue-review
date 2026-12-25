use crate::form_state::{PendingConfirm, SourceFormBaseline, SourceNavAction};
use crate::navigation::Route;
use crate::*;

pub(crate) fn apply_source_snapshot(window: &ReaderSliceWindow, snapshot: &BookSourceState) {
    let items: Vec<SourceItem> = snapshot
        .items
        .iter()
        .map(|item| SourceItem {
            index: item.index,
            title: item.name.clone().into(),
            subtitle: format!("{} · {}", item.source_type_label, item.source_url).into(),
            state: format!(
                "{} · 探索{} · 分组 {}",
                if item.is_enabled {
                    "已启用"
                } else {
                    "已停用"
                },
                if item.is_explore_enabled {
                    "探索开"
                } else {
                    "探索关"
                },
                if item.group_text.is_empty() {
                    "无"
                } else {
                    item.group_text.as_str()
                }
            )
            .into(),
        })
        .collect();
    window.set_sources(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_source_summary(snapshot.summary_text.clone().unwrap_or_default().into());
    window.set_source_error(snapshot.error.clone().unwrap_or_default().into());
}

fn capture_source_baseline(window: &ReaderSliceWindow) -> SourceFormBaseline {
    SourceFormBaseline {
        name: window.get_edit_name().to_string(),
        url: window.get_edit_url().to_string(),
        comment: window.get_edit_comment().to_string(),
        groups: window.get_edit_groups().to_string(),
        enabled: window.get_edit_enabled(),
        explore: window.get_edit_explore(),
    }
}

fn is_source_dirty(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) -> bool {
    let borrowed = state.borrow();
    if !window.get_show_source_editor() {
        return false;
    }
    borrowed
        .source_baseline
        .as_ref()
        .map(|baseline| *baseline != capture_source_baseline(window))
        .unwrap_or(false)
}

fn apply_source_select(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, index: usize) {
    let item = {
        let borrowed = state.borrow();
        borrowed.host.sources().items().get(index).cloned()
    };
    let Some(item) = item else {
        return;
    };
    window.set_editing_index(index as i32);
    window.set_edit_name(item.source.name.clone().into());
    window.set_edit_url(item.source.source_url.clone().into());
    window.set_edit_comment(item.source.comment.clone().into());
    window.set_edit_groups(item.group_names.join(",").into());
    window.set_edit_enabled(item.source.is_enabled);
    window.set_edit_explore(item.source.is_explore_enabled);
    window.set_show_source_editor(true);
    state.borrow_mut().source_baseline = Some(capture_source_baseline(window));
}

/// 统一执行书源编辑导航；未保存修改先弹“放弃修改？”确认（XY-DESIGN-005 §2.2）。
pub(crate) fn apply_source_nav_action(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    action: SourceNavAction,
    confirmed: bool,
) {
    if !confirmed && is_source_dirty(state, window) {
        open_confirm(state, window, PendingConfirm::DiscardSource(action));
        return;
    }
    match action {
        SourceNavAction::Close => {
            state.borrow_mut().source_baseline = None;
            window.set_show_source_editor(false);
            window.set_source_error("".into());
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.routes.current() == Route::Source {
                    borrowed.routes.back();
                } else {
                    borrowed.routes.clear_to(Route::Shelf);
                }
            }
            let route = state.borrow().routes.current();
            if matches!(route, Route::Discover | Route::ExploreBooks) {
                state.borrow_mut().host.explore_mut().load();
                if route == Route::ExploreBooks {
                    let still_visible = {
                        let borrowed = state.borrow();
                        let selected = borrowed.host.explore().state().selected_source_id.clone();
                        selected.is_some_and(|source_id| {
                            borrowed
                                .host
                                .explore()
                                .state()
                                .entries
                                .iter()
                                .any(|entry| entry.source_id == source_id)
                        })
                    };
                    if !still_visible {
                        state
                            .borrow_mut()
                            .routes
                            .replace_all(vec![Route::Shelf, Route::Discover]);
                    }
                }
                apply_explore_state(state, window);
            }
            sync_route_projection(state, window);
            if state.borrow().routes.current() == Route::Shelf {
                let query = window.get_shelf_query().to_string();
                refresh_shelf_view(state, window, &query);
            }
        }
        SourceNavAction::Select(index) => {
            apply_source_select(state, window, index);
        }
        SourceNavAction::CancelEdit => {
            if !confirmed && is_source_dirty(state, window) {
                open_confirm(state, window, PendingConfirm::DiscardSource(action));
                return;
            }
            state.borrow_mut().source_baseline = None;
            window.set_show_source_editor(false);
        }
    }
}

/// 登记书源管理页回调（XY-IMPL-020 R-2c）：进入/返回、导入、选择编辑与保存。
pub(crate) fn install_source_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_sources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let from_reader = state.borrow().routes.current() == Route::Reader;
            let session_error = if from_reader {
                leave_reader_session(&state)
            } else {
                None
            };
            let from_explore = matches!(
                state.borrow().routes.current(),
                Route::Discover | Route::ExploreBooks
            );
            let snapshot = state.borrow_mut().host.sources_mut().load();
            apply_source_snapshot(&window, &snapshot);
            window.set_show_source_editor(false);
            state.borrow_mut().source_baseline = None;
            window.set_source_error("".into());
            if let Some(error) = session_error {
                window.set_source_error(format!("已离开阅读页，但{error}").into());
            }
            if from_explore {
                state.borrow_mut().routes.push(Route::Source);
            } else {
                reset_route_to_shelf(&state, &window);
                state.borrow_mut().routes.push(Route::Source);
            }
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_sources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_source_nav_action(&state, &window, SourceNavAction::Close, false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_import_sources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let json_text = window.get_import_json().to_string();
            let (snapshot, ok) = {
                let mut borrowed = state.borrow_mut();
                let result = {
                    let now = borrowed.host.now_ms();
                    borrowed.host.sources_mut().import_json(&json_text, now)
                };
                let snapshot = borrowed.host.sources().snapshot();
                (snapshot, result.is_ok())
            };
            apply_source_snapshot(&window, &snapshot);
            if ok {
                window.set_import_json("".into());
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_select_source(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = index.max(0) as usize;
            apply_source_nav_action(&state, &window, SourceNavAction::Select(index), false);
        });
    }

    {
        let ui_weak = window.as_weak();
        window.on_toggle_edit_enabled(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let next = !window.get_edit_enabled();
            window.set_edit_enabled(next);
        });
    }

    {
        let ui_weak = window.as_weak();
        window.on_toggle_edit_explore(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let next = !window.get_edit_explore();
            window.set_edit_explore(next);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_save_source(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = window.get_editing_index();
            let source_id = {
                let borrowed = state.borrow();
                borrowed
                    .host
                    .sources()
                    .items()
                    .get(index.max(0) as usize)
                    .map(|item| item.source.id.clone())
            };
            let Some(source_id) = source_id else {
                window.set_source_error("请选择要编辑的书源".into());
                return;
            };
            let edit = BookSourceEdit {
                source_id,
                name: window.get_edit_name().to_string(),
                source_url: window.get_edit_url().to_string(),
                comment: window.get_edit_comment().to_string(),
                is_enabled: window.get_edit_enabled(),
                is_explore_enabled: window.get_edit_explore(),
                group_names: window
                    .get_edit_groups()
                    .to_string()
                    .split([',', '，'])
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect(),
            };
            let (snapshot, ok) = {
                let mut borrowed = state.borrow_mut();
                let result = {
                    let now = borrowed.host.now_ms();
                    borrowed.host.sources_mut().update_source(&edit, now)
                };
                let snapshot = borrowed.host.sources().snapshot();
                (snapshot, result.is_ok())
            };
            apply_source_snapshot(&window, &snapshot);
            if ok {
                state.borrow_mut().source_baseline = None;
                window.set_show_source_editor(false);
                window.set_source_error("".into());
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_cancel_source_edit(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_source_nav_action(&state, &window, SourceNavAction::CancelEdit, false);
        });
    }
}
