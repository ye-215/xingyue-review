use crate::async_tasks::RequestGenerations;
use xy_reader_app::{safe_error_text, ExploreSourceEdit, ReadingError};
use xy_reader_app::{ExploreBooksState, ExploreState, ExploreStatus};

use super::explore_projection::{category_message, status_code};
use crate::form_state::{ExploreExitAction, ExploreFormBaseline, PendingConfirm};
use crate::navigation::{is_wide_layout, DetailOrigin, Route};
use crate::*;
use xy_reader_app::ExploreBookPage;
use xy_reader_app::ExploreCategory;

const EXPLORE_PAGE_SIZE: u32 = 20;

fn apply_models_to_ui(
    window: &ReaderSliceWindow,
    app_state: &Rc<RefCell<AppState>>,
    snapshot: &ExploreState,
    feature_state: &ExploreFeatureView,
) {
    let ui = window.global::<ExploreUi>();
    ui.set_layout_class(feature_state.layout_class);

    let groups: Vec<ExploreGroupItem> = feature_state
        .group_options
        .iter()
        .map(|name| ExploreGroupItem {
            name: name.clone().into(),
            is_selected: if name == "全部" {
                snapshot.group_filter.is_none()
            } else {
                snapshot.group_filter.as_deref() == Some(name.as_str())
            },
        })
        .collect();
    ui.set_groups(slint::ModelRc::new(slint::VecModel::from(groups)));

    let selected_source = snapshot.selected_source_id.as_deref().unwrap_or("");
    let selected_category = snapshot.selected_category_key.as_deref().unwrap_or("");
    let entries: Vec<ExploreEntryItem> = feature_state
        .visible_entries
        .iter()
        .map(|entry| {
            let categories = snapshot
                .categories_by_source
                .get(&entry.source_id)
                .cloned()
                .unwrap_or_default();
            let categories_status = snapshot
                .categories_status_by_source
                .get(&entry.source_id)
                .copied()
                .unwrap_or(ExploreStatus::Idle);
            let category_items: Vec<ExploreCategoryItem> = categories
                .iter()
                .map(|category| ExploreCategoryItem {
                    source_id: entry.source_id.clone().into(),
                    category_key: category.category_key.clone().into(),
                    title: category.title.clone().into(),
                    is_selected: selected_source == entry.source_id
                        && selected_category == category.category_key,
                })
                .collect();
            ExploreEntryItem {
                source_id: entry.source_id.clone().into(),
                name: entry.name.clone().into(),
                type_label: entry.source_type.label().into(),
                group_text: if entry.group_names.is_empty() {
                    "未分组".into()
                } else {
                    entry.group_names.join(" / ").into()
                },
                is_pinned: entry.is_pinned,
                is_expanded: snapshot.expanded_source_ids.contains(&entry.source_id),
                is_selected: selected_source == entry.source_id,
                categories: slint::ModelRc::new(slint::VecModel::from(category_items)),
                categories_message: category_message(
                    categories_status,
                    categories.len() > 0,
                    snapshot.error.as_deref().unwrap_or_default(),
                )
                .into(),
                categories_status: status_code(categories_status).into(),
            }
        })
        .collect();
    ui.set_entries(slint::ModelRc::new(slint::VecModel::from(entries)));
    ui.set_entries_status(status_code(snapshot.entries_status).into());
    ui.set_entries_error(snapshot.error.clone().unwrap_or_default().into());
    ui.set_entries_message(snapshot.message.clone().unwrap_or_default().into());
    ui.set_entries_stale(snapshot.stale);
    ui.set_entries_total(feature_state.entries_total.min(i32::MAX as usize) as i32);
    ui.set_selected_source_id(selected_source.into());

    let selected_entry = snapshot
        .entries
        .iter()
        .find(|entry| entry.source_id == selected_source);
    let selected_name = selected_entry
        .map(|entry| entry.name.clone())
        .unwrap_or_default();
    ui.set_selected_source_name(selected_name.clone().into());

    let selected_categories = snapshot
        .categories_by_source
        .get(selected_source)
        .cloned()
        .unwrap_or_default();
    let selected_category_items: Vec<ExploreCategoryItem> = selected_categories
        .iter()
        .map(|category| ExploreCategoryItem {
            source_id: selected_source.to_string().into(),
            category_key: category.category_key.clone().into(),
            title: category.title.clone().into(),
            is_selected: selected_category == category.category_key,
        })
        .collect();
    ui.set_selected_categories(slint::ModelRc::new(slint::VecModel::from(
        selected_category_items,
    )));
    let selected_categories_status = if selected_source.is_empty() {
        ExploreStatus::Idle
    } else {
        snapshot
            .categories_status_by_source
            .get(selected_source)
            .copied()
            .unwrap_or(ExploreStatus::Idle)
    };
    ui.set_selected_categories_status(status_code(selected_categories_status).into());
    ui.set_selected_categories_message(
        if selected_source.is_empty() {
            String::new()
        } else {
            category_message(
                selected_categories_status,
                selected_categories.len() > 0,
                snapshot.error.as_deref().unwrap_or_default(),
            )
        }
        .into(),
    );
    let selected_category_title = selected_categories
        .iter()
        .find(|category| category.category_key == selected_category)
        .map(|category| category.title.clone())
        .unwrap_or_default();
    ui.set_selected_category_title(selected_category_title.clone().into());

    let books: Option<&ExploreBooksState> = feature_state.selected_books.as_ref();
    let book_items: Vec<ExploreBookItem> = books
        .map(|books_state| {
            super::explore_cover::book_items(&mut app_state.borrow_mut(), books_state)
        })
        .unwrap_or_default();
    ui.set_books(slint::ModelRc::new(slint::VecModel::from(book_items)));
    let books_status = snapshot.books_status;
    ui.set_books_status(status_code(books_status).into());
    ui.set_books_message(snapshot.error.clone().unwrap_or_default().into());
    ui.set_books_source_name(selected_name.into());
    ui.set_books_title(
        if selected_source.is_empty() || selected_category.is_empty() {
            "发现 / 书单".to_string()
        } else if selected_category_title.is_empty() {
            format!("发现 / {selected_category}")
        } else {
            format!("发现 / {selected_category_title}")
        }
        .into(),
    );
    ui.set_books_has_more(books.map(|state| state.has_more).unwrap_or(false));
    ui.set_books_loading_more(
        books_status == ExploreStatus::Loading
            && books.is_some_and(|state| !state.items.is_empty()),
    );
    ui.set_books_page_label(
        books
            .map(|state| {
                let mut label = format!(
                    "第 {} 页 · 已加载 {} 本",
                    state.loaded_page,
                    state.items.len()
                );
                if state.has_more {
                    label.push_str(" · 可加载更多");
                }
                label
            })
            .unwrap_or_default()
            .into(),
    );
}

