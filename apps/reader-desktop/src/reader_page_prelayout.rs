//! 相邻章后台预排调度（XY-PLAN-025 §7.1）。
//!
//! 当前章渲染完成后按书作用域 + 当前章 + 排版规格去重提交后台任务；任务只写几何窗口
//! current±1，不修改 UI 状态，切书/离开阅读页后由布局层作用域校验丢弃过期结果。

use std::cell::RefCell;
use std::rc::Rc;

use xy_reader_app::ReaderStatus;

use crate::app_state::AppState;
use crate::navigation::Route;
use crate::ReaderSliceWindow;

pub(crate) fn schedule_neighbor_prelayout(
    state: &Rc<RefCell<AppState>>,
    _window: &ReaderSliceWindow,
) {
    let candidate = {
        let borrowed = state.borrow();
        if borrowed.routes.current() != Route::Reader
            || borrowed.host.reader().status() != &ReaderStatus::Ready
        {
            return;
        }
        borrowed.host.reader().begin_neighbor_prelayout()
    };
    let Some((key, task)) = candidate else {
        return;
    };
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.prelayout_key.as_deref() == Some(key.as_str()) {
            return;
        }
        borrowed.prelayout_key = Some(key);
    }
    let spawned = {
        let borrowed = state.borrow();
        borrowed.tasks.spawn(move || task.run(), |_, _, _| {})
    };
    if !spawned {
        state.borrow_mut().prelayout_key = None;
    }
}
