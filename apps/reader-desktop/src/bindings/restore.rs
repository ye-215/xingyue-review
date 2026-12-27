use crate::navigation::{DetailOrigin, Route};
use crate::shell::SavedNavigation;
use crate::*;

fn restore_fallback(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, message: &str) {
    let query = window.get_shelf_query().to_string();
    refresh_shelf_view(state, window, &query);
    reset_route_to_shelf(state, window);
    window.set_shelf_error(format!("恢复上次页面失败：{message}").into());
}

/// 在已打开的 Discover 页上恢复保存的源/分类选择；缺源或缺分类返回提示文本。
fn restore_explore_selection(
    state: &Rc<RefCell<AppState>>,
    _window: &ReaderSliceWindow,
    saved: &SavedNavigation,
    require_category: bool,
) -> Result<(), String> {
    let Some(source_id) = saved.explore_source_id.clone() else {
        return Err("缺少上次发现源".into());
    };
    let mut borrowed = state.borrow_mut();
    borrowed.host.explore_mut().set_group_filter(None);
    let source_exists = borrowed
        .host
        .explore()
        .state()
        .entries
        .iter()
        .any(|entry| entry.source_id == source_id);
    if !source_exists {
        return Err("上次发现源不存在或未启用".into());
    }
    borrowed.host.explore_mut().select_source(&source_id);
    let category_key = saved.explore_category_key.clone();
    if require_category && category_key.is_none() {
        return Err("缺少上次书单分类".into());
    }
    if let Some(category_key) = category_key {
        let category_exists = borrowed
            .host
            .explore()
            .state()
            .categories_by_source
            .get(&source_id)
            .is_some_and(|categories| {
                categories
                    .iter()
                    .any(|category| category.category_key == category_key)
            });
        if category_exists {
            borrowed
                .host
                .explore_mut()
                .select_category(&source_id, &category_key, false);
        } else if require_category {
            return Err("上次书单分类不存在".into());
        }
    }
    Ok(())
}

/// 恢复保存的书架分组；缺失时保持「全部」，失效时回退「全部」并返回提示。
fn restore_shelf_group(state: &Rc<RefCell<AppState>>, saved: &SavedNavigation) -> Option<String> {
    let mut borrowed = state.borrow_mut();
    borrowed.host.bookshelf_mut().exit_selection();
    let summaries = match borrowed.host.bookshelf_mut().refresh_summaries() {
        Ok(summaries) => summaries,
        Err(error) => {
            borrowed.active_group_code = "all".to_string();
            return Some(format!("恢复书架分组失败：{error}"));
        }
    };
    let Some(code) = saved.shelf_group_code.as_deref() else {
        borrowed.active_group_code = "all".to_string();
        return None;
    };
    let exists = summaries.iter().any(|summary| {
        summary.id.as_deref().map_or_else(
            || summary.group_code.as_deref() == Some(code),
            |id| id == code,
        )
    });
    if exists {
        borrowed.active_group_code = code.to_string();
        None
    } else {
        borrowed.active_group_code = "all".to_string();
        Some("上次书架分组已不存在，已回到「全部」".to_string())
    }
}