struct ExploreFeatureView {
    layout_class: i32,
    group_options: Vec<String>,
    visible_entries: Vec<xy_reader_app::ExploreEntry>,
    entries_total: usize,
    selected_books: Option<ExploreBooksState>,
}

/// 把 ExploreFeature 快照投影到 ExploreUi；只读 Host，不改业务状态。
pub(crate) fn apply_explore_state(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (snapshot, view) = {
        let borrowed = state.borrow();
        let feature = borrowed.host.explore();
        let snapshot = feature.snapshot();
        let view = ExploreFeatureView {
            layout_class: borrowed.layout_class.code(),
            group_options: feature.group_options(),
            visible_entries: feature.visible_entries(),
            entries_total: feature.visible_entry_total(),
            selected_books: feature.selected_books().cloned(),
        };
        (snapshot, view)
    };
    apply_models_to_ui(window, state, &snapshot, &view);
    super::explore_cover::schedule_if_visible(state, window);
}

fn spawn_categories_load(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: String,
    force_refresh: bool,
) {
    let repo = state.borrow().host.explore().repository();
    let token = {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.explore_categories)
    };
    let src_job = source_id.clone();
    let source_error = source_id.clone();
    let job_repo = repo.clone();
    let spawned = state.borrow().tasks.spawn(
        move || job_repo.load_categories(&src_job, force_refresh),
        move |result: Result<Vec<ExploreCategory>, ReadingError>,
              state: &Rc<RefCell<AppState>>,
              window: &ReaderSliceWindow| {
            if state.borrow().generations.explore_categories != token {
                return;
            }
            let auto = {
                let mut borrowed = state.borrow_mut();
                borrowed
                    .host
                    .explore_mut()
                    .finish_categories(&source_id, result)
            };
            if let Some(category_key) = auto {
                spawn_books_load(
                    state,
                    window,
                    source_id.clone(),
                    category_key,
                    1,
                    false,
                    false,
                );
            }
            apply_explore_state(state, window);
        },
    );
    if !spawned {
        let mut borrowed = state.borrow_mut();
        borrowed.host.explore_mut().finish_categories(
            &source_error,
            Err(ReadingError::InvalidInput(
                "后台任务繁忙，请稍后重试".into(),
            )),
        );
        drop(borrowed);
        apply_explore_state(state, window);
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_books_load(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: String,
    category_key: String,
    page: u32,
    append: bool,
    force_refresh: bool,
) {
    let repo = state.borrow().host.explore().repository();
    let token = {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.explore_books)
    };
    let src_job = source_id.clone();
    let cat_job = category_key.clone();
    let source_error = source_id.clone();
    let category_error = category_key.clone();
    let spawned = state.borrow().tasks.spawn(
        move || repo.load_books(&src_job, &cat_job, page, EXPLORE_PAGE_SIZE, force_refresh),
        move |result: Result<ExploreBookPage, ReadingError>,
              state: &Rc<RefCell<AppState>>,
              window: &ReaderSliceWindow| {
            if state.borrow().generations.explore_books != token {
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                borrowed.host.explore_mut().finish_books(
                    &source_id,
                    &category_key,
                    page,
                    append,
                    result,
                );
            }
            apply_explore_state(state, window);
        },
    );
    if !spawned {
        let mut borrowed = state.borrow_mut();
        borrowed.host.explore_mut().finish_books(
            &source_error,
            &category_error,
            page,
            append,
            Err(ReadingError::InvalidInput(
                "后台任务繁忙，请稍后重试".into(),
            )),
        );
        drop(borrowed);
        apply_explore_state(state, window);
    }
}

