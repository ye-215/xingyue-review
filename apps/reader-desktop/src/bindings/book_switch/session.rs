use super::*;
use crate::bindings::book_switch::verify_runner;
use crate::switch_enrich::SwitchPoolOutcome;
use xy_reader_app::BookSwitchRunLimits;

pub(crate) fn switch_run_limits() -> BookSwitchRunLimits {
    use xy_reader_source::policy;
    BookSwitchRunLimits {
        first_source_timeout_ms: policy::SWITCH_FIRST_ROUND_SOURCE_TIMEOUT_MS,
        first_soft_deadline_ms: policy::SWITCH_FIRST_ROUND_SOFT_DEADLINE_MS,
        second_source_timeout_ms: policy::SWITCH_SECOND_ROUND_SOURCE_TIMEOUT_MS,
        second_soft_deadline_ms: policy::SWITCH_SECOND_ROUND_SOFT_DEADLINE_MS,
        enrich_timeout_ms: policy::CANDIDATE_ENRICHMENT_TIMEOUT_MS,
    }
}

pub(crate) fn refresh_switch_projection(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let query = window.get_switch_query().to_string();
    let snapshot = state.borrow().host.book_switch().snapshot();
    apply_book_switch_snapshot(state, window, &snapshot, &query);
}

/// 换源会话继续/停止回调（与搜索会话共用 lane 单会话约束）。
pub(crate) fn continue_switch_search(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (token, task) = {
        let mut borrowed = state.borrow_mut();
        let Some(task) = borrowed.host.book_switch_mut().continue_load_candidates() else {
            return;
        };
        (borrowed.generations.switch_candidates, task)
    };
    refresh_switch_projection(state, window);
    if state.borrow().search_lane.submit_switch(token, task) {
        fill_switch_enrichment(state);
    } else {
        let mut borrowed = state.borrow_mut();
        if borrowed.generations.switch_candidates == token {
            borrowed
                .host
                .book_switch_mut()
                .apply_switch_search_error(ReadingError::InvalidInput(
                    "换源搜索服务暂时不可用，请稍后重试".into(),
                ));
        }
        drop(borrowed);
        refresh_switch_projection(state, window);
    }
}

pub(crate) fn stop_switch_search(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    if state
        .borrow_mut()
        .host
        .book_switch_mut()
        .stop_load_candidates()
    {
        refresh_switch_projection(state, window);
    }
}

/// 从换源会话按候选顺序取补齐任务填入独立许可池；池满即停，下一帧继续，不丢任务。
pub(crate) fn fill_switch_enrichment(state: &Rc<RefCell<AppState>>) {
    loop {
        let (generation, task) = {
            let mut borrowed = state.borrow_mut();
            let Some(task) = borrowed.host.book_switch_mut().peek_enrichment_task() else {
                break;
            };
            (borrowed.generations.switch_candidates, task)
        };
        let detail_key = task.detail_key().to_string();
        if !state.borrow().switch_enrich_pool.submit(generation, task) {
            break;
        }
        state
            .borrow_mut()
            .host
            .book_switch_mut()
            .mark_enrichment_dispatched(&detail_key);
    }
}

/// 16ms 轮询应用补齐结果：仅合并对应候选行；旧代次/已关闭会话结果丢弃。
pub(crate) fn apply_switch_enrich_events(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    batch: Vec<(u64, (u64, SwitchPoolOutcome))>,
) {
    let mut changed = false;
    {
        let mut borrowed = state.borrow_mut();
        let current = borrowed.generations.switch_candidates;
        let verify_current = borrowed.generations.switch_verify;
        for (generation, (inner_generation, outcome)) in batch {
            match outcome {
                SwitchPoolOutcome::Enrich(outcome) => {
                    if generation != current {
                        continue;
                    }
                    borrowed
                        .host
                        .book_switch_mut()
                        .apply_enrichment_result(&outcome.detail_key, outcome.result);
                    changed = true;
                }
                SwitchPoolOutcome::Verify { detail_key, result } => {
                    if inner_generation != verify_current {
                        continue;
                    }
                    drop(borrowed);
                    verify_runner::apply_result(
                        state,
                        window,
                        &detail_key,
                        result,
                        inner_generation,
                    );
                    borrowed = state.borrow_mut();
                    changed = true;
                }
            }
        }
    }
    if changed {
        refresh_switch_projection(state, window);
        fill_switch_enrichment(state);
    }
}
