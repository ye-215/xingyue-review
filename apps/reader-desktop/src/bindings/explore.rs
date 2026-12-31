use crate::async_tasks::RequestGenerations;
use xy_reader_app::{safe_error_text, ExploreSourceEdit, ReadingError};
use xy_reader_app::{ExploreBooksState, ExploreState, ExploreStatus};

use super::explore_projection::{category_message, status_code};
use crate::form_state::{ExploreExitAction, ExploreFormBaseline, PendingConfirm};
use crate::navigation::{is_wide_layout, DetailOrigin, Route};
use crate::*;
use xy_reader_app::ExploreBookPage;
use xy_reader_app::ExploreCategory;

mod callbacks;
mod editor;
mod models;
mod spawn;

pub(crate) use callbacks::install_explore_callbacks;
use editor::{
    close_explore_editor, is_explore_form_dirty, open_explore_editor,
    refresh_source_after_pin_error, save_explore_editor,
};
use models::{apply_models_to_ui, ExploreFeatureView};
use spawn::{begin_source_selection, spawn_books_load, spawn_categories_load};

const EXPLORE_PAGE_SIZE: u32 = 20;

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

pub(crate) fn sync_explore_ui_layout(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    window
        .global::<ExploreUi>()
        .set_layout_class(state.borrow().layout_class.code());
}
