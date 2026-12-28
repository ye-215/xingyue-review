use super::*;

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
    let items: Vec<SwitchCandidateItem> = rows
        .iter()
        .enumerate()
        .map(|(display_index, (candidate, groups))| {
            let is_current = !current_source.is_empty() && candidate.source_name == current_source;
            let status = status_map.get(&candidate.detail_key).copied().unwrap_or(0);
            let checking =
                checking_key.as_deref() == Some(candidate.detail_key.as_str()) && status == 0;
            let display_source =
                format_source_line(&candidate.source_name, is_current, status, checking);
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
            let chapter_count_text = if load_catalog {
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
    window.set_switch_candidates(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_switch_message(snapshot.message.clone().unwrap_or_default().into());
    window.set_switch_error(snapshot.error.clone().unwrap_or_default().into());
    project_verify_state(state, window);
}