/// 启动时按 `window-state.conf` 的最小导航描述恢复页面；无效目标回落书架并提示。
pub(crate) fn restore_navigation(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    saved: &SavedNavigation,
) {
    let Some(route) = Route::from_code(saved.route) else {
        return;
    };
    match route {
        Route::Shelf => {
            let group_notice = restore_shelf_group(state, saved);
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(state, window, &query);
            if let Some(notice) = group_notice {
                window.set_shelf_error(notice.into());
            }
        }
        Route::Reader => {
            let Some(book_id) = saved.book_id.as_deref() else {
                restore_fallback(state, window, "缺少书籍标识");
                return;
            };
            let book_id = book_id.to_string();
            open_reading_async(
                state,
                window,
                ReaderOpenTarget::Resume(&book_id),
                false,
                move |result, state, window| {
                    if let Err(error) = result {
                        restore_fallback(state, window, &error);
                    }
                },
            );
        }
        Route::Search => {
            open_search_view(state, window);
        }
        Route::BookDetail => {
            let origin = saved.detail_origin.unwrap_or(DetailOrigin::Other);
            if origin == DetailOrigin::Discover {
                open_discover_view(state, window);
                if let Err(message) = restore_explore_selection(state, window, saved, true) {
                    apply_explore_state(state, window);
                    window
                        .global::<ExploreUi>()
                        .set_entries_error(format!("{message}，已返回发现页").into());
                    sync_route_projection(state, window);
                    return;
                }
                {
                    let mut borrowed = state.borrow_mut();
                    borrowed.routes.replace_all(vec![
                        Route::Shelf,
                        Route::Discover,
                        Route::ExploreBooks,
                    ]);
                }
                apply_explore_state(state, window);
                if let Some(detail_key) = saved.detail_key.as_deref() {
                    load_detail_key(state, window, detail_key, DetailOrigin::Discover);
                } else if let Some(book_id) = saved.detail_book_id.as_deref() {
                    load_detail_for_book(state, window, book_id, DetailOrigin::Discover);
                } else {
                    let mut borrowed = state.borrow_mut();
                    borrowed
                        .routes
                        .replace_all(vec![Route::Shelf, Route::Discover]);
                    apply_explore_state(state, window);
                    window
                        .global::<ExploreUi>()
                        .set_entries_error("缺少详情标识，已返回发现页".into());
                    sync_route_projection(state, window);
                    return;
                }
                state.borrow_mut().routes.push(Route::BookDetail);
                sync_route_projection(state, window);
                return;
            }
            if let Some(detail_key) = saved.detail_key.as_deref() {
                load_detail_key(state, window, detail_key, origin);
            } else if let Some(book_id) = saved.detail_book_id.as_deref() {
                load_detail_for_book(state, window, book_id, origin);
            } else {
                restore_fallback(state, window, "缺少详情标识");
                return;
            }
            let wide = state.borrow().layout_class.code() >= 2;
            {
                let mut borrowed = state.borrow_mut();
                borrowed.search_detail = false;
                if origin == DetailOrigin::Search && wide {
                    // Expanded+ 搜索来源详情恢复到搜索双栏并恢复右栏详情。
                    borrowed.search_detail = true;
                    borrowed
                        .routes
                        .replace_all(vec![Route::Shelf, Route::Search]);
                } else {
                    let home = origin == DetailOrigin::Home;
                    let mut stack = vec![Route::Shelf];
                    if origin == DetailOrigin::Search {
                        stack.push(Route::Search);
                    } else if home {
                        stack.push(Route::Home);
                    } else if origin == DetailOrigin::Bookshelf {
                        // 书架来源详情返回栈为 [Shelf, BookDetail]。
                    }
                    stack.push(Route::BookDetail);
                    borrowed.routes.replace_all(stack);
                }
            }
            sync_route_projection(state, window);
        }
        Route::Discover => {
            open_discover_view(state, window);
            if saved.explore_source_id.is_some() {
                if let Err(message) = restore_explore_selection(state, window, saved, false) {
                    apply_explore_state(state, window);
                    window
                        .global::<ExploreUi>()
                        .set_entries_error(format!("{message}，已显示发现页").into());
                } else {
                    apply_explore_state(state, window);
                }
            }
            sync_route_projection(state, window);
        }
        Route::BookGroups => {
            if let Some(notice) = restore_shelf_group(state, saved) {
                restore_fallback(state, window, &notice);
                return;
            }
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(state, window, &query);
            if let Some(error) = refresh_groups_view(state, window) {
                restore_fallback(state, window, &error);
                return;
            }
            state
                .borrow_mut()
                .routes
                .replace_all(vec![Route::Shelf, Route::BookGroups]);
            open_book_groups_view(state, window);
        }
        Route::ExploreBooks => {
            open_discover_view(state, window);
            if let Err(message) = restore_explore_selection(state, window, saved, true) {
                apply_explore_state(state, window);
                window
                    .global::<ExploreUi>()
                    .set_entries_error(format!("{message}，已返回发现页").into());
                sync_route_projection(state, window);
                return;
            }
            let (source_id, category_key) = {
                let borrowed = state.borrow();
                (
                    borrowed.host.explore().state().selected_source_id.clone(),
                    borrowed
                        .host
                        .explore()
                        .state()
                        .selected_category_key
                        .clone(),
                )
            };
            if let (Some(source_id), Some(category_key)) = (source_id, category_key) {
                open_explore_books(state, window, &source_id, &category_key);
            } else {
                apply_explore_state(state, window);
                sync_route_projection(state, window);
            }
        }
        Route::Source => window.invoke_open_sources(),
        Route::SubscriptionSources => window.invoke_open_subscriptions(),
        Route::SubscriptionArticles | Route::SubscriptionReader => {
            window.invoke_open_subscriptions();
            let source_index = {
                let borrowed = state.borrow();
                saved
                    .sub_source_id
                    .as_ref()
                    .and_then(|id| borrowed.sub_source_ids.iter().position(|item| item == id))
            };
            let Some(source_index) = source_index else {
                window.set_sub_message("上次订阅源不存在，已返回订阅源列表".into());
                return;
            };
            window.invoke_select_subscription_source(source_index as i32);
            if route == Route::SubscriptionReader {
                let article_index = {
                    let borrowed = state.borrow();
                    saved
                        .sub_article_id
                        .as_ref()
                        .and_then(|id| borrowed.sub_article_ids.iter().position(|item| item == id))
                };
                if let Some(article_index) = article_index {
                    window.invoke_open_subscription_article(article_index as i32);
                } else {
                    window.set_sub_message("上次文章不存在，已返回文章列表".into());
                }
            }
        }
        Route::SubscriptionResource | Route::SubscriptionStage => {
            window.invoke_open_subscriptions();
            let source_index = {
                let borrowed = state.borrow();
                saved
                    .sub_source_id
                    .as_ref()
                    .and_then(|id| borrowed.sub_source_ids.iter().position(|item| item == id))
            };
            let Some(source_index) = source_index else {
                window.set_sub_message("上次订阅源不存在，已返回订阅源列表".into());
                return;
            };
            window.invoke_select_subscription_source(source_index as i32);
            let Some(article_id) = saved.sub_article_id.clone() else {
                window.set_sub_message("上次资源不存在，已返回订阅列表".into());
                return;
            };
            let exists = state
                .borrow()
                .sub_article_ids
                .iter()
                .any(|id| id == &article_id);
            if !exists {
                window.set_sub_message("上次资源不存在，已返回订阅列表".into());
                return;
            }
            window
                .global::<crate::SubscriptionUi>()
                .invoke_open_subscription_resource(article_id.into());
            if route == Route::SubscriptionStage {
                window
                    .global::<crate::SubscriptionUi>()
                    .invoke_open_subscription_stage();
            }
        }
        Route::Home => open_home_view(state, window),
        Route::Bookmarks => window.invoke_open_bookmarks(),
        Route::Rules => open_rules_view(state, window, 0),
        Route::Maintenance => window.invoke_open_maintenance(),
        Route::Import => window.invoke_open_import(),
    }
}
