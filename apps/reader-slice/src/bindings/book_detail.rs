use crate::async_tasks::RequestGenerations;
use crate::navigation::{DetailOrigin, Route};
use crate::*;

pub(crate) fn clear_detail_view(window: &ReaderSliceWindow) {
    window.set_detail_message("".into());
    window.set_detail_failed(false);
    window.set_detail_error_text("".into());
    window.set_detail_title("".into());
    window.set_detail_subtitle("".into());
    window.set_detail_intro("".into());
    window.set_detail_chapters("".into());
    window.set_detail_added(false);
    window.set_detail_group("".into());
}

/// 按 detail_key 载入详情（搜索/重启恢复/前进共用）；不改路由与返回栈。
pub(crate) fn load_detail_key(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    detail_key: &str,
    origin: DetailOrigin,
) {
    let (token, task) = {
        let mut borrowed = state.borrow_mut();
        let token = RequestGenerations::next(&mut borrowed.generations.detail_load);
        RequestGenerations::next(&mut borrowed.generations.detail_catalog);
        let task = borrowed.host.detail_mut().prepare_load(detail_key);
        borrowed.detail_key = Some(detail_key.to_string());
        borrowed.detail_book_id = None;
        borrowed.detail_from_home = matches!(origin, DetailOrigin::Home);
        borrowed.detail_origin = Some(origin);
        (token, task)
    };
    clear_detail_view(window);
    window.set_detail_message("正在加载详情…".into());
    let requested_key = detail_key.to_string();
    state.borrow().tasks.spawn(
        move || task.run(),
        move |result, state, window| {
            let mut borrowed = state.borrow_mut();
            if borrowed.generations.detail_load != token
                || borrowed.detail_key.as_deref() != Some(requested_key.as_str())
            {
                return;
            }
            borrowed.host.detail_mut().apply_load_result(result);
            let mut added = false;
            let mut book_id = None;
            apply_detail_state(window, borrowed.host.detail(), &mut added, &mut book_id);
            if let Some(book_id) = book_id {
                borrowed.detail_book_id = Some(book_id);
            }
        },
    );
}

/// 按本地书架 book_id 载入详情（首页记录/重启恢复）。
pub(crate) fn load_detail_for_book(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    book_id: &str,
    origin: DetailOrigin,
) {
    {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.detail_load);
        RequestGenerations::next(&mut borrowed.generations.detail_catalog);
        borrowed.host.detail_mut().load_for_book(book_id);
        borrowed.detail_key = None;
        borrowed.detail_book_id = Some(book_id.to_string());
        borrowed.detail_from_home = matches!(origin, DetailOrigin::Home);
        borrowed.detail_origin = Some(origin);
    }
    clear_detail_view(window);
    let mut added = true;
    let mut detail_book_id = Some(book_id.to_string());
    {
        let borrowed = state.borrow();
        apply_detail_state(
            window,
            borrowed.host.detail(),
            &mut added,
            &mut detail_book_id,
        );
    }
    window.set_detail_added(true);
}

pub(crate) fn apply_detail_state(
    window: &ReaderSliceWindow,
    state: &xy_reader_feature::BookDetailFeature,
    added_flag: &mut bool,
    detail_book_id: &mut Option<String>,
) {
    if let BookDetailState::Ready(detail) = state.state() {
        window.set_detail_title(detail.name.clone().into());
        window.set_detail_subtitle(
            format!(
                "{} · {} · {}",
                detail.author, detail.source_name, detail.book_type
            )
            .into(),
        );
        window.set_detail_intro(
            detail
                .intro
                .clone()
                .unwrap_or_else(|| "暂无简介".into())
                .into(),
        );
        window.set_detail_chapters(
            format!(
                "共 {} 章 · 首章：{}",
                detail.chapters.len(),
                detail
                    .chapters
                    .first()
                    .map(|c| c.title.as_str())
                    .unwrap_or("无")
            )
            .into(),
        );
    } else if let BookDetailState::Error(error) = state.state() {
        let message = format!("加载详情失败：{error}");
        window.set_detail_failed(true);
        window.set_detail_error_text(message.clone().into());
        window.set_detail_message(message.into());
    }

    match state.action() {
        BookDetailActionState::Added(result) => {
            *added_flag = true;
            *detail_book_id = Some(result.book_id.clone());
            window.set_detail_message(
                format!(
                    "{} · 已写入 {} 章",
                    if result.created {
                        "已加入书架"
                    } else {
                        "书籍已在书架，已刷新目录"
                    },
                    result.chapter_count
                )
                .into(),
            );
        }
        BookDetailActionState::Updated(result) => {
            *added_flag = true;
            window.set_detail_message(format!("目录已更新，共 {} 章", result.chapter_count).into());
        }
        BookDetailActionState::Error(error) => {
            window.set_detail_message(format!("操作失败：{error}").into());
        }
        BookDetailActionState::Idle
        | BookDetailActionState::Adding
        | BookDetailActionState::Updating => {}
    }
    window.set_detail_added(*added_flag);
}

