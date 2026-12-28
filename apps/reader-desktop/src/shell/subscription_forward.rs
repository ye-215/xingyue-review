//! 订阅前进恢复辅助（OBS-010）：open_subscriptions 会清空上下文，先快照源与文章再恢复。
use std::cell::RefCell;
use std::rc::Rc;

use crate::ui_model::WindowUiExt;
use crate::{AppState, ReaderSliceWindow};
use slint::ComponentHandle;

pub(crate) fn restore_subscription_forward(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (source_id, article_id) = {
        let borrowed = state.borrow();
        (
            borrowed
                .host
                .subscription()
                .active_source_id()
                .map(str::to_string)
                .or_else(|| borrowed.sub_source_ids.first().cloned()),
            borrowed.sub_active_article_id.clone(),
        )
    };
    window.invoke_open_subscriptions();
    let source_index = {
        let borrowed = state.borrow();
        source_id.and_then(|id| {
            borrowed
                .sub_source_ids
                .iter()
                .position(|item| item.as_str() == id)
        })
    };
    if let Some(source_index) = source_index {
        window.invoke_select_subscription_source(source_index as i32);
    }
    if let Some(article_id) = article_id {
        window
            .global::<crate::SubscriptionUi>()
            .invoke_open_subscription_resource(article_id.into());
    }
}
