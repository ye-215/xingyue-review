//! 滚动视口合帧渲染与选区字符模型投影（XY-IMPL-089）。
//!
//! 滚轮/触控板/拖动滚动条按 16ms 单次定时器合并为每帧最多一次视口合成；逐字几何仅在
//! 选区激活或滚动选区跟随重建时投影给 Slint，常规翻页/滚动不再重建整页字符模型。

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;

use crate::app_state::AppState;
use crate::navigation::Route;
use crate::ui_model::WindowUiExt;
use crate::{ReaderSliceWindow, ReaderUi};

use super::reader::render_scroll_from_state;

/// 取消尚未触发的滚动视口合帧渲染（重排/翻页/离开阅读前调用，避免旧帧覆盖新页面）。
pub(crate) fn cancel_scroll_render(state: &Rc<RefCell<AppState>>) {
    let mut borrowed = state.borrow_mut();
    borrowed.reader_scroll_render_pending = false;
    borrowed.reader_scroll_render_timer = None;
}

/// 合并高频滚轮/触控板/拖动事件：16ms 内最多合成一次滚动视口，避免每事件同步整视口渲染造成积压。
pub(crate) fn schedule_scroll_render(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.reader_scroll_render_pending {
            return;
        }
        borrowed.reader_scroll_render_pending = true;
    }
    let state_weak = Rc::downgrade(state);
    let window_weak = window.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::SingleShot,
        std::time::Duration::from_millis(16),
        move || {
            let (Some(state), Some(window)) = (state_weak.upgrade(), window_weak.upgrade()) else {
                return;
            };
            let should_render = {
                let mut borrowed = state.borrow_mut();
                if !borrowed.reader_scroll_render_pending {
                    return;
                }
                borrowed.reader_scroll_render_pending = false;
                borrowed.routes.current() == Route::Reader && borrowed.reader_scroll_active
            };
            if should_render {
                render_scroll_from_state(&state, &window, false);
            }
        },
    );
    state.borrow_mut().reader_scroll_render_timer = Some(timer);
}

/// 立即冲刷待渲染的滚动帧（拖动结束/保存前）；返回是否实际执行渲染。
pub(crate) fn flush_pending_scroll_render(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let should_render = {
        let mut borrowed = state.borrow_mut();
        if !borrowed.reader_scroll_render_pending {
            false
        } else {
            borrowed.reader_scroll_render_pending = false;
            borrowed.routes.current() == Route::Reader && borrowed.reader_scroll_active
        }
    };
    if should_render {
        render_scroll_from_state(state, window, false);
    }
}

/// 仅在选区激活或滚动选区跟随重建时，把当前页/视口的字符几何投影给 Slint；
/// 常规翻页与滚动不再为每个字符创建矩形项（XY-IMPL-089）。
pub(crate) fn project_cells(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, side: u8) {
    let cells = {
        let borrowed = state.borrow();
        if side == 1 {
            borrowed.reader_page_geometry_right.to_slint_cells()
        } else {
            borrowed.reader_page_geometry.to_slint_cells()
        }
    };
    let model = slint::ModelRc::new(slint::VecModel::from(cells));
    if side == 1 {
        window.global::<ReaderUi>().set_reader_cells_right(model);
    } else {
        window.set_reader_cells(model);
    }
}