/// 登记书籍详情页回调（XY-IMPL-020 R-2c）：返回、加入书架、更新目录、开始阅读。
pub(crate) fn install_book_detail_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_detail(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (origin, wide) = {
                let borrowed = state.borrow();
                (borrowed.detail_origin, borrowed.layout_class.code() >= 2)
            };
            if origin == Some(DetailOrigin::Home) {
                open_home_view(&state, &window);
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                if origin == Some(DetailOrigin::Search)
                    && wide
                    && borrowed.routes.current() == Route::Search
                {
                    // 搜索双栏：只清除右栏选择，保留搜索列表与查询上下文。
                    borrowed.search_detail = false;
                    borrowed.detail_key = None;
                    borrowed.detail_book_id = None;
                    borrowed.detail_origin = None;
                    window.set_search_detail(false);
                    clear_detail_view(&window);
                } else if borrowed.routes.current() == Route::BookDetail {
                    let route = borrowed.routes.back();
                    if origin == Some(DetailOrigin::Search) && route != Route::Search {
                        borrowed
                            .routes
                            .replace_all(vec![Route::Shelf, Route::Search]);
                    }
                    borrowed.search_detail = false;
                    borrowed.detail_origin = None;
                } else if borrowed.search_detail {
                    borrowed.search_detail = false;
                    clear_detail_view(&window);
                }
            }
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_retry_detail(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (origin, detail_key, detail_book_id) = {
                let borrowed = state.borrow();
                (
                    borrowed.detail_origin.unwrap_or(DetailOrigin::Other),
                    borrowed.detail_key.clone(),
                    borrowed.detail_book_id.clone(),
                )
            };
            if let Some(detail_key) = detail_key.as_deref() {
                load_detail_key(&state, &window, detail_key, origin);
            } else if let Some(book_id) = detail_book_id.as_deref() {
                load_detail_for_book(&state, &window, book_id, origin);
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_add_to_shelf(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (mut added, mut book_id) = {
                let borrowed = state.borrow();
                (
                    matches!(
                        borrowed.host.detail().action(),
                        BookDetailActionState::Added(_) | BookDetailActionState::Updated(_)
                    ),
                    borrowed.detail_book_id.clone(),
                )
            };
            let group_name = window.get_detail_group().to_string();
            {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                // 失败会进入 BookDetailActionState::Error，由下方 apply_detail_state 展示。
                borrowed
                    .host
                    .detail_mut()
                    .add_to_shelf_in_group(&group_name, now);
                if let BookDetailActionState::Added(result) = borrowed.host.detail().action() {
                    borrowed.detail_book_id = Some(result.book_id.clone());
                }
            }
            {
                let borrowed = state.borrow();
                apply_detail_state(&window, borrowed.host.detail(), &mut added, &mut book_id);
            }
            refresh_shelf_view(&state, &window, "");
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_update_catalog(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = state.borrow().detail_book_id.clone();
            let Some(book_id) = book_id else {
                window.set_detail_message("请先加入书架".into());
                return;
            };
            let (token, task) = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                let token = RequestGenerations::next(&mut borrowed.generations.detail_catalog);
                let task = borrowed
                    .host
                    .detail_mut()
                    .prepare_update_catalog(&book_id, now);
                (token, task)
            };
            window.set_detail_message("正在更新目录…".into());
            let requested_book = book_id.clone();
            state.borrow().tasks.spawn(
                move || task.run(),
                move |result, state, window| {
                    let mut borrowed = state.borrow_mut();
                    if borrowed.generations.detail_catalog != token
                        || borrowed.detail_book_id.as_deref() != Some(requested_book.as_str())
                    {
                        return;
                    }
                    borrowed
                        .host
                        .detail_mut()
                        .apply_update_catalog_result(result);
                    let mut added = true;
                    let mut detail_book_id = Some(requested_book.clone());
                    apply_detail_state(
                        window,
                        borrowed.host.detail(),
                        &mut added,
                        &mut detail_book_id,
                    );
                    drop(borrowed);
                    refresh_shelf_view(state, window, "");
                },
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_read_detail_book(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = state.borrow().detail_book_id.clone();
            let Some(book_id) = book_id else {
                window.set_detail_message("请先加入书架".into());
                return;
            };
            open_reading_async(
                &state,
                &window,
                ReaderOpenTarget::Resume(&book_id),
                false,
                move |result, _state, window| {
                    if let Err(error) = result {
                        window.set_detail_message(format!("打开阅读失败：{error}").into());
                    }
                },
            );
        });
    }
}
