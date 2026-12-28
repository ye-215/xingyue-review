use crate::form_state::PendingConfirm;
use crate::shell::Overlay;
use crate::*;

/// 打开统一确认框（最高层浮层）；Esc/遮罩/取消只关闭确认框并保留编辑内容。
pub(crate) fn open_confirm(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    pending: PendingConfirm,
) {
    let title = pending.title();
    let message = pending.message();
    let confirm_label = pending.confirm_label();
    let cancel_label = pending.cancel_label();
    {
        let mut borrowed = state.borrow_mut();
        borrowed.pending_confirm = Some(pending);
        borrowed.overlays.push(Overlay::Confirm);
    }
    window.set_confirm_visible(true);
    window.set_confirm_title(title.into());
    window.set_confirm_message(message.into());
    window.set_confirm_label(confirm_label.into());
    window.set_confirm_cancel_label(cancel_label.into());
    window.set_confirm_danger(true);
    sync_reader_overlays(state, window);
}

pub(crate) fn close_confirm_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.pending_confirm = None;
        borrowed.overlays.remove(Overlay::Confirm);
    }
    window.set_confirm_visible(false);
    sync_reader_overlays(state, window);
}

/// 取消确认：不修改数据/表单，焦点回到原触发上下文由页面保留。
pub(crate) fn cancel_confirm(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    close_confirm_view(state, window);
}

/// 确认后执行待定动作。
pub(crate) fn accept_confirm(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let Some(pending) = state.borrow().pending_confirm.clone() else {
        close_confirm_view(state, window);
        return;
    };
    close_confirm_view(state, window);
    match pending {
        PendingConfirm::DiscardRule(action) => {
            apply_rule_nav_action(state, window, action, true);
        }
        PendingConfirm::DiscardSource(action) => {
            apply_source_nav_action(state, window, action, true);
        }
        PendingConfirm::DeleteRule(index) => {
            delete_rule_confirmed(state, window, index);
        }
        PendingConfirm::DeleteBookmark(index) => {
            remove_bookmark_confirmed(state, window, index);
        }
        PendingConfirm::DiscardExploreSource(action) => {
            resume_explore_exit(state, window, action, true);
        }
        PendingConfirm::DeleteSelectedBooks => {
            confirm_delete_selected_books(state, window);
        }
        PendingConfirm::DeleteBookGroup(group_id) => {
            confirm_delete_book_group(state, window, &group_id);
        }
        PendingConfirm::ClearCache { kind } => {
            confirm_clear_cache(state, window, kind);
        }
    }
}

pub(crate) fn install_confirm_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_confirm_accept(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            accept_confirm(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_confirm_cancel(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            cancel_confirm(&state, &window);
        });
    }
}