fn begin_source_selection(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: &str,
) {
    let (need_categories, cached_first) = {
        let mut borrowed = state.borrow_mut();
        // 换源时作废旧书单加载结果。
        RequestGenerations::next(&mut borrowed.generations.explore_books);
        borrowed.host.explore_mut().begin_select_source(source_id)
    };
    if need_categories {
        spawn_categories_load(state, window, source_id.to_string(), false);
    } else if let Some(category_key) = cached_first {
        spawn_books_load(
            state,
            window,
            source_id.to_string(),
            category_key,
            1,
            false,
            false,
        );
    }
    apply_explore_state(state, window);
}

/// Discover 根页返回：编辑未保存时走确认框，否则清栈回书架。
pub(crate) fn close_discover_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    if window.global::<ExploreUi>().get_edit_visible() {
        resume_explore_exit(state, window, ExploreExitAction::CloseDiscover, false);
    } else {
        reset_route_to_shelf(state, window);
    }
}

pub(crate) fn open_discover_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let session_error = if state.borrow().routes.current() == Route::Reader {
        leave_reader_session(state)
    } else {
        None
    };
    {
        let mut borrowed = state.borrow_mut();
        borrowed.routes.clear_to(Route::Shelf);
        borrowed.routes.push(Route::Discover);
        borrowed.search_detail = false;
        borrowed.detail_origin = None;
        borrowed.explore_editing_source_id = None;
        borrowed.explore_form_baseline = None;
        borrowed.host.explore_mut().load();
    }
    {
        let ui = window.global::<ExploreUi>();
        ui.set_edit_visible(false);
        ui.set_edit_error("".into());
        ui.set_discover_search_error("".into());
    }
    apply_explore_state(state, window);
    if let Some(error) = session_error {
        window
            .global::<ExploreUi>()
            .set_entries_error(format!("已离开阅读页，但{error}").into());
    }
    sync_route_projection(state, window);
}

