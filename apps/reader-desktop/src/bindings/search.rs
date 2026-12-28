use xy_reader_app::SearchState;

use crate::async_tasks::RequestGenerations;
use crate::navigation::{DetailOrigin, Route};
use crate::*;

pub(crate) fn search_result_items(
    results: &[xy_reader_app::BookSearchResult],
) -> Vec<SearchResultItem> {
    results
        .iter()
        .enumerate()
        .map(|(index, result)| SearchResultItem {
            index: index as i32,
            title: result.name.clone().into(),
            author: result.author.clone().into(),
            subtitle: format!("{} · {}", result.source_name, result.book_type).into(),
        })
        .collect()
}

pub(crate) fn failures_summary(failures: &[xy_reader_app::SourceFailure]) -> String {
    failures
        .iter()
        .map(xy_reader_app::SourceFailure::user_message)
        .collect::<Vec<_>>()
        .join("；")
}

/// GAP-010：搜索输入先 trim，空关键词不进入用例、不发起后台任务。
fn normalize_search_query(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// 搜索页状态码投影：供 SearchPage 区分 prompt/loading/empty/error 等占位与重试按钮。
fn search_state_code(state: &SearchState) -> &'static str {
    match state {
        SearchState::Idle => "idle",
        SearchState::Loading => "loading",
        SearchState::Ready(_) => "ready",
        SearchState::Partial { .. } => "partial",
        SearchState::Empty => "empty",
        SearchState::Error(_) => "error",
    }
}

pub(crate) fn apply_search_state(window: &ReaderSliceWindow, state: &BookSearchFeature) {
    match state.state() {
        SearchState::Ready(results) => {
            let items = search_result_items(results);
            window.set_search_results(slint::ModelRc::new(slint::VecModel::from(items)));
            window.set_search_message(format!("找到 {} 条结果", results.len()).into());
        }
        SearchState::Partial { items, failures } => {
            window.set_search_results(slint::ModelRc::new(slint::VecModel::from(
                search_result_items(items),
            )));
            window.set_search_message(format!("部分源失败：{}", failures_summary(failures)).into());
        }
        SearchState::Empty => {
            window.set_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
            window.set_search_message("没有找到匹配的书籍".into());
        }
        SearchState::Error(error) => {
            window.set_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
            window.set_search_message(error.clone().into());
        }
        SearchState::Idle | SearchState::Loading => {}
    }
    window
        .global::<SearchUi>()
        .set_search_state(search_state_code(state.state()).into());
}

/// 新搜索/重置搜索时清空右侧详情选择，避免旧详情残留（W1-P1-05）。
pub(crate) fn clear_search_detail(state: &mut AppState, window: &ReaderSliceWindow) {
    RequestGenerations::next(&mut state.generations.detail_load);
    RequestGenerations::next(&mut state.generations.detail_catalog);
    state.search_detail = false;
    state.detail_origin = None;
    state.detail_key = None;
    state.detail_book_id = None;
    clear_detail_view(window);
    window.set_search_detail(false);
}

