//! 平台 Shell 装配层（XY-ARCH-008 §5）。

mod overlay;
mod window;

pub(crate) use overlay::{Overlay, OverlayStack};
pub(crate) use window::{
    create_window, install_close_handler, install_shortcut_handlers, install_window_observer,
    load_window_memory, SavedNavigation,
};