pub(crate) fn open_explore_books(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: &str,
    category_key: &str,
) {
    let need_books;
    {
        let mut borrowed = state.borrow_mut();
        need_books = borrowed
            .host
            .explore_mut()
            .begin_select_category(source_id, category_key, false)
            .is_some();
        if is_wide_layout(borrowed.layout_class.code()) {
            // Expanded+：分类书单在当前 Discover 右栏加载，不推入独立书单页（Phase 3）。
            if borrowed.routes.current() == Route::ExploreBooks {
                borrowed.routes.replace(Route::Discover);
            } else if borrowed.routes.current() != Route::Discover {
                borrowed
                    .routes
                    .replace_all(vec![Route::Shelf, Route::Discover]);
            }
        } else if borrowed.routes.current() == Route::ExploreBooks {
            borrowed.routes.replace(Route::ExploreBooks);
        } else if borrowed.routes.current() == Route::Discover {
            borrowed.routes.push(Route::ExploreBooks);
        } else {
            borrowed
                .routes
                .replace_all(vec![Route::Shelf, Route::Discover, Route::ExploreBooks]);
        }
        borrowed.search_detail = false;
        borrowed.detail_origin = None;
    }
    if need_books {
        spawn_books_load(
            state,
            window,
            source_id.to_string(),
            category_key.to_string(),
            1,
            false,
            false,
        );
    }
    apply_explore_state(state, window);
    sync_route_projection(state, window);
}

pub(crate) fn close_explore_books(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() == Route::ExploreBooks {
            borrowed.routes.back();
        }
        if borrowed.routes.current() != Route::Discover {
            borrowed
                .routes
                .replace_all(vec![Route::Shelf, Route::Discover]);
        }
    }
    apply_explore_state(state, window);
    sync_route_projection(state, window);
}

pub(crate) fn open_search_from_discover(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    query: &str,
) {
    let Some(query) = state.borrow().host.explore().open_search(query) else {
        // OBS-008：发现页空关键词不再静默，给出就地提示并停留当前页。
        window
            .global::<ExploreUi>()
            .set_discover_search_error("请输入搜索关键词".into());
        return;
    };
    window
        .global::<ExploreUi>()
        .set_discover_search_error("".into());
    {
        let mut borrowed = state.borrow_mut();
        if !matches!(
            borrowed.routes.current(),
            Route::Discover | Route::ExploreBooks
        ) {
            borrowed
                .routes
                .replace_all(vec![Route::Shelf, Route::Discover]);
        }
        borrowed.routes.push(Route::Search);
        borrowed.search_detail = false;
        borrowed.detail_origin = None;
    }
    execute_search(state, window, &query);
    sync_route_projection(state, window);
}

pub(crate) fn open_explore_book(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    detail_key: &str,
) {
    load_detail_key(state, window, detail_key, DetailOrigin::Discover);
    {
        let mut borrowed = state.borrow_mut();
        borrowed.search_detail = false;
        if is_wide_layout(borrowed.layout_class.code()) {
            // Expanded+：详情从 Discover 右栏书单进入，返回时回到原右栏书单与选中分类。
            borrowed
                .routes
                .replace_all(vec![Route::Shelf, Route::Discover, Route::BookDetail]);
        } else if borrowed.routes.current() == Route::ExploreBooks {
            borrowed.routes.push(Route::BookDetail);
        } else {
            borrowed.routes.replace_all(vec![
                Route::Shelf,
                Route::Discover,
                Route::ExploreBooks,
                Route::BookDetail,
            ]);
        }
    }
    sync_route_projection(state, window);
}

