//! AsyncTasks 提交失败（OBS-051）的页面级兜底：复位 loading/busy 并给出可读中文错误。
//! 只处理提交失败路径；正常后台结果回填仍在各 binder。

use crate::*;
use xy_reader_app::ReadingError;

pub(crate) fn candidates_failed(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    token: u64,
    requested_book: &str,
) {
    let snapshot = {
        let mut borrowed = state.borrow_mut();
        if borrowed.generations.switch_candidates != token {
            return;
        }
        borrowed
            .host
            .book_switch_mut()
            .apply_load_candidates_result(
                requested_book,
                Err(ReadingError::InvalidInput(
                    "换源候选加载暂不可用，请稍后重试".into(),
                )),
            )
    };
    let query = window.get_switch_query().to_string();
    apply_book_switch_snapshot(state, window, &snapshot, &query);
}

pub(crate) fn confirm_failed(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    token: u64,
) {
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.generations.switch_confirm != token {
            return;
        }
        drop(
            borrowed
                .host
                .book_switch_mut()
                .apply_switch_result(Err(ReadingError::InvalidInput(
                    "切换书源暂不可用，请稍后重试".into(),
                ))),
        );
    }
    let query = window.get_switch_query().to_string();
    let snapshot = state.borrow().host.book_switch().snapshot();
    apply_book_switch_snapshot(state, window, &snapshot, &query);
    window.set_switch_error("切换书源暂不可用，请稍后重试".into());
}

pub(crate) fn home_refresh_failed(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    token: u64,
    context: xy_reader_app::HomeRefreshContext,
) {
    let snapshot = {
        let mut borrowed = state.borrow_mut();
        if borrowed.generations.home_refresh != token {
            return;
        }
        borrowed
            .host
            .home_mut()
            .apply_refresh_result(context, Err("首页刷新暂不可用，请稍后重试".to_string()))
    };
    apply_home_snapshot(state, window, &snapshot);
}
