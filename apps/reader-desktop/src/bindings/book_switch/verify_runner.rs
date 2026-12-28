use super::*;

/// GAP-036：逐条校验异步串行执行；结果经代次令牌校验，避免关闭/重开后旧任务回写。
pub(super) fn tick(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (task, detail_key, source_name, token, total) = {
        let mut borrowed = state.borrow_mut();
        if !borrowed.book_switch_verify_running || borrowed.book_switch_verify_inflight {
            return;
        }
        let total = borrowed.host.book_switch().candidates().len();
        if borrowed.book_switch_verify_done >= total {
            let ok = borrowed.book_switch_verify_ok;
            borrowed.book_switch_verify_running = false;
            borrowed.book_switch_verify_inflight = false;
            let query = window.get_switch_query().to_string();
            let snapshot = borrowed.host.book_switch().snapshot();
            drop(borrowed);
            apply_book_switch_snapshot(&state, &window, &snapshot, &query);
            sync_reader_overlays(&state, &window);
            window.set_reader_toast(format!("书源校验完成 · {ok} 个可用").into());
            return;
        }
        let candidate = borrowed
            .host
            .book_switch()
            .candidates()
            .get(borrowed.book_switch_verify_done)
            .cloned();
        let Some(candidate) = candidate else {
            borrowed.book_switch_verify_running = false;
            borrowed.book_switch_verify_inflight = false;
            return;
        };
        borrowed.book_switch_verify_inflight = true;
        let token = RequestGenerations::next(&mut borrowed.generations.switch_verify);
        let task = borrowed
            .host
            .book_switch()
            .prepare_verify_candidate(&candidate.detail_key);
        (
            task,
            candidate.detail_key,
            candidate.source_name,
            token,
            total,
        )
    };
    let query = window.get_switch_query().to_string();
    let snapshot = state.borrow().host.book_switch().snapshot();
    apply_book_switch_snapshot(&state, &window, &snapshot, &query);
    sync_reader_overlays(&state, &window);
    let requested_name = source_name.clone();
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |result, state, window| {
            let (finished, toast, log_line) = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.switch_verify != token
                    || !borrowed.book_switch_verify_running
                {
                    borrowed.book_switch_verify_inflight = false;
                    return;
                }
                borrowed.book_switch_verify_inflight = false;
                let ok = result.is_ok();
                borrowed
                    .book_switch_verify_status
                    .insert(detail_key.clone(), if ok { 1 } else { 2 });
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
        },
    );
    if !spawned {
        let mut borrowed = state.borrow_mut();
        borrowed.book_switch_verify_inflight = false;
        borrowed.book_switch_verify_running = false;
        let query = window.get_switch_query().to_string();
        let snapshot = borrowed.host.book_switch().snapshot();
        drop(borrowed);
        apply_book_switch_snapshot(&state, &window, &snapshot, &query);
        sync_reader_overlays(&state, &window);
        window.set_reader_toast("校验任务暂不可用，请稍后重试".into());
    }
}