fn explore_form_baseline(window: &ReaderSliceWindow) -> ExploreFormBaseline {
    let ui = window.global::<ExploreUi>();
    ExploreFormBaseline {
        name: ui.get_edit_name().to_string(),
        comment: ui.get_edit_comment().to_string(),
        groups: ui.get_edit_groups().to_string(),
        explore: ui.get_edit_explore(),
    }
}

fn is_explore_form_dirty(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) -> bool {
    if !window.global::<ExploreUi>().get_edit_visible() {
        return false;
    }
    state
        .borrow()
        .explore_form_baseline
        .as_ref()
        .is_some_and(|baseline| *baseline != explore_form_baseline(window))
}

fn close_explore_editor(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.explore_editing_source_id = None;
        borrowed.explore_form_baseline = None;
    }
    let ui = window.global::<ExploreUi>();
    ui.set_edit_visible(false);
    ui.set_edit_error("".into());
}

fn open_explore_editor(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, source_id: &str) {
    let entry = {
        let borrowed = state.borrow();
        borrowed
            .host
            .explore()
            .state()
            .entries
            .iter()
            .find(|entry| entry.source_id == source_id)
            .cloned()
    };
    let Some(entry) = entry else {
        window
            .global::<ExploreUi>()
            .set_entries_error("发现源不存在或已不可用".into());
        return;
    };
    state.borrow_mut().explore_editing_source_id = Some(entry.source_id.clone());
    {
        let ui = window.global::<ExploreUi>();
        ui.set_edit_source_id(entry.source_id.clone().into());
        ui.set_edit_name(entry.name.clone().into());
        ui.set_edit_comment(entry.comment.clone().into());
        ui.set_edit_groups(entry.group_names.join(", ").into());
        ui.set_edit_explore(entry.is_explore_enabled);
        ui.set_edit_error("".into());
        ui.set_edit_visible(true);
    }
    state.borrow_mut().explore_form_baseline = Some(explore_form_baseline(window));
}

fn save_explore_editor(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let ui = window.global::<ExploreUi>();
    let source_id = ui.get_edit_source_id().to_string();
    let edit = ExploreSourceEdit {
        source_id: source_id.clone(),
        name: ui.get_edit_name().to_string(),
        comment: ui.get_edit_comment().to_string(),
        group_names: ui
            .get_edit_groups()
            .to_string()
            .split([',', '，'])
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .collect(),
        is_explore_enabled: ui.get_edit_explore(),
    };
    let result = {
        let mut borrowed = state.borrow_mut();
        let now = borrowed.host.now_ms();
        borrowed.host.explore_mut().update_source(&edit, now)
    };
    match result {
        Ok(()) => {
            close_explore_editor(state, window);
            apply_explore_state(state, window);
        }
        Err(error) => {
            window
                .global::<ExploreUi>()
                .set_edit_error(safe_error_text(&error, "保存发现源失败，请稍后重试").into());
        }
    }
}

pub(crate) fn resume_explore_exit(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    action: ExploreExitAction,
    confirmed: bool,
) {
    if !confirmed && is_explore_form_dirty(state, window) {
        open_confirm(state, window, PendingConfirm::DiscardExploreSource(action));
        return;
    }
    close_explore_editor(state, window);
    match action {
        ExploreExitAction::CancelEdit => {}
        ExploreExitAction::OpenSources => {
            {
                let mut borrowed = state.borrow_mut();
                borrowed.explore_editing_source_id = None;
                borrowed.explore_form_baseline = None;
            }
            window.invoke_open_sources();
        }
        ExploreExitAction::CloseDiscover => reset_route_to_shelf(state, window),
    }
}

fn refresh_source_after_pin_error(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    result: Result<(), ReadingError>,
) {
    if let Err(error) = result {
        window
            .global::<ExploreUi>()
            .set_entries_error(safe_error_text(&error, "更新置顶状态失败，请稍后重试").into());
    }
    apply_explore_state(state, window);
    sync_route_projection(state, window);
}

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
}

pub(crate) fn sync_explore_ui_layout(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    window
        .global::<ExploreUi>()
        .set_layout_class(state.borrow().layout_class.code());
}
