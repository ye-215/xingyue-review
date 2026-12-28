//! 阅读菜单「替换净化」手动重净回调（GAP-034，从 reader.rs 拆出控制行数）。
use crate::async_tasks::RequestGenerations;
use crate::bindings::reader::{
    dispatch_reader_chapter_task, record_reader_log, refresh_after_action,
};
use crate::*;
use xy_reader_app::safe_error_text as se;

pub(crate) fn register(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let state = state.clone();
    let ui_weak = window.as_weak();
    window
        .global::<crate::ReaderUi>()
        .on_purify_replace_rules(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (token, task, rule_count) = {
                let mut borrowed = state.borrow_mut();
                if matches!(
                    borrowed.host.reader().status(),
                    xy_reader_app::ReaderStatus::Loading
                ) {
                    return;
                }
                let rule_count = borrowed.host.reader().replace_rule_count();
                let task = if rule_count > 0 {
                    borrowed.host.reader_mut().begin_reapply_replace_filter()
                } else {
                    None
                };
                let token = if task.is_some() {
                    RequestGenerations::next(&mut borrowed.generations.reader_load)
                } else {
                    borrowed.generations.reader_load
                };
                (token, task, rule_count)
            };
            if rule_count == 0 {
                refresh_after_action(&state, &window);
                record_reader_log(
                    &state,
                    &window,
                    "替换净化",
                    "暂无已启用替换净化规则".to_string(),
                );
                window.set_reader_toast("暂无已启用替换净化规则，正文未变化".into());
                return;
            }
            let Some(task) = task else {
                refresh_after_action(&state, &window);
                let error = state
                    .borrow()
                    .host
                    .reader()
                    .last_error()
                    .unwrap_or("当前没有可重新净化的章节")
                    .to_string();
                record_reader_log(&state, &window, "替换净化", error.clone());
                window.set_error_text(error.into());
                return;
            };
            window.set_reader_toast("正在重新净化当前章…".into());
            dispatch_reader_chapter_task(
                &state,
                &window,
                token,
                task,
                move |purified, state, window| {
                    if purified {
                        let save_error = {
                            let mut borrowed = state.borrow_mut();
                            let now = borrowed.host.now_ms();
                            borrowed.host.reader_mut().save_progress(now).err()
                        };
                        refresh_after_action(state, window);
                        if let Some(error) = save_error {
                            window
                                .set_error_text(se(&error, "保存阅读进度失败，请稍后重试").into());
                        } else {
                            let message =
                                format!("已应用 {rule_count} 条替换净化规则，正文已重新净化");
                            window.set_reader_toast(message.clone().into());
                            record_reader_log(state, window, "替换净化", message);
                        }
                    } else {
                        refresh_after_action(state, window);
                        let error = state
                            .borrow()
                            .host
                            .reader()
                            .last_error()
                            .unwrap_or("重新净化当前章失败")
                            .to_string();
                        record_reader_log(state, window, "替换净化", error.clone());
                        window.set_error_text(error.into());
                    }
                },
            );
        });
}
