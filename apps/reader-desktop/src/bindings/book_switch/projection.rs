use super::super::switch_ui::SwitchSessionUiExt;
use super::*;
use slint::Model;

fn switch_progress_text(progress: &xy_reader_app::BookSwitchProgress) -> String {
    let snapshot = &progress.snapshot;
    let prefix = match progress.phase {
        xy_reader_app::SearchSessionPhase::Paused => "已暂停 · ",
        xy_reader_app::SearchSessionPhase::Stopped => "已停止 · ",
        xy_reader_app::SearchSessionPhase::Draining => "正在收尾 · ",
        xy_reader_app::SearchSessionPhase::Running => "正在搜索 · ",
        xy_reader_app::SearchSessionPhase::Completed => "搜索完成 · ",
    };
    let mut text = if progress.round == xy_reader_app::SearchRound::Second {
        format!(
            "{}首轮已扫描 {}/{} · 第二轮已重试 {}/{}，在途 {}，待搜索 {} · deferred {}",
            prefix,
            progress.first_snapshot.scanned,
            progress.first_snapshot.total_sources,
            snapshot.round2_scanned,
            snapshot.round2_total.max(progress.deferred),
            snapshot.active,
            snapshot.pending,
            progress.deferred
        )
    } else {
        format!(
            "{}首轮已扫描 {}/{}，在途 {}，待搜索 {}，deferred {}",
            prefix,
            snapshot.scanned,
            snapshot.total_sources,
            snapshot.active,
            snapshot.pending,
            progress.deferred
        )
    };
    if progress.enrichment_pending > 0 {
        text.push_str(&format!(" · 详情待补齐 {}", progress.enrichment_pending));
    }
    text
}

pub(crate) fn apply_book_switch_snapshot(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &BookSwitchState,
    query: &str,
) {
    let current_source = current_source_name(state);
    let current_author = state
        .borrow()
        .host
        .reader()
        .book()
        .map(|book| book.author.clone())
        .unwrap_or_default();
    let rows = visible_candidates(state, query);
    let (menu_options, status_map, checking_key) = {
        let borrowed = state.borrow();
        let candidates = borrowed.host.book_switch().candidates();
        let done = borrowed.book_switch_verify_done;
        let checking_key = if borrowed.book_switch_verify_running {
            candidates
                .get(done)
                .map(|candidate| candidate.detail_key.clone())
        } else {
            None
        };
        (
            borrowed.book_switch_menu_options,
            borrowed.book_switch_verify_status.clone(),
            checking_key,
        )
    };
    let show_more = (menu_options & MENU_SHOW_MORE) != 0;
    let load_catalog = (menu_options & MENU_LOAD_CATALOG) != 0;
    let load_detail = (menu_options & MENU_LOAD_DETAIL) != 0;
    let check_author = (menu_options & MENU_CHECK_AUTHOR) != 0;
    let keys: Vec<String> = rows
        .iter()
        .map(|(candidate, _)| candidate.detail_key.clone())
        .collect();
    let items: Vec<SwitchCandidateItem> = rows
        .iter()
        .enumerate()
        .map(|(display_index, (candidate, groups))| {
            let is_current = !current_source.is_empty() && candidate.source_name == current_source;
            let status = status_map.get(&candidate.detail_key).copied().unwrap_or(0);
            let checking =
                checking_key.as_deref() == Some(candidate.detail_key.as_str()) && status == 0;
            let mut display_source =
                format_source_line(&candidate.source_name, is_current, status, checking);
            if candidate.detail_pending {
                display_source.push_str(" · 详情待补齐");
            }
            let status_kind = if checking { 3 } else { status as i32 };
            let group_text = if groups.is_empty() {
                "未分组".to_string()
            } else {
                groups.join(" / ")
            };
            let meta_line = if show_more {
                format!("分组：{}", group_text)
            } else {
                String::new()
            };
            let chapter_count_text = if candidate.detail_pending {
                if load_catalog {
                    "详情待补齐".to_string()
                } else {
                    String::new()
                }
            } else if load_catalog {
                format!("共 {} 章", candidate.chapter_count)
            } else {
                String::new()
            };
            SwitchCandidateItem {
                index: display_index as i32,
                source_name: candidate.source_name.clone().into(),
                book_name: candidate.name.clone().into(),
                author: candidate.author.clone().into(),
                chapter_count: candidate.chapter_count as i32,
                display_source: display_source.into(),
                display_detail: if load_detail {
                    if author_mismatch(check_author, &current_author, &candidate.author) {
                        format!(
                            "{} · {}（作者与当前不一致）",
                            candidate.author, candidate.name
                        )
                    } else {
                        format!("{} · {}", candidate.author, candidate.name)
                    }
                } else {
                    String::new()
                }
                .into(),
                meta_line: meta_line.into(),
                chapter_count_text: chapter_count_text.into(),
                is_current,
                pinned: false,
                status_kind,
            }
        })
        .collect();
    let mut merged = false;
    if let Some((old_keys, model)) = state.borrow().switch_candidate_model.clone() {
        if old_keys == keys {
            if let Some(vec_model) = model
                .clone()
                .as_any()
                .downcast_ref::<slint::VecModel<SwitchCandidateItem>>()
            {
                for (index, item) in items.iter().cloned().enumerate() {
                    if index < vec_model.row_count() {
                        vec_model.set_row_data(index, item);
                    }
                }
                merged = true;
            }
        }
    }
    if !merged {
        let model = slint::ModelRc::new(slint::VecModel::from(items));
        window.set_switch_candidates(model.clone());
        state.borrow_mut().switch_candidate_model = Some((keys, model));
    }
    let message = snapshot
        .progress
        .as_ref()
        .map(switch_progress_text)
        .or_else(|| snapshot.message.clone())
        .unwrap_or_default();
    window.set_switch_message(message.into());
    let (running, paused) = snapshot
        .progress
        .as_ref()
        .map(|p| {
            (
                matches!(
                    p.phase,
                    xy_reader_app::SearchSessionPhase::Running
                        | xy_reader_app::SearchSessionPhase::Draining
                ),
                matches!(p.phase, xy_reader_app::SearchSessionPhase::Paused),
            )
        })
        .unwrap_or((false, false));
    window.set_switch_session_running(running);
    window.set_switch_session_paused(paused);
    window.set_switch_error(snapshot.error.clone().unwrap_or_default().into());
    project_verify_state(state, window);
}
