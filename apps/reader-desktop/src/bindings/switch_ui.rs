//! 换源会话 UI 属性/回调的 WindowUiExt 扩展（Phase 3），避免继续膨胀 `ui_model.rs`。

use slint::ComponentHandle;

use crate::{ReaderSliceWindow, ReaderUi};

pub(crate) trait SwitchSessionUiExt {
    fn set_switch_session_running(&self, value: bool);
    fn set_switch_session_paused(&self, value: bool);
    fn on_continue_switch_search<F: Fn() + 'static>(&self, callback: F);
    fn on_stop_switch_search<F: Fn() + 'static>(&self, callback: F);
}

impl SwitchSessionUiExt for ReaderSliceWindow {
    fn set_switch_session_running(&self, value: bool) {
        self.global::<ReaderUi>().set_switch_session_running(value);
    }
    fn set_switch_session_paused(&self, value: bool) {
        self.global::<ReaderUi>().set_switch_session_paused(value);
    }
    fn on_continue_switch_search<F: Fn() + 'static>(&self, callback: F) {
        self.global::<ReaderUi>()
            .on_continue_switch_search(callback);
    }
    fn on_stop_switch_search<F: Fn() + 'static>(&self, callback: F) {
        self.global::<ReaderUi>().on_stop_switch_search(callback);
    }
}
