//! 搜索页投影（XY-PLAN-035 P0）：缓存筛选键与 Slint 结果模型，原始结果未变化时跳过重建，
//! 追加结果原位 push，筛选/排序或结果内容变化才整表重建；进度与结果解耦，不依赖结果队列。

use std::time::{Duration, Instant};

use slint::Model;
use xy_reader_app::SearchState;

use crate::*;

use super::search::progress::progress_text;
use super::search_projection_util::{
    failures_summary, filter_search_indices, search_group_options, search_result_item,
    search_results_hash, search_results_prefix_hash, shared_strings_hash, source_group_map,
    source_group_signature, state_items_ref,
};

fn search_hint_suffix(started_at: Option<Instant>) -> String {
    if started_at.is_some_and(|started| started.elapsed() >= Duration::from_secs(15)) {
        " · 已搜索 15 秒，仍在进行，可继续等待或停止".to_string()
    } else {
        String::new()
    }
}

/// 搜索页完整状态投影：同时刷新结果模型、详情键、状态条与筛选/历史 UI 状态。
/// XY-PLAN-035 P0：原始结果未变化时复用筛选键与 Slint 模型；追加结果原位 push；筛选/排序变化才整表重建。
pub(crate) fn refresh_search_projection(state: &mut AppState, window: &ReaderSliceWindow) {
    let started = Instant::now();
    let mut rebuilt_model = false;
    let cache_hit;
    let query = window.get_search_query().to_string();
    let exact = state.search_exact;
    let group = state.search_group.clone();

    // 分组映射按书源列表签名缓存，仅在分组筛选时构建。
    if group != "全部" {
        let signature = source_group_signature(state);
        let stale = state
            .search_group_map_cache
            .as_ref()
            .is_none_or(|(cached, _)| *cached != signature);
        if stale {
            let map = source_group_map(state);
            state.search_group_map_cache = Some((signature, map));
        }
    }

    let ui = window.global::<SearchUi>();
    let history_sig = shared_strings_hash(&state.search_history);
    if state.search_history_sig != Some(history_sig) {
        ui.set_search_history(slint::ModelRc::new(slint::VecModel::from(
            state
                .search_history
                .iter()
                .map(|item| item.clone().into())
                .collect::<Vec<slint::SharedString>>(),
        )));
        state.search_history_sig = Some(history_sig);
    }
    ui.set_search_exact(exact);
    ui.set_search_group(group.clone().into());
    let group_options = search_group_options(state);
    let groups_sig = shared_strings_hash(&group_options);
    if state.search_groups_sig != Some(groups_sig) {
        ui.set_search_groups(slint::ModelRc::new(slint::VecModel::from(
            group_options
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        )));
        state.search_groups_sig = Some(groups_sig);
    }

    struct SearchView {
        code: &'static str,
        message: String,
        raw_len: usize,
        raw_hash: u64,
        /// 缓存未命中时的筛选结果（原始下标 + detail_key）；命中时为 None，不重建。
        recomputed: Option<(Vec<usize>, Vec<String>)>,
    }
    let view = {
        let feature = state.host.search();
        let search_state = feature.state();
        let progress_snapshot = feature.session().map(|session| session.snapshot().clone());
        let paused_by_user = feature.paused_by_user();
        let raw_items = state_items_ref(search_state);
        let raw_len = raw_items.len();
        let raw_hash = search_results_hash(raw_items);
        let hit = state.search_projection.as_ref().is_some_and(|cache| {
            cache.query == query
                && cache.exact == exact
                && cache.group == group
                && cache.raw_len == raw_len
                && cache.raw_hash == raw_hash
        });
        let (recomputed, filtered_len) = if hit {
            let len = state
                .search_projection
                .as_ref()
                .map(|cache| cache.keys.len())
                .unwrap_or(0);
            (None, len)
        } else {
            let group_map = if group == "全部" {
                None
            } else {
                state.search_group_map_cache.as_ref().map(|(_, map)| map)
            };
            let (indices, keys) =
                filter_search_indices(raw_items, &query, exact, &group, group_map);
            let len = keys.len();
            (Some((indices, keys)), len)
        };
        let (code, message) = match search_state {
            SearchState::Idle => ("idle", "输入关键词开始搜索".to_string()),
            SearchState::Loading => ("loading", "正在启动搜索…".to_string()),
            SearchState::Streaming {
                completed_sources,
                total_sources,
                ..
            } => {
                let progress = progress_snapshot
                    .as_ref()
                    .map(progress_text)
                    .unwrap_or_else(|| {
                        format!(
                            "已扫描 {completed_sources}/{total_sources} · 待搜索 {}",
                            total_sources.saturating_sub(*completed_sources)
                        )
                    });
                (
                    "streaming",
                    format!(
                        "正在搜索… {progress} · 已找到 {} 条{}",
                        filtered_len,
                        search_hint_suffix(state.search_started_at)
                    ),
                )
            }
            SearchState::Draining { snapshot, .. } => (
                "draining",
                format!(
                    "暂停中… 等待在途收尾：{} · 已找到 {} 条",
                    progress_text(snapshot),
                    filtered_len
                ),
            ),
            SearchState::Paused { snapshot, .. } => {
                // §4：区分用户主动暂停与软截止自动暂停，继续仅对已暂停状态有效。
                let prefix = if paused_by_user {
                    "已暂停"
                } else {
                    "已到本轮时间上限，可继续"
                };
                (
                    "paused",
                    format!(
                        "{prefix}：{} · 已找到 {} 条",
                        progress_text(snapshot),
                        filtered_len
                    ),
                )
            }
            SearchState::Stopped { snapshot, .. } => (
                "stopped",
                format!(
                    "已停止：已扫描 {}/{} · 保留 {} 条结果",
                    snapshot.scanned, snapshot.total_sources, filtered_len
                ),
            ),
            SearchState::Ready(_) => {
                if filtered_len == 0 {
                    ("empty", "没有找到匹配的书籍".to_string())
                } else {
                    ("ready", format!("找到 {} 条结果", filtered_len))
                }
            }
            SearchState::Partial { failures, .. } => {
                if filtered_len == 0 {
                    (
                        "error",
                        format!("部分源失败：{}", failures_summary(failures)),
                    )
                } else {
                    (
                        "partial",
                        format!(
                            "找到 {} 条结果 · 部分源失败：{}",
                            filtered_len,
                            failures_summary(failures)
                        ),
                    )
                }
            }
            SearchState::Empty => ("empty", "没有找到匹配的书籍".to_string()),
            SearchState::Error(error) => ("error", error.clone()),
        };
        SearchView {
            code,
            message,
            raw_len,
            raw_hash,
            recomputed,
        }
    };

    cache_hit = view.recomputed.is_none();
    if let Some((indices, new_keys)) = view.recomputed {
        let previous = state.search_projection.take();
        let merged = match previous {
            Some(old_cache)
                if old_cache.query == query
                    && old_cache.exact == exact
                    && old_cache.group == group
                    && new_keys.len() >= old_cache.keys.len()
                    && new_keys.starts_with(&old_cache.keys)
                    && old_cache.raw_hash == {
                        let feature = state.host.search();
                        search_results_prefix_hash(
                            state_items_ref(feature.state()),
                            old_cache.keys.len(),
                        )
                    } =>
            {
                if new_keys.len() > old_cache.keys.len() {
                    if let Some(vec) = old_cache
                        .model
                        .as_any()
                        .downcast_ref::<slint::VecModel<SearchResultItem>>()
                    {
                        let feature = state.host.search();
                        let raw_items = state_items_ref(feature.state());
                        let start = old_cache.keys.len();
                        for (row, raw_index) in indices.iter().enumerate().skip(start) {
                            if let Some(item) = raw_items.get(*raw_index) {
                                vec.push(search_result_item(row, item));
                            }
                        }
                    }
                }
                state.search_projection = Some(SearchProjectionCache {
                    query: query.clone(),
                    exact,
                    group: group.clone(),
                    raw_len: view.raw_len,
                    raw_hash: view.raw_hash,
                    keys: new_keys.clone(),
                    model: old_cache.model,
                });
                true
            }
            _ => false,
        };
        if !merged {
            let items: Vec<SearchResultItem> = {
                let feature = state.host.search();
                let raw_items = state_items_ref(feature.state());
                indices
                    .iter()
                    .enumerate()
                    .filter_map(|(row, raw_index)| {
                        raw_items
                            .get(*raw_index)
                            .map(|item| search_result_item(row, item))
                    })
                    .collect()
            };
            rebuilt_model = true;
            let model = slint::ModelRc::new(slint::VecModel::from(items));
            window.set_search_results(model.clone());
            state.search_projection = Some(SearchProjectionCache {
                query,
                exact,
                group,
                raw_len: view.raw_len,
                raw_hash: view.raw_hash,
                keys: new_keys.clone(),
                model,
            });
        }
        state.search_detail_keys = new_keys;
    }

    window.set_search_message(view.message.into());
    window
        .global::<SearchUi>()
        .set_search_state(view.code.into());
    let elapsed_ms = started.elapsed().as_millis();
    // 性能埋点（XY-PLAN-035 §5.1）：仅慢投影写有界日志，避免正常路径刷日志。
    if elapsed_ms >= 8 {
        crate::log_info!(
            "[perf] search_projection elapsed_ms={elapsed_ms} results={} cache_hit={cache_hit} rebuilt={rebuilt_model}",
            state.search_detail_keys.len()
        );
    }
}
