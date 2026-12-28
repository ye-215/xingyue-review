use crate::form_state::{PendingConfirm, RuleFormBaseline, RuleNavAction};
use crate::navigation::Route;
use crate::*;
use xy_reader_app::{
    parse_rule_sort_order, parse_rule_timeout_ms, safe_error_text as se, DictRuleInput,
    ReplaceRuleInput, Rule, RuleKind, RuleState, TxtTocRuleInput,
};
pub(crate) fn apply_rule_snapshot(window: &ReaderSliceWindow, snapshot: &RuleState) {
    let items: Vec<RuleItem> = snapshot
        .items
        .iter()
        .enumerate()
        .map(|(index, rule)| {
            let summary = match rule {
                Rule::Replace(item) => {
                    let scope = match (item.scope_title, item.scope_content) {
                        (true, true) => "标题+正文",
                        (true, false) => "标题",
                        _ => "正文",
                    };
                    let group = if item.group_name.is_empty() {
                        String::new()
                    } else {
                        format!("[{}] ", item.group_name)
                    };
                    format!(
                        "{}{} → {} · {}",
                        group, item.pattern, item.replacement, scope
                    )
                }
                Rule::Txt(item) => format!(
                    "章节：{} · 卷：{}",
                    if item.chapter_rule.is_empty() {
                        "—"
                    } else {
                        &item.chapter_rule
                    },
                    if item.volume_rule.is_empty() {
                        "—"
                    } else {
                        &item.volume_rule
                    }
                ),
                Rule::Dict(item) => item.url_rule.clone(),
            };
            RuleItem {
                index: index as i32,
                title: rule.name().to_string().into(),
                summary: summary.into(),
                state: if rule.is_enabled() {
                    "已启用"
                } else {
                    "已停用"
                }
                .into(),
                enabled: rule.is_enabled(),
            }
        })
        .collect();
    window.set_rule_items(slint::ModelRc::new(slint::VecModel::from(items)));
    let kind_index = match snapshot.kind {
        RuleKind::Replace => 0,
        RuleKind::Txt => 1,
        RuleKind::Dict => 2,
    };
    window.set_rule_kind(kind_index);
    window.set_rule_message(snapshot.message.clone().unwrap_or_default().into());
    window.set_rule_error(snapshot.error.clone().unwrap_or_default().into());
}
pub(crate) fn reset_rule_form(window: &ReaderSliceWindow, kind: RuleKind) {
    window.set_rule_name("".into());
    window.set_rule_group("".into());
    window.set_rule_pattern("".into());
    window.set_rule_replacement("".into());
    window.set_rule_is_regex(true);
    window.set_rule_scope_title(false);
    window.set_rule_scope_content(true);
    window.set_rule_scope("".into());
    window.set_rule_exclude_scope("".into());
    window.set_rule_timeout("3000".into());
    window.set_rule_chapter("".into());
    window.set_rule_volume("".into());
    window.set_rule_example("".into());
    window.set_rule_url("".into());
    window.set_rule_show("".into());
    window.set_rule_enabled(true);
    window.set_rule_order("0".into());
    window.set_editing_rule_index(-1);
    window.set_rule_kind(match kind {
        RuleKind::Replace => 0,
        RuleKind::Txt => 1,
        RuleKind::Dict => 2,
    });
    window.set_show_rule_editor(false);
}
pub(crate) fn prefill_rule_form(window: &ReaderSliceWindow, rule: &Rule) {
    reset_rule_form(window, rule.kind());
    window.set_rule_name(rule.name().into());
    match rule {
        Rule::Replace(item) => {
            window.set_rule_group(item.group_name.clone().into());
            window.set_rule_pattern(item.pattern.clone().into());
            window.set_rule_replacement(item.replacement.clone().into());
            window.set_rule_is_regex(item.is_regex);
            window.set_rule_scope_title(item.scope_title);
            window.set_rule_scope_content(item.scope_content);
            window.set_rule_scope(item.scope.clone().into());
            window.set_rule_exclude_scope(item.exclude_scope.clone().into());
            window.set_rule_timeout(item.timeout_ms.to_string().into());
            window.set_rule_enabled(item.is_enabled);
            window.set_rule_order(item.sort_order.to_string().into());
        }
        Rule::Txt(item) => {
            window.set_rule_chapter(item.chapter_rule.clone().into());
            window.set_rule_volume(item.volume_rule.clone().into());
            window.set_rule_example(item.example.clone().into());
            window.set_rule_enabled(item.is_enabled);
            window.set_rule_order(item.sort_order.to_string().into());
        }
        Rule::Dict(item) => {
            window.set_rule_url(item.url_rule.clone().into());
            window.set_rule_show(item.show_rule.clone().into());
            window.set_rule_enabled(item.is_enabled);
            window.set_rule_order(item.sort_order.to_string().into());
        }
    }
    window.set_show_rule_editor(true);
}
fn capture_rule_baseline(window: &ReaderSliceWindow) -> RuleFormBaseline {
    RuleFormBaseline {
        kind_index: window.get_rule_kind(),
        name: window.get_rule_name().to_string(),
        group: window.get_rule_group().to_string(),
        pattern: window.get_rule_pattern().to_string(),
        replacement: window.get_rule_replacement().to_string(),
        is_regex: window.get_rule_is_regex(),
        scope_title: window.get_rule_scope_title(),
        scope_content: window.get_rule_scope_content(),
        scope: window.get_rule_scope().to_string(),
        exclude_scope: window.get_rule_exclude_scope().to_string(),
        timeout: window.get_rule_timeout().to_string(),
        chapter: window.get_rule_chapter().to_string(),
        volume: window.get_rule_volume().to_string(),
        example: window.get_rule_example().to_string(),
        url: window.get_rule_url().to_string(),
        dict_show: window.get_rule_show().to_string(),
        enabled: window.get_rule_enabled(),
        order: window.get_rule_order().to_string(),
    }
}
fn is_rule_dirty(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) -> bool {
    if !window.get_show_rule_editor() {
        return false;
    }
    let borrowed = state.borrow();
    borrowed
        .rule_baseline
        .as_ref()
        .map(|baseline| *baseline != capture_rule_baseline(window))
        .unwrap_or(false)
}
fn rule_kind_at(index: i32) -> RuleKind {
    match index {
        1 => RuleKind::Txt,
        2 => RuleKind::Dict,
        _ => RuleKind::Replace,
    }
}
/// 统一执行规则页导航；未保存修改先弹“放弃修改？”确认（XY-DESIGN-005 §2.2）。
pub(crate) fn apply_rule_nav_action(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    action: RuleNavAction,
    confirmed: bool,
) {
    if !confirmed && is_rule_dirty(state, window) {
        open_confirm(state, window, PendingConfirm::DiscardRule(action));
        return;
    }
    match action {
        RuleNavAction::Close => {
            state.borrow_mut().rule_baseline = None;
            {
                let mut borrowed = state.borrow_mut();
                borrowed.host.rules_mut().cancel_edit();
                if borrowed.routes.current() == Route::Rules {
                    borrowed.routes.back();
                } else {
                    borrowed.routes.clear_to(Route::Shelf);
                }
            }
            window.set_show_rule_editor(false);
            sync_route_projection(state, window);
            if state.borrow().routes.current() == Route::Shelf {
                let query = window.get_shelf_query().to_string();
                refresh_shelf_view(state, window, &query);
            }
        }
        RuleNavAction::CancelEdit => {
            state.borrow_mut().rule_baseline = None;
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                let snapshot = borrowed.host.rules_mut().cancel_edit();
                snapshot
            };
            apply_rule_snapshot(window, &snapshot);
            reset_rule_form(window, snapshot.kind);
        }
        RuleNavAction::SelectKind(kind) => {
            state.borrow_mut().rule_baseline = None;
            let kind = rule_kind_at(kind);
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.rules_mut().select_kind(kind)
            };
            apply_rule_snapshot(window, &snapshot);
            reset_rule_form(window, kind);
        }
        RuleNavAction::New => {
            state.borrow_mut().rule_baseline = None;
            let kind = rule_kind_at(window.get_rule_kind());
            reset_rule_form(window, kind);
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.rules_mut().begin_create()
            };
            apply_rule_snapshot(window, &snapshot);
            window.set_show_rule_editor(true);
            state.borrow_mut().rule_baseline = Some(capture_rule_baseline(window));
        }
        RuleNavAction::Edit(index) => {
            state.borrow_mut().rule_baseline = None;
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.rules_mut().begin_edit(index)
            };
            apply_rule_snapshot(window, &snapshot);
            let editing = {
                let borrowed = state.borrow();
                borrowed.host.rules().editing().cloned()
            };
            if let Some(rule) = editing {
                prefill_rule_form(window, &rule);
                window.set_editing_rule_index(index as i32);
                state.borrow_mut().rule_baseline = Some(capture_rule_baseline(window));
            } else {
                window.set_show_rule_editor(false);
            }
        }
    }
}
pub(crate) fn open_rules_view(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    kind_index: i32,
) {
    let kind = rule_kind_at(kind_index);
    let snapshot = {
        let mut borrowed = state.borrow_mut();
        borrowed.rule_baseline = None;
        borrowed.host.rules_mut().select_kind(kind)
    };
    apply_rule_snapshot(window, &snapshot);
    reset_rule_form(window, kind);
    window.set_rule_message(String::new().into());
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() != Route::Maintenance {
            borrowed.routes.clear_to(Route::Shelf);
        }
        borrowed.routes.push(Route::Rules);
    }
    sync_route_projection(state, window);
}

