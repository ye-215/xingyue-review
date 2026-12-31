use super::*;

pub(super) fn explore_form_baseline(window: &ReaderSliceWindow) -> ExploreFormBaseline {
    let ui = window.global::<ExploreUi>();
    ExploreFormBaseline {
        name: ui.get_edit_name().to_string(),
        comment: ui.get_edit_comment().to_string(),
        groups: ui.get_edit_groups().to_string(),
        explore: ui.get_edit_explore(),
    }
}

pub(super) fn is_explore_form_dirty(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> bool {
    if !window.global::<ExploreUi>().get_edit_visible() {
        return false;
    }
    state
        .borrow()
        .explore_form_baseline
        .as_ref()
        .is_some_and(|baseline| *baseline != explore_form_baseline(window))
}

pub(super) fn close_explore_editor(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.explore_editing_source_id = None;
        borrowed.explore_form_baseline = None;
    }
    let ui = window.global::<ExploreUi>();
    ui.set_edit_visible(false);
    ui.set_edit_error("".into());
}

pub(super) fn open_explore_editor(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: &str,
) {
    let entry = {
        let borrowed = state.borrow();
        borrowed
            .host
            .explore()
            .state()
            .entries
            .iter()
            .find(|entry| entry.source_id == source_id)
            .cloned()
    };
    let Some(entry) = entry else {
        window
            .global::<ExploreUi>()
            .set_entries_error("发现源不存在或已不可用".into());
        return;
    };
    state.borrow_mut().explore_editing_source_id = Some(entry.source_id.clone());
    {
        let ui = window.global::<ExploreUi>();
        ui.set_edit_source_id(entry.source_id.clone().into());
        ui.set_edit_name(entry.name.clone().into());
        ui.set_edit_comment(entry.comment.clone().into());
        ui.set_edit_groups(entry.group_names.join(", ").into());
        ui.set_edit_explore(entry.is_explore_enabled);
        ui.set_edit_error("".into());
        ui.set_edit_visible(true);
    }
    state.borrow_mut().explore_form_baseline = Some(explore_form_baseline(window));
}

pub(super) fn save_explore_editor(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let ui = window.global::<ExploreUi>();
    let source_id = ui.get_edit_source_id().to_string();
    let edit = ExploreSourceEdit {
        source_id: source_id.clone(),
        name: ui.get_edit_name().to_string(),
        comment: ui.get_edit_comment().to_string(),
        group_names: ui
            .get_edit_groups()
            .to_string()
            .split([',', '，'])
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .collect(),
        is_explore_enabled: ui.get_edit_explore(),
    };
    let result = {
        let mut borrowed = state.borrow_mut();
        let now = borrowed.host.now_ms();
        borrowed.host.explore_mut().update_source(&edit, now)
    };
    match result {
        Ok(()) => {
            close_explore_editor(state, window);
            apply_explore_state(state, window);
        }
        Err(error) => {
            window
                .global::<ExploreUi>()
                .set_edit_error(safe_error_text(&error, "保存发现源失败，请稍后重试").into());
        }
    }
}

pub(super) fn refresh_source_after_pin_error(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    result: Result<(), ReadingError>,
) {
    if let Err(error) = result {
        window
            .global::<ExploreUi>()
            .set_entries_error(safe_error_text(&error, "更新置顶状态失败，请稍后重试").into());
    }
    apply_explore_state(state, window);
    sync_route_projection(state, window);
}
