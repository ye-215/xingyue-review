use xy_reader_app::{BookSearchResult, SearchState, SourceCancel};

use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;

pub(crate) fn search_result_items(results: &[BookSearchResult]) -> Vec<SearchResultItem> {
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

fn search_state_code(state: &SearchState) -> &'static str {
    match state {
        SearchState::Idle => "idle",
        SearchState::Loading => "loading",
        SearchState::Streaming { .. } => "streaming",
        SearchState::Ready(_) => "ready",
        SearchState::Partial { .. } => "partial",
        SearchState::Empty => "empty",
        SearchState::Error(_) => "error",
    }
}

fn state_items(state: &SearchState) -> Vec<BookSearchResult> {
    match state {
        SearchState::Streaming { items, .. } => items.clone(),
        SearchState::Ready(items) => items.clone(),
        SearchState::Partial { items, .. } => items.clone(),
        _ => Vec::new(),
    }
}

pub(super) fn search_group_options(state: &AppState) -> Vec<String> {
    let mut options = state.host.explore().group_options();
    if !options.iter().any(|group| group == "全部") {
        options.insert(0, "全部".to_string());
    }
    options
}

/// 已知书源分组：`source_key` → 书源所属分组。仅使用当前已加载书源，不伪造分组。
fn source_group_map(state: &AppState) -> std::collections::HashMap<String, Vec<String>> {
    let mut map = std::collections::HashMap::new();
    for item in state.host.sources().items() {
        map.insert(item.source.source_url.clone(), item.group_names.clone());
    }
    map
}

fn filter_search_items(
    state: &AppState,
    query: &str,
    items: &[BookSearchResult],
) -> Vec<BookSearchResult> {
    let exact = query.trim().to_lowercase();
    let group_map = if state.search_group == "全部" {
        None
    } else {
        Some(source_group_map(state))
    };
    items
        .iter()
        .filter(|item| {
            if state.search_exact {
                let name = item.name.trim().to_lowercase();
                let author = item.author.trim().to_lowercase();
                if name != exact && author != exact {
                    return false;
                }
            }
            match &group_map {
                Some(map) => map
                    .get(&item.source_key)
                    .is_some_and(|groups| groups.iter().any(|group| group == &state.search_group)),
                None => true,
            }
        })
        .cloned()
        .collect()
}

/// 搜索页完整状态投影：同时刷新结果模型、详情键、状态条与筛选/历史 UI 状态。
pub(crate) fn refresh_search_projection(state: &mut AppState, window: &ReaderSliceWindow) {
    let feature_state = state.host.search().state().clone();
    let query = window.get_search_query().to_string();
    let raw_items = state_items(&feature_state);
    let filtered = filter_search_items(state, &query, &raw_items);
    state.search_all_results = raw_items;

    let ui = window.global::<SearchUi>();
    ui.set_search_history(slint::ModelRc::new(slint::VecModel::from(
        state
            .search_history
            .iter()
            .map(|item| item.clone().into())
            .collect::<Vec<slint::SharedString>>(),
    )));
    ui.set_search_exact(state.search_exact);
    ui.set_search_group(state.search_group.clone().into());
    ui.set_search_groups(slint::ModelRc::new(slint::VecModel::from(
        search_group_options(state)
            .into_iter()
            .map(Into::into)
            .collect::<Vec<slint::SharedString>>(),
    )));

    let (code, message) = match &feature_state {
        SearchState::Idle => ("idle", String::new()),
        SearchState::Loading => ("loading", "正在搜索…".to_string()),
        SearchState::Streaming {
            completed_sources,
            total_sources,
            ..
        } => (
            "streaming",
            format!(
                "正在搜索… 已完成 {completed_sources}/{total_sources} 源 · 已找到 {} 条",
                filtered.len()
            ),
        ),
        SearchState::Ready(_) => {
            if filtered.is_empty() {
                ("empty", "没有找到匹配的书籍".to_string())
            } else {
                ("ready", format!("找到 {} 条结果", filtered.len()))
            }
        }
        SearchState::Partial { failures, .. } => {
            if filtered.is_empty() {
                (
                    "error",
                    format!("部分源失败：{}", failures_summary(failures)),
                )
            } else {
                (
                    "partial",
                    format!(
                        "找到 {} 条结果 · 部分源失败：{}",
                        filtered.len(),
                        failures_summary(failures)
                    ),
                )
            }
        }
        SearchState::Empty => ("empty", "没有找到匹配的书籍".to_string()),
        SearchState::Error(error) => ("error", error.clone()),
    };
    state.search_detail_keys = filtered
        .iter()
        .map(|item| item.detail_key.clone())
        .collect();
    window.set_search_results(slint::ModelRc::new(slint::VecModel::from(
        search_result_items(&filtered),
    )));
    window.set_search_message(message.into());
    ui.set_search_state(code.into());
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
            borrowed.search_cancel.cancel();
            borrowed.search_cancel = SourceCancel::new();
            clear_search_detail(&mut borrowed, window);
            borrowed.search_detail_keys.clear();
            borrowed.search_all_results.clear();
            borrowed.host.search_mut().reset();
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
    let (token, task, cancel) = {
        let mut borrowed = state.borrow_mut();
        window.set_search_query(query.clone().into());
        clear_search_detail(&mut borrowed, window);
        remember_search_history(&mut borrowed, &query);
        borrowed.search_cancel.cancel();
        borrowed.search_cancel = SourceCancel::new();
        let cancel = borrowed.search_cancel.clone();
        let token = RequestGenerations::next(&mut borrowed.generations.search);
        let task = borrowed.host.search_mut().prepare_search_streaming(&query);
        borrowed.search_detail_keys.clear();
        borrowed.search_all_results.clear();
        (token, task, cancel)
    };
    refresh_search_projection(&mut state.borrow_mut(), window);
    window.set_search_message("正在搜索…".into());
    window
        .global::<SearchUi>()
        .set_search_state("loading".into());
    let spawned = state.borrow().tasks.spawn_emitting(move |post| {
        let result = task.run_streaming(cancel, &|batch| {
            let batch_token = token;
            let batch = batch.clone();
            post(Box::new(move |state, window| {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.search != batch_token {
                    return;
                }
                borrowed.host.search_mut().apply_search_progress(batch);
                refresh_search_projection(&mut borrowed, window);
                drop(borrowed);
                sync_route_projection(state, window);
            }));
        });
        let final_token = token;
        post(Box::new(move |state, window| {
            let mut borrowed = state.borrow_mut();
            if borrowed.generations.search != final_token {
                return;
            }
            borrowed.host.search_mut().apply_search_result(result);
            refresh_search_projection(&mut borrowed, window);
            drop(borrowed);
            sync_route_projection(state, window);
        }));
    });
    if !spawned {
        let mut borrowed = state.borrow_mut();
        if borrowed.generations.search == token {
            borrowed.host.search_mut().apply_search_result(Err(
                xy_reader_app::ReadingError::InvalidInput("搜索服务暂时不可用，请稍后重试".into()),
            ));
            refresh_search_projection(&mut borrowed, window);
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
        borrowed.search_cancel.cancel();
        borrowed.search_cancel = SourceCancel::new();
        borrowed.host.search_mut().reset();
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
        assert_eq!(
            search_state_code(&SearchState::Streaming {
                items: Vec::new(),
                completed_sources: 0,
                total_sources: 2,
            }),
            "streaming"
        );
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
