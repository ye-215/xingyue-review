use crate::form_state::{PendingConfirm, SourceFormBaseline, SourceNavAction};
use crate::navigation::Route;
use crate::*;
use xy_reader_app::BookSourceUiItem;
use xy_reader_model::BookSource;

const SOURCE_CHECK_OFF: i32 = 0;
const SOURCE_CHECK_OK: i32 = 1;
const SOURCE_CHECK_PARTIAL: i32 = 2;

fn non_empty_text(value: &str) -> bool {
    !value.trim().is_empty()
}

fn non_empty_rule(value: &Option<String>) -> bool {
    value.as_deref().is_some_and(|text| !text.trim().is_empty())
}

/// 五项规则校验状态仅基于已保存书源字段重算，不发起网络请求：
/// 0 = 停用/缺失（—），1 = 完整（✓），2 = 发现开启但缺入口（部分）。
fn source_check_tones(source: &BookSource) -> [i32; 5] {
    if !source.is_enabled {
        return [SOURCE_CHECK_OFF; 5];
    }
    let search = if non_empty_text(&source.search_url) || non_empty_rule(&source.rule_search_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let detail = if non_empty_rule(&source.rule_book_info_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let toc = if non_empty_rule(&source.rule_toc_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let content = if non_empty_rule(&source.rule_content_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_OFF
    };
    let explore = if !source.is_explore_enabled {
        SOURCE_CHECK_OFF
    } else if non_empty_text(&source.explore_url) || non_empty_rule(&source.rule_explore_json) {
        SOURCE_CHECK_OK
    } else {
        SOURCE_CHECK_PARTIAL
    };
    [search, detail, toc, content, explore]
}

fn empty_source_item() -> SourceItem {
    SourceItem {
        index: -1,
        title: "".into(),
        subtitle: "".into(),
        state: "".into(),
        enabled: false,
        group: "".into(),
        url: "".into(),
        comment: "".into(),
        search_tone: SOURCE_CHECK_OFF,
        detail_tone: SOURCE_CHECK_OFF,
        toc_tone: SOURCE_CHECK_OFF,
        content_tone: SOURCE_CHECK_OFF,
        explore_tone: SOURCE_CHECK_OFF,
    }
}

fn project_source_item(
    raw: &xy_reader_model::BookSourceListItem,
    ui: &BookSourceUiItem,
) -> SourceItem {
    let tones = source_check_tones(&raw.source);
    let group_label = if ui.group_text.is_empty() {
        "未分组"
    } else {
        ui.group_text.as_str()
    };
    SourceItem {
        index: ui.index,
        title: ui.name.clone().into(),
        subtitle: format!("{} · {}", group_label, ui.source_type_label).into(),
        state: if ui.is_enabled {
            "已启用"
        } else {
            "已停用"
        }
        .into(),
        enabled: ui.is_enabled,
        group: ui.group_text.clone().into(),
        url: raw.source.source_url.clone().into(),
        comment: raw.source.comment.clone().into(),
        search_tone: tones[0],
        detail_tone: tones[1],
        toc_tone: tones[2],
        content_tone: tones[3],
        explore_tone: tones[4],
    }
}

fn source_matches(
    raw: &xy_reader_model::BookSourceListItem,
    ui: &BookSourceUiItem,
    filter: i32,
    query: &str,
) -> bool {
    let status_ok = match filter {
        1 => ui.is_enabled,
        2 => !ui.is_enabled,
        _ => true,
    };
    if !status_ok {
        return false;
    }
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    ui.name.to_lowercase().contains(&query)
        || raw.source.source_url.to_lowercase().contains(&query)
        || ui.group_text.to_lowercase().contains(&query)
        || raw
            .group_names
            .iter()
            .any(|group| group.to_lowercase().contains(&query))
}

pub(crate) fn apply_source_snapshot(
    window: &ReaderSliceWindow,
    state: &Rc<RefCell<AppState>>,
    snapshot: &BookSourceState,
) {
    let raw_items = {
        let borrowed = state.borrow();
        borrowed.host.sources().items().to_vec()
    };
    let query = window.get_source_query().to_string();
    let filter = window.get_source_filter();
    let mut items = Vec::new();
    let mut all_count = 0;
    let mut enabled_count = 0;

    for ui in &snapshot.items {
        let Some(raw) = raw_items.get(ui.index.max(0) as usize) else {
            continue;
        };
        all_count += 1;
        if ui.is_enabled {
            enabled_count += 1;
        }
        if source_matches(raw, ui, filter, &query) {
            items.push(project_source_item(raw, ui));
        }
    }

    // 当前编辑项被搜索/状态筛选或启停操作移出可见列表时收起详情，避免右侧残留列表外的书源。
    let editing_index = window.get_editing_index();
    let editing_filtered_out = window.get_show_source_editor()
        && editing_index >= 0
        && !items.iter().any(|item| item.index == editing_index);
    if editing_filtered_out {
        window.set_show_source_editor(false);
        window.set_editing_index(-1);
        state.borrow_mut().source_baseline = None;
    }

    window.set_sources(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_source_all_count(all_count);
    window.set_source_enabled_count(enabled_count);
    window.set_source_disabled_count(all_count - enabled_count);

    let selected = if window.get_show_source_editor() {
        let index = window.get_editing_index();
        raw_items
            .get(index.max(0) as usize)
            .zip(snapshot.items.iter().find(|item| item.index == index))
            .map(|(raw, ui)| project_source_item(raw, ui))
            .unwrap_or_else(empty_source_item)
    } else {
        empty_source_item()
    };
    window.set_source_selected(selected);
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
    window.set_source_error("".into());
    window.set_source_message("".into());
    state.borrow_mut().source_baseline = Some(capture_source_baseline(window));
}

/// 行内启停即时保存；若有未保存编辑先确认放弃修改，再落库并刷新详情基准。
fn apply_source_toggle_enabled(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    index: usize,
    confirmed: bool,
) {
    if !confirmed && is_source_dirty(state, window) {
        open_confirm(
            state,
            window,
            PendingConfirm::DiscardSource(SourceNavAction::ToggleEnabled(index)),
        );
        return;
    }
    let prepared = {
        let borrowed = state.borrow();
        borrowed.host.sources().items().get(index).map(|item| {
            (
                BookSourceEdit {
                    source_id: item.source.id.clone(),
                    name: item.source.name.clone(),
                    source_url: item.source.source_url.clone(),
                    comment: item.source.comment.clone(),
                    is_enabled: !item.source.is_enabled,
                    is_explore_enabled: item.source.is_explore_enabled,
                    group_names: item.group_names.clone(),
                },
                item.source.name.clone(),
                !item.source.is_enabled,
                borrowed.host.sources().items().len(),
            )
        })
    };
    let Some((edit, name, next_enabled, item_count)) = prepared else {
        window.set_source_error("请选择要操作的书源".into());
        return;
    };
    let (snapshot, result) = {
        let mut borrowed = state.borrow_mut();
        let result = {
            let now = borrowed.host.now_ms();
            borrowed.host.sources_mut().update_source(&edit, now)
        };
        let snapshot = borrowed.host.sources().snapshot();
        (snapshot, result)
    };
    apply_source_snapshot(window, state, &snapshot);
    match result {
        Ok(()) => {
            let current_edit = window.get_editing_index();
            if window.get_show_source_editor()
                && current_edit >= 0
                && (current_edit as usize) < item_count
            {
                apply_source_select(state, window, current_edit as usize);
            }
            window.set_source_error("".into());
            window.set_source_message(
                format!(
                    "已{}「{}」",
                    if next_enabled { "启用" } else { "停用" },
                    name
                )
                .into(),
            );
        }
        Err(error) => {
            window.set_source_error(format!("更新书源状态失败：{error}").into());
        }
    }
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
            window.set_editing_index(-1);
            window.set_source_selected(empty_source_item());
            window.set_source_query("".into());
            window.set_source_filter(0);
            window.set_source_import_open(false);
            window.set_source_message("".into());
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
            // 切换书源前清掉上一条失败记录，避免旧错误横幅跟随到新选中的书源。
            state.borrow_mut().host.sources_mut().clear_error();
            apply_source_select(state, window, index);
            let snapshot = { state.borrow().host.sources().snapshot() };
            apply_source_snapshot(window, state, &snapshot);
        }
        SourceNavAction::CancelEdit => {
            state.borrow_mut().source_baseline = None;
            window.set_show_source_editor(false);
            window.set_editing_index(-1);
            window.set_source_selected(empty_source_item());
            window.set_source_error("".into());
            window.set_source_message("".into());
        }
        SourceNavAction::ToggleEnabled(index) => {
            apply_source_toggle_enabled(state, window, index, confirmed);
        }
    }
}

/// 登记书源管理页回调：进入/返回、搜索筛选、启停、选择编辑、规则校验与导入保存。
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
            window.set_source_query("".into());
            window.set_source_filter(0);
            window.set_source_import_open(false);
            window.set_source_message("".into());
            window.set_show_source_editor(false);
            window.set_editing_index(-1);
            state.borrow_mut().source_baseline = None;
            window.set_source_error("".into());
            apply_source_snapshot(&window, &state, &snapshot);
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
        window.on_set_source_query(move |query| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            window.set_source_query(query);
            let snapshot = { state.borrow().host.sources().snapshot() };
            apply_source_snapshot(&window, &state, &snapshot);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_set_source_filter(move |filter| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            window.set_source_filter(filter.clamp(0, 2));
            let snapshot = { state.borrow().host.sources().snapshot() };
            apply_source_snapshot(&window, &state, &snapshot);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_source_enabled(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_source_nav_action(
                &state,
                &window,
                SourceNavAction::ToggleEnabled(index.max(0) as usize),
                false,
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_source_import(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.sources_mut().clear_error();
            window.set_source_error("".into());
            window.set_source_message("".into());
            window.set_source_import_open(true);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_source_import(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.sources_mut().clear_error();
            window.set_source_import_open(false);
            window.set_source_error("".into());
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
            let (snapshot, result) = {
                let mut borrowed = state.borrow_mut();
                let result = {
                    let now = borrowed.host.now_ms();
                    borrowed.host.sources_mut().import_json(&json_text, now)
                };
                let snapshot = borrowed.host.sources().snapshot();
                (snapshot, result)
            };
            apply_source_snapshot(&window, &state, &snapshot);
            match result {
                Ok(summary) => {
                    window.set_import_json("".into());
                    window.set_source_import_open(false);
                    window.set_source_error("".into());
                    let current_edit = window.get_editing_index();
                    if window.get_show_source_editor()
                        && current_edit >= 0
                        && (current_edit as usize) < snapshot.items.len()
                    {
                        apply_source_select(&state, &window, current_edit as usize);
                    }
                    window.set_source_message(summary.message().into());
                }
                Err(error) => {
                    // 失败时保持弹窗打开，并直接展示面向用户的中文原因（不暴露内部错误前缀）。
                    let message = match &error {
                        xy_reader_model::ReadingError::InvalidInput(detail) => detail.clone(),
                        other => format!("导入失败：{other}"),
                    };
                    window.set_source_error(message.into());
                }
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
        window.on_reset_source_form(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = window.get_editing_index();
            if index < 0 {
                return;
            }
            apply_source_select(&state, &window, index as usize);
            window.set_source_message("已重置为已保存内容".into());
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_recheck_source(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = window.get_editing_index();
            let name = {
                let borrowed = state.borrow();
                borrowed
                    .host
                    .sources()
                    .items()
                    .get(index.max(0) as usize)
                    .map(|item| item.source.name.clone())
            };
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.sources_mut().clear_error();
                borrowed.host.sources().snapshot()
            };
            apply_source_snapshot(&window, &state, &snapshot);
            if let Some(name) = name {
                window.set_source_message(format!("已重新校验「{name}」").into());
            }
        });
    }

    {
        let ui_weak = window.as_weak();
        window.on_source_more_hint(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            window.set_source_message("当前书源暂无可用的更多操作".into());
        });
    }

    {
        let ui_weak = window.as_weak();
        window.on_dismiss_source_message(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            window.set_source_message("".into());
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
            let (snapshot, result) = {
                let mut borrowed = state.borrow_mut();
                let result = {
                    let now = borrowed.host.now_ms();
                    borrowed.host.sources_mut().update_source(&edit, now)
                };
                let snapshot = borrowed.host.sources().snapshot();
                (snapshot, result)
            };
            match result {
                Ok(()) => {
                    let wide = window.get_layout_class() >= 2;
                    if wide {
                        apply_source_snapshot(&window, &state, &snapshot);
                        // 保存后若书源因筛选条件移出左栏，详情已收起，不再强行重选。
                        if window.get_show_source_editor() {
                            apply_source_select(&state, &window, index.max(0) as usize);
                        }
                    } else {
                        state.borrow_mut().source_baseline = None;
                        window.set_show_source_editor(false);
                        window.set_editing_index(-1);
                        apply_source_snapshot(&window, &state, &snapshot);
                    }
                    window.set_source_error("".into());
                    let saved_name = window.get_edit_name().to_string();
                    window.set_source_message(format!("已保存「{saved_name}」").into());
                }
                Err(_) => {
                    apply_source_snapshot(&window, &state, &snapshot);
                }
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