pub(crate) fn delete_rule_confirmed(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    index: usize,
) {
    let now = state.borrow().host.now_ms();
    let (result, snapshot) = {
        let mut borrowed = state.borrow_mut();
        // 失败记录在 RuleFeature.last_error，由 snapshot/规则页展示。
        let result = borrowed.host.rules_mut().delete(index, now);
        let snapshot = borrowed.host.rules().snapshot();
        (result, snapshot)
    };
    apply_rule_snapshot(window, &snapshot);
    if let Err(error) = result {
        window.set_rule_error(se(&error, "删除规则失败，请稍后重试").into());
    }
    if state.borrow().host.rules().editing().is_none() {
        state.borrow_mut().rule_baseline = None;
        window.set_show_rule_editor(false);
    }
}

/// 登记规则中心回调（XY-IMPL-020 R-2e）：分类切换、编辑、启停、删除与保存。
pub(crate) fn install_rule_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_rules(move |kind| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_rules_view(&state, &window, kind);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_rules(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_rule_nav_action(&state, &window, RuleNavAction::Close, false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_select_rule_kind(move |kind| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_rule_nav_action(&state, &window, RuleNavAction::SelectKind(kind), false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_new_rule(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_rule_nav_action(&state, &window, RuleNavAction::New, false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_edit_rule(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_rule_nav_action(
                &state,
                &window,
                RuleNavAction::Edit(index.max(0) as usize),
                false,
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_delete_rule(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = index.max(0) as usize;
            let exists = state
                .borrow()
                .host
                .rules()
                .snapshot()
                .items
                .get(index)
                .is_some();
            if !exists {
                return;
            }
            open_confirm(&state, &window, PendingConfirm::DeleteRule(index));
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_rule(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let now = state.borrow().host.now_ms();
            let (result, snapshot) = {
                let mut borrowed = state.borrow_mut();
                let result = borrowed
                    .host
                    .rules_mut()
                    .toggle_enabled(index.max(0) as usize, now);
                let snapshot = borrowed.host.rules().snapshot();
                (result, snapshot)
            };
            apply_rule_snapshot(&window, &snapshot);
            if let Err(error) = result {
                window.set_rule_error(se(&error, "更新规则状态失败，请稍后重试").into());
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_cancel_rule_edit(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            apply_rule_nav_action(&state, &window, RuleNavAction::CancelEdit, false);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_save_rule(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let order = match parse_rule_sort_order(window.get_rule_order().as_str()) {
                Ok(value) => value,
                Err(error) => {
                    window.set_rule_error(error.into());
                    return;
                }
            };
            let timeout_ms = if window.get_rule_kind() == 0 {
                match parse_rule_timeout_ms(window.get_rule_timeout().as_str()) {
                    Ok(value) => value,
                    Err(error) => {
                        window.set_rule_error(error.into());
                        return;
                    }
                }
            } else {
                0
            };
            let (result, snapshot) = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                let editing_id = borrowed
                    .host
                    .rules()
                    .editing()
                    .map(|rule| rule.id().to_string());
                let name = window.get_rule_name().to_string();
                let enabled = window.get_rule_enabled();
                let result = match window.get_rule_kind() {
                    1 => borrowed.host.rules_mut().save_txt(
                        TxtTocRuleInput {
                            id: editing_id,
                            name,
                            chapter_rule: window.get_rule_chapter().to_string(),
                            volume_rule: window.get_rule_volume().to_string(),
                            example: window.get_rule_example().to_string(),
                            is_enabled: enabled,
                            sort_order: order,
                        },
                        now,
                    ),
                    2 => borrowed.host.rules_mut().save_dict(
                        DictRuleInput {
                            id: editing_id,
                            name,
                            url_rule: window.get_rule_url().to_string(),
                            show_rule: window.get_rule_show().to_string(),
                            is_enabled: enabled,
                            sort_order: order,
                        },
                        now,
                    ),
                    _ => borrowed.host.rules_mut().save_replace(
                        ReplaceRuleInput {
                            id: editing_id,
                            name,
                            group_name: window.get_rule_group().to_string(),
                            pattern: window.get_rule_pattern().to_string(),
                            replacement: window.get_rule_replacement().to_string(),
                            is_regex: window.get_rule_is_regex(),
                            scope_title: window.get_rule_scope_title(),
                            scope_content: window.get_rule_scope_content(),
                            scope: window.get_rule_scope().to_string(),
                            exclude_scope: window.get_rule_exclude_scope().to_string(),
                            timeout_ms,
                            is_enabled: enabled,
                            sort_order: order,
                        },
                        now,
                    ),
                };
                let snapshot = borrowed.host.rules().snapshot();
                (result, snapshot)
            };
            apply_rule_snapshot(&window, &snapshot);
            if result.is_ok() {
                state.borrow_mut().rule_baseline = None;
                window.set_show_rule_editor(false);
                window.set_editing_rule_index(-1);
            }
        });
    }

    {
        let ui_weak = window.as_weak();
        window.on_toggle_rule_regex(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_rule_is_regex(!window.get_rule_is_regex());
            }
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_toggle_rule_scope_title(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_rule_scope_title(!window.get_rule_scope_title());
            }
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_toggle_rule_scope_content(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_rule_scope_content(!window.get_rule_scope_content());
            }
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_toggle_rule_enabled(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_rule_enabled(!window.get_rule_enabled());
            }
        });
    }
}
