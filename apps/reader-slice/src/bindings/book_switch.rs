use xy_reader_core::SourceSwitchCandidate;
use xy_reader_feature::BookSwitchState;

use crate::async_tasks::RequestGenerations;
use crate::shell::Overlay;
use crate::*;

fn current_source_name(state: &Rc<RefCell<AppState>>) -> String {
    state
        .borrow()
        .host
        .reader()
        .book()
        .map(|book| book.source_name.clone())
        .unwrap_or_default()
}

fn filtered_candidates(state: &Rc<RefCell<AppState>>, query: &str) -> Vec<SourceSwitchCandidate> {
    let needle = query.trim().to_lowercase();
    let borrowed = state.borrow();
    borrowed
        .host
        .book_switch()
        .candidates()
        .iter()
        .filter(|candidate| {
            needle.is_empty()
                || candidate.source_name.to_lowercase().contains(&needle)
                || candidate.author.to_lowercase().contains(&needle)
                || candidate.name.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect()
}

pub(crate) fn apply_book_switch_snapshot(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &BookSwitchState,
    query: &str,
) {
    let current_source = current_source_name(state);
    let candidates = filtered_candidates(state, query);
    let items: Vec<SwitchCandidateItem> = candidates
        .iter()
        .enumerate()
        .map(|(index, candidate)| {
            let is_current = !current_source.is_empty() && candidate.source_name == current_source;
            SwitchCandidateItem {
                index: index as i32,
                source_name: candidate.source_name.clone().into(),
                book_name: candidate.name.clone().into(),
                author: candidate.author.clone().into(),
                chapter_count: candidate.chapter_count as i32,
                display_source: format!(
                    "{} · {}",
                    candidate.source_name,
                    if is_current { "当前" } else { "未校验" }
                )
                .into(),
                display_detail: format!("{} · {}", candidate.author, candidate.name).into(),
                chapter_count_text: format!("共 {} 章", candidate.chapter_count).into(),
                is_current,
            }
        })
        .collect();
    window.set_switch_candidates(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_switch_message(snapshot.message.clone().unwrap_or_default().into());
    window.set_switch_error(snapshot.error.clone().unwrap_or_default().into());
}

fn close_overlay(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    state.borrow_mut().overlays.remove_book_switch_family();
    sync_reader_overlays(state, window);
}

/// 打开换源时由 More 菜单切换为换源主弹层（换源顶部 ⋮ 子菜单由阅读页触发）。
fn open_switch_overlay(state: &Rc<RefCell<AppState>>) {
    let mut borrowed = state.borrow_mut();
    borrowed.overlays.remove(Overlay::ReaderMoreMenu);
    borrowed.overlays.remove_book_switch_family();
    borrowed.overlays.push(Overlay::BookSwitchMain);
}

/// 换源主弹层顶部 ⋮ 菜单的开关。
pub(crate) fn toggle_switch_options_menu(state: &Rc<RefCell<AppState>>) {
    let mut borrowed = state.borrow_mut();
    if borrowed.overlays.contains(Overlay::BookSwitchTopMenu) {
        borrowed.overlays.remove(Overlay::BookSwitchTopMenu);
    } else {
        borrowed.overlays.push(Overlay::BookSwitchTopMenu);
    }
}

/// 登记换源浮层回调（XY-IMPL-020 R-2b）；换源只在阅读页底部弹层内发生，不再切独立页面。
pub(crate) fn install_book_switch_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_book_switch(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (book_id, book_title) = {
                let borrowed = state.borrow();
                let reader = borrowed.host.reader();
                (
                    reader.book().map(|book| book.id.clone()),
                    reader.snapshot().book_title.unwrap_or_default(),
                )
            };
            let Some(book_id) = book_id else {
                return;
            };
            let (token, task, snapshot) = {
                let mut borrowed = state.borrow_mut();
                let token = RequestGenerations::next(&mut borrowed.generations.switch_candidates);
                RequestGenerations::next(&mut borrowed.generations.switch_confirm);
                let task = borrowed
                    .host
                    .book_switch_mut()
                    .prepare_load_candidates(&book_id);
                let snapshot = borrowed.host.book_switch().snapshot();
                (token, task, snapshot)
            };
            window.set_switch_book_title(book_title.into());
            window.set_switch_query("".into());
            window.set_reader_toast("".into());
            apply_book_switch_snapshot(&state, &window, &snapshot, "");
            open_switch_overlay(&state);
            sync_reader_overlays(&state, &window);
            let requested_book = book_id.clone();
            state.borrow().tasks.spawn(
                move || task.run(),
                move |result, state, window| {
                    let snapshot = {
                        let mut borrowed = state.borrow_mut();
                        if borrowed.generations.switch_candidates != token {
                            return;
                        }
                        borrowed
                            .host
                            .book_switch_mut()
                            .apply_load_candidates_result(&requested_book, result)
                    };
                    let query = window.get_switch_query().to_string();
                    apply_book_switch_snapshot(state, window, &snapshot, &query);
                },
            );
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_book_switch(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            close_overlay(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_switch_menu(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            toggle_switch_options_menu(&state);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_filter_switch_candidates(move |query| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &snapshot, query.as_str());
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_select_switch_candidate(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = window.get_switch_query().to_string();
            let candidate = filtered_candidates(&state, &query)
                .get(index.max(0) as usize)
                .cloned();
            let Some(candidate) = candidate else {
                return;
            };
            if candidate.source_name == current_source_name(&state) {
                window.set_switch_error("".into());
                window.set_reader_toast("当前已在使用该来源".into());
                return;
            }
            let now = state.borrow().host.now_ms();
            let (token, task) = {
                let mut borrowed = state.borrow_mut();
                let token = RequestGenerations::next(&mut borrowed.generations.switch_confirm);
                let task = match borrowed
                    .host
                    .book_switch_mut()
                    .prepare_switch(&candidate.detail_key, now)
                {
                    Ok(task) => task,
                    Err(error) => {
                        window.set_switch_error(error.user_message().into());
                        return;
                    }
                };
                (token, task)
            };
            let progress = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &progress, &query);
            window.set_switch_message("正在切换书源…".into());
            state.borrow().tasks.spawn(
                move || task.run(),
                move |result, state, window| {
                    let snapshot = {
                        let mut borrowed = state.borrow_mut();
                        if borrowed.generations.switch_confirm != token {
                            return;
                        }
                        borrowed.host.book_switch_mut().apply_switch_result(result)
                    };
                    let query = window.get_switch_query().to_string();
                    let snapshot_state = state.borrow().host.book_switch().snapshot();
                    match snapshot {
                        Ok(switched) => {
                            let session_error = {
                                let mut borrowed = state.borrow_mut();
                                borrowed.host.reader_mut().finish_session(now).err()
                            };
                            let book_id = switched.book_id.clone();
                            let toast = format!(
                                "已换源至「{}」，共 {} 章，进度已保留",
                                switched.source_name, switched.chapter_count
                            );
                            open_reading_async(
                                state,
                                window,
                                ReaderOpenTarget::Resume(&book_id),
                                false,
                                move |result, state, window| match result {
                                    Ok(()) => {
                                        state.borrow_mut().overlays.clear();
                                        close_overlay(state, window);
                                        window.set_reader_toast(toast.into());
                                        if let Some(error) = session_error {
                                            window.set_error_text(
                                                format!("换源成功，但结束旧阅读会话失败：{error}")
                                                    .into(),
                                            );
                                        }
                                    }
                                    Err(error) => {
                                        apply_book_switch_snapshot(
                                            state,
                                            window,
                                            &snapshot_state,
                                            &query,
                                        );
                                        window.set_switch_error(
                                            format!("换源成功，但打开新目录失败：{error}").into(),
                                        );
                                    }
                                },
                            );
                        }
                        Err(_) => {
                            apply_book_switch_snapshot(state, window, &snapshot_state, &query);
                        }
                    }
                },
            );
        });
    }
}