/// 在当前路由栈顶打开搜索并执行查询；供发现页搜索与搜索页重搜共用。
pub(crate) fn execute_search(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    query: &str,
) {
    let Some(query) = normalize_search_query(query) else {
        // GAP-010：空关键词给出就地提示，清空旧结果/旧详情并作废旧代次，不调用 prepare_search。
        {
            let mut borrowed = state.borrow_mut();
            RequestGenerations::next(&mut borrowed.generations.search);
            clear_search_detail(&mut borrowed, &window);
            borrowed.search_detail_keys.clear();
            borrowed.host.search_mut().reset();
        }
        window.set_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
        window.set_search_message("请输入搜索关键词".into());
        // GAP-010 / N3：空白关键词归一化为空串，同时清空输入框，保留就地提示且不发起搜索。
        window.set_search_query("".into());
        window
            .global::<SearchUi>()
            .set_search_state("prompt".into());
        sync_route_projection(state, window);
        return;
    };
    let (token, task) = {
        let mut borrowed = state.borrow_mut();
        // 同步搜索页输入框：从发现页进入搜索页或点击「重试」时都保留归一化后的关键词。
        window.set_search_query(query.clone().into());
        // 新关键词/新搜索：先清掉旧右侧详情，再发起后台搜索。
        clear_search_detail(&mut borrowed, &window);
        let token = RequestGenerations::next(&mut borrowed.generations.search);
        let task = borrowed.host.search_mut().prepare_search(&query);
        borrowed.search_detail_keys.clear();
        (token, task)
    };
    window.set_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
    window.set_search_message("正在搜索…".into());
    window
        .global::<SearchUi>()
        .set_search_state("loading".into());
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |result, state, window| {
            let mut borrowed = state.borrow_mut();
            if borrowed.generations.search != token {
                return;
            }
            borrowed.host.search_mut().apply_search_result(result);
            borrowed.search_detail_keys = match borrowed.host.search().state() {
                SearchState::Ready(results) => results
                    .iter()
                    .map(|item| item.detail_key.clone())
                    .collect::<Vec<_>>(),
                SearchState::Partial { items, .. } => {
                    items.iter().map(|item| item.detail_key.clone()).collect()
                }
                _ => Vec::new(),
            };
            apply_search_state(window, borrowed.host.search());
            drop(borrowed);
            sync_route_projection(state, window);
        },
    );
    if !spawned {
        let mut borrowed = state.borrow_mut();
        if borrowed.generations.search == token {
            borrowed.host.search_mut().apply_search_result(Err(
                xy_reader_app::ReadingError::InvalidInput("搜索服务暂时不可用，请稍后重试".into()),
            ));
            apply_search_state(window, borrowed.host.search());
            drop(borrowed);
            sync_route_projection(state, window);
        }
    } else {
        sync_route_projection(state, window);
    }
}

pub(crate) fn open_search_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.search);
        borrowed.host.search_mut().reset();
        borrowed.search_detail_keys.clear();
        borrowed.routes.clear_to(Route::Shelf);
        borrowed.routes.push(Route::Search);
        clear_search_detail(&mut borrowed, window);
    }
    window.set_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
    window.set_search_message("".into());
    window.set_search_query("".into());
    window.global::<SearchUi>().set_search_state("idle".into());
    sync_route_projection(state, window);
    // 书架搜索入口/快捷键进入全局搜索时聚焦输入框（SearchPage 监听 focus-tick）。
    let next = window.get_search_focus_tick().saturating_add(1);
    window.set_search_focus_tick(next);
}

/// 登记搜索页回调（XY-IMPL-020 R-2c）：open/close/run/select。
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
            let wide = state.borrow().layout_class.code() >= 2;
            {
                let mut borrowed = state.borrow_mut();
                borrowed.search_detail = wide;
                if !wide {
                    if borrowed.routes.current() == Route::Search {
                        borrowed.routes.push(Route::BookDetail);
                    } else {
                        borrowed.routes.replace(Route::BookDetail);
                    }
                }
            }
            // 进入详情骨架立即展示加载态；在线详情完成后按代次回填，失败只改详情页错误。
            load_detail_key(&state, &window, &detail_key, DetailOrigin::Search);
            window.set_detail_back_label("← 搜索".into());
            sync_route_projection(&state, &window);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_search_query_trims_and_rejects_blank() {
        assert_eq!(normalize_search_query("  "), None);
        assert_eq!(normalize_search_query("\t\n"), None);
        assert_eq!(normalize_search_query("  苍穹  "), Some("苍穹".into()));
    }

    #[test]
    fn search_state_code_maps_all_search_states() {
        assert_eq!(search_state_code(&SearchState::Idle), "idle");
        assert_eq!(search_state_code(&SearchState::Loading), "loading");
        assert_eq!(search_state_code(&SearchState::Ready(Vec::new())), "ready");
        assert_eq!(
            search_state_code(&SearchState::Partial {
                items: Vec::new(),
                failures: Vec::new(),
            }),
            "partial"
        );
        assert_eq!(search_state_code(&SearchState::Empty), "empty");
        assert_eq!(
            search_state_code(&SearchState::Error("搜索失败：请稍后重试".into())),
            "error"
        );
    }
}
