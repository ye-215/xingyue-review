use crate::form_state::{PendingConfirm, SourceFormBaseline, SourceNavAction};
use crate::navigation::Route;
use crate::*;

use super::source_projection::{empty_source_item, project_source_item, source_matches};
use super::source_selection::{source_id_at, source_index_by_id};

/// 清理 Feature 与窗口旧错误，避免重置/搜索/筛选后旧错误再次被快照投影。
fn clear_source_error(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    state.borrow_mut().host.sources_mut().clear_error();
    window.set_source_error("".into());
}

/// 写后按稳定 source_id 对齐当前编辑下标；若源被筛出/不存在则收起详情。
/// 必须在 `apply_source_snapshot` 之前调用，让可见性判断基于正确的新下标。
fn align_source_editor_by_id(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: Option<&str>,
) -> Option<usize> {
    if !window.get_show_source_editor() {
        return None;
    }
    let next_index = source_id.and_then(|source_id| {
        let borrowed = state.borrow();
        source_index_by_id(borrowed.host.sources().items(), source_id)
    });
    if let Some(index) = next_index {
        window.set_editing_index(index as i32);
        Some(index)
    } else {
        state.borrow_mut().source_baseline = None;
        window.set_show_source_editor(false);
        window.set_editing_index(-1);
        None
    }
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

fn capture_source_baseline(
    window: &ReaderSliceWindow,
    rules: &crate::form_state::SourceRuleDraft,
) -> SourceFormBaseline {
    SourceFormBaseline {
        name: window.get_edit_name().to_string(),
        url: window.get_edit_url().to_string(),
        comment: window.get_edit_comment().to_string(),
        groups: window.get_edit_groups().to_string(),
        enabled: window.get_edit_enabled(),
        explore: window.get_edit_explore(),
        rules: rules.clone(),
    }
}

fn is_source_dirty(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) -> bool {
    let borrowed = state.borrow();
    if !window.get_show_source_editor() {
        return false;
    }
    let rules = borrowed.source_rules.clone().unwrap_or_default();
    borrowed
        .source_baseline
        .as_ref()
        .map(|baseline| *baseline != capture_source_baseline(window, &rules))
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
    super::source_rules::load_rule_draft(state, &item.source);
    window.global::<SearchUi>().set_source_rule_tab(0);
    super::source_rules::project_active_fields(state, window);
    window.set_show_source_editor(true);
    window.set_source_error("".into());
    window.set_source_message("".into());
    let rules = state.borrow().source_rules.clone().unwrap_or_default();
    state.borrow_mut().source_baseline = Some(capture_source_baseline(window, &rules));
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
    let editing_id = {
        let borrowed = state.borrow();
        if window.get_show_source_editor() {
            source_id_at(borrowed.host.sources().items(), window.get_editing_index())
        } else {
            None
        }
    };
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
            )
        })
    };
    let Some((edit, name, next_enabled)) = prepared else {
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
    match result {
        Ok(()) => {
            // 启停同样推进 updated_at 可能重排列表：按写前编辑项 id 重定位后再投影。
            let next_index = align_source_editor_by_id(state, window, editing_id.as_deref());
            apply_source_snapshot(window, state, &snapshot);
            if window.get_show_source_editor() {
                if let Some(index) = next_index {
                    apply_source_select(state, window, index);
                }
            }
            if snapshot.error.is_none() {
                window.set_source_message(
                    format!(
                        "已{}「{}」",
                        if next_enabled { "启用" } else { "停用" },
                        name
                    )
                    .into(),
                );
            }
        }
        Err(error) => {
            eprintln!("更新书源状态失败（技术细节）：{error}");
            apply_source_snapshot(window, state, &snapshot);
            if snapshot.error.is_none() {
                window.set_source_error("更新书源状态失败，请稍后重试".into());
            }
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
            clear_source_error(state, window);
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
            clear_source_error(state, window);
            apply_source_select(state, window, index);
            let snapshot = { state.borrow().host.sources().snapshot() };
            apply_source_snapshot(window, state, &snapshot);
        }
        SourceNavAction::CancelEdit => {
            clear_source_error(state, window);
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
        SourceNavAction::OpenImport => {
            clear_source_error(state, window);
            window.set_source_message("".into());
            window.set_source_import_open(true);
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
            // 搜索/筛选变更即清掉当前错误，避免旧 save/import 错误重新投影。
            clear_source_error(&state, &window);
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
            clear_source_error(&state, &window);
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

    super::source_import::install_pick_import_file_callback(state, window);
    super::source_rules::install_source_rule_bindings(state, window);
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_source_import(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            // 有未保存的书源编辑时先确认放弃，避免导入成功后静默丢弃编辑内容。
            apply_source_nav_action(&state, &window, SourceNavAction::OpenImport, false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_source_import(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            clear_source_error(&state, &window);
            window.set_source_import_open(false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_import_sources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let raw_input = window.get_import_json().to_string();
            let json_text = match super::source_import::resolve_import_input(&raw_input) {
                Ok(text) => text,
                Err(message) => {
                    window.set_source_error(message.into());
                    return;
                }
            };
            let editing_id = {
                let borrowed = state.borrow();
                if window.get_show_source_editor() {
                    source_id_at(borrowed.host.sources().items(), window.get_editing_index())
                } else {
                    None
                }
            };
            let (snapshot, result) = {
                let mut borrowed = state.borrow_mut();
                let result = {
                    let now = borrowed.host.now_ms();
                    borrowed.host.sources_mut().import_json(&json_text, now)
                };
                let snapshot = borrowed.host.sources().snapshot();
                (snapshot, result)
            };
            match result {
                Ok(summary) => {
                    window.set_import_json("".into());
                    window.set_source_import_open(false);
                    // 再导入也会更新 updated_at 并重排：按写前编辑项 id 恢复选中而不是旧下标。
                    let next_index =
                        align_source_editor_by_id(&state, &window, editing_id.as_deref());
                    apply_source_snapshot(&window, &state, &snapshot);
                    if window.get_show_source_editor() {
                        if let Some(index) = next_index {
                            apply_source_select(&state, &window, index);
                        }
                    }
                    if snapshot.error.is_none() {
                        window.set_source_message(summary.message().into());
                    }
                }
                Err(error) => {
                    // 失败保持弹窗打开；安全中文原因已由 Feature 写入 snapshot.error，原始错误只进日志。
                    eprintln!("导入书源失败（技术细节）：{error}");
                    apply_source_snapshot(&window, &state, &snapshot);
                    if snapshot.error.is_none() {
                        window.set_source_error("导入书源失败，请稍后重试".into());
                    }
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
            clear_source_error(&state, &window);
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
            clear_source_error(&state, &window);
            let snapshot = { state.borrow().host.sources().snapshot() };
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
                source_id: source_id.clone(),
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
            let rules = match super::source_rules::build_rule_edit(&state, &source_id) {
                Ok(rules) => rules,
                Err(message) => {
                    window.set_source_error(message.into());
                    return;
                }
            };
            // 保存前捕获提交名称，避免写后重投影把 toast 错用成另一条书源名称。
            let saved_name = edit.name.trim().to_string();
            let (snapshot, result) = {
                let mut borrowed = state.borrow_mut();
                let result = {
                    let now = borrowed.host.now_ms();
                    borrowed
                        .host
                        .sources_mut()
                        .update_source_with_rules(&edit, &rules, now)
                };
                let snapshot = borrowed.host.sources().snapshot();
                (snapshot, result)
            };
            match result {
                Ok(()) => {
                    let wide = window.get_layout_class() >= 2;
                    if wide {
                        // 先按 source_id 定位写后的新下标，再投影；被筛出时由快照自动收起。
                        let next_index =
                            align_source_editor_by_id(&state, &window, Some(source_id.as_str()));
                        apply_source_snapshot(&window, &state, &snapshot);
                        if window.get_show_source_editor() {
                            if let Some(index) = next_index {
                                apply_source_select(&state, &window, index);
                            }
                        }
                    } else {
                        state.borrow_mut().source_baseline = None;
                        window.set_show_source_editor(false);
                        window.set_editing_index(-1);
                        apply_source_snapshot(&window, &state, &snapshot);
                    }
                    if snapshot.error.is_none() {
                        window.set_source_message(format!("已保存「{saved_name}」").into());
                    }
                }
                Err(error) => {
                    // 失败不清空表单、不改下标；snapshot.error 已是安全中文文案，技术细节仅写日志。
                    eprintln!("保存书源失败（技术细节）：{error}");
                    apply_source_snapshot(&window, &state, &snapshot);
                    if snapshot.error.is_none() {
                        window.set_source_error("保存书源失败，请稍后重试".into());
                    }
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
