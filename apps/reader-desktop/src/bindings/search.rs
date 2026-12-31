use std::time::Instant;


use xy_reader_app::ReadingError;

use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;

pub(crate) use super::search_projection::refresh_search_projection;
pub(crate) use super::search_projection_util::search_group_options;


/// GAP-010：搜索输入先 trim，空关键词不进入用例、不发起后台任务。
fn normalize_search_query(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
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

fn remember_search_history(state: &mut AppState, query: &str) {
    if let Some(index) = state.search_history.iter().position(|item| item == query) {
        state.search_history.remove(index);
    }
    state.search_history.insert(0, query.to_string());
    state.search_history.truncate(10);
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
            borrowed.host.search_mut().reset();
            borrowed.search_started_at = None;
            clear_search_detail(&mut borrowed, window);
            borrowed.search_detail_keys.clear();
            borrowed.search_all_results.clear();
        }
        window.set_search_query("".into());
        refresh_search_projection(&mut state.borrow_mut(), window);
        window.set_search_message("请输入搜索关键词".into());
        window
            .global::<SearchUi>()
            .set_search_state("prompt".into());
        sync_route_projection(state, window);
        return;
    };
    let (token, task) = {
        let mut borrowed = state.borrow_mut();
        window.set_search_query(query.clone().into());
        clear_search_detail(&mut borrowed, window);
        remember_search_history(&mut borrowed, &query);
        if borrowed.host.book_switch().has_session_candidates() {
            borrowed.host.book_switch_mut().cancel_switch_session();
            RequestGenerations::next(&mut borrowed.generations.switch_candidates);
        }
        let token = RequestGenerations::next(&mut borrowed.generations.search);
        let task = borrowed.host.search_mut().prepare_search_session(&query);
        borrowed.search_detail_keys.clear();
        borrowed.search_all_results.clear();
        borrowed.search_started_at = Some(Instant::now());
        (token, task)
    };
    refresh_search_projection(&mut state.borrow_mut(), window);
    if state.borrow().search_lane.submit(token, task) {
        sync_route_projection(state, window);
    } else {
        search_lane_failed(state, window, token);
    }
}

/// 手动暂停（§4）：停止派发新源，UI 立即投影“暂停中…”，在途收尾后由引擎事件进入 Paused。
pub(crate) fn pause_search(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let changed = state.borrow_mut().host.search_mut().pause_search();
    if changed {
        refresh_search_projection(&mut state.borrow_mut(), window);
        sync_route_projection(state, window);
    }
}

pub(crate) fn continue_search(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (token, task) = {
        let mut borrowed = state.borrow_mut();
        let Some(task) = borrowed.host.search_mut().continue_search() else {
            return;
        };
        borrowed.search_started_at = Some(Instant::now());
        (borrowed.generations.search, task)
    };
    refresh_search_projection(&mut state.borrow_mut(), window);
    if state.borrow().search_lane.submit(token, task) {
        sync_route_projection(state, window);
    } else {
        search_lane_failed(state, window, token);
    }
}

/// 停止只取消会话令牌并立即投影 Stopped，不等待后台 join（≤1s 反馈）。
pub(crate) fn stop_search(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let changed = {
        let mut borrowed = state.borrow_mut();
        let changed = borrowed.host.search_mut().stop_search();
        if changed {
            borrowed.search_started_at = None;
        }
        changed
    };
    if changed {
        refresh_search_projection(&mut state.borrow_mut(), window);
        sync_route_projection(state, window);
    }
}

fn search_lane_failed(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, token: u64) {
    let mut borrowed = state.borrow_mut();
    if borrowed.generations.search != token {
        return;
    }
    borrowed
        .host
        .search_mut()
        .apply_search_error(ReadingError::InvalidInput(
            "搜索服务暂时不可用，请稍后重试".into(),
        ));
    borrowed.search_started_at = None;
    refresh_search_projection(&mut borrowed, window);
    drop(borrowed);
    sync_route_projection(state, window);
}

/// 16ms drain：同一帧内的多个源事件先全部应用，再一次性刷新结果模型与状态条。
pub(crate) use super::switch_lane::apply_search_lane_events;

pub(crate) fn open_search_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.search);
        borrowed.host.search_mut().reset();
        borrowed.search_started_at = None;
        borrowed.search_detail_keys.clear();
        borrowed.search_all_results.clear();
        borrowed.routes.clear_to(Route::Shelf);
        borrowed.routes.push(Route::Search);
        clear_search_detail(&mut borrowed, window);
        window.set_search_query("".into());
        refresh_search_projection(&mut borrowed, window);
    }
    sync_route_projection(state, window);
    // 书架搜索入口/快捷键进入全局搜索时聚焦输入框（SearchPage 监听 focus-tick）。
    let next = window.get_search_focus_tick().saturating_add(1);
    window.set_search_focus_tick(next);
}

pub(super) mod progress;

#[cfg(test)]
mod tests;
