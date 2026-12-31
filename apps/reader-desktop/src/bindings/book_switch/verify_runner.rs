use super::*;
use xy_reader_app::{ReadingError, VerifiedSourceCandidate};

/// GAP-036：逐条校验任务提交到换源补齐/校验共用许可池（并发 8，不占搜索 lane）；
/// 结果经代次令牌校验，避免关闭/重开后旧任务回写。
pub(super) fn tick(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let mut submitted = false;
    let mut finished = false;
    {
        let mut borrowed = state.borrow_mut();
        if !borrowed.book_switch_verify_running || borrowed.book_switch_verify_inflight {
            return;
        }
        let total = borrowed.host.book_switch().candidates().len();
        if borrowed.book_switch_verify_done >= total {
            borrowed.book_switch_verify_running = false;
            borrowed.book_switch_verify_inflight = false;
            finished = true;
        } else if let Some(candidate) = borrowed
            .host
            .book_switch()
            .candidates()
            .get(borrowed.book_switch_verify_done)
            .cloned()
        {
            borrowed.book_switch_verify_inflight = true;
            let token = RequestGenerations::next(&mut borrowed.generations.switch_verify);
            let task = borrowed
                .host
                .book_switch()
                .prepare_verify_candidate(&candidate.detail_key);
            submitted = borrowed.switch_enrich_pool.submit_verify(token, task);
            if !submitted {
                borrowed.book_switch_verify_inflight = false;
                borrowed.book_switch_verify_running = false;
            }
        } else {
            borrowed.book_switch_verify_running = false;
            borrowed.book_switch_verify_inflight = false;
            finished = true;
        }
    }
    let query = window.get_switch_query().to_string();
    let snapshot = state.borrow().host.book_switch().snapshot();
    apply_book_switch_snapshot(&state, &window, &snapshot, &query);
    sync_reader_overlays(&state, &window);
    if finished {
        let ok = state.borrow().book_switch_verify_ok;
        window.set_reader_toast(format!("书源校验完成 · {ok} 个可用").into());
    } else if !submitted {
        window.set_reader_toast("校验任务暂不可用，请稍后重试".into());
    }
}

pub(super) fn apply_result(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    detail_key: &str,
    result: Result<VerifiedSourceCandidate, ReadingError>,
    token: u64,
) {
    let (finished, toast, log_line) = {
        let mut borrowed = state.borrow_mut();
        if borrowed.generations.switch_verify != token || !borrowed.book_switch_verify_running {
            borrowed.book_switch_verify_inflight = false;
            return;
        }
        borrowed.book_switch_verify_inflight = false;
        let requested_name = borrowed
            .host
            .book_switch()
            .candidates()
            .iter()
            .find(|candidate| candidate.detail_key == detail_key)
            .map(|candidate| candidate.source_name.clone())
            .unwrap_or_else(|| detail_key.to_string());
        let total = borrowed.host.book_switch().candidates().len();
        let ok = result.is_ok();
        borrowed
            .book_switch_verify_status
            .insert(detail_key.to_string(), if ok { 1 } else { 2 });
        if ok {
            borrowed.book_switch_verify_ok += 1;
        }
        borrowed.book_switch_verify_done += 1;
        let done = borrowed.book_switch_verify_done;
        let ok_count = borrowed.book_switch_verify_ok;
        let log_line = match result {
            Ok(verified) => format!(
                "校验「{}」：可用，共 {} 章",
                requested_name, verified.chapter_count
            ),
            Err(error) => format!(
                "校验「{}」失败：{}",
                requested_name,
                se(&error, "目标书源暂不可用")
            ),
        };
        let (finished, toast) = if done >= total {
            borrowed.book_switch_verify_running = false;
            (true, format!("书源校验完成 · {} 个可用", ok_count))
        } else if ok {
            (false, String::new())
        } else {
            (false, format!("{}: 校验失败，暂不可用", requested_name))
        };
        (finished, toast, log_line)
    };
    let query = window.get_switch_query().to_string();
    let snapshot = state.borrow().host.book_switch().snapshot();
    apply_book_switch_snapshot(state, window, &snapshot, &query);
    sync_reader_overlays(state, window);
    if finished || !toast.is_empty() {
        window.set_reader_toast(toast.into());
    }
    record_reader_log(state, window, "换源", log_line);
}
