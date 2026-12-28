use crate::app_state::{BookSwitchGroupDraft, BookSwitchGroupFilter};
use xy_reader_app::{safe_error_text as se, BookSwitchState, SourceSwitchCandidate};

use super::spawn_fallbacks as fb;
use crate::async_tasks::RequestGenerations;
use crate::shell::Overlay;
use crate::*;
const MENU_CHECK_AUTHOR: i32 = 1;
const MENU_LOAD_DETAIL: i32 = 2;
const MENU_LOAD_CATALOG: i32 = 4;
const MENU_SHOW_MORE: i32 = 8;
fn current_source_name(state: &Rc<RefCell<AppState>>) -> String {
    state
        .borrow()
        .host
        .reader()
        .book()
        .map(|book| book.source_name.clone())
        .unwrap_or_default()
}

/// 候选书源名在书源列表中的分组（真实数据；无匹配书源时为空）。
fn candidate_groups(
    state: &Rc<RefCell<AppState>>,
    candidate: &SourceSwitchCandidate,
) -> Vec<String> {
    let borrowed = state.borrow();
    borrowed
        .host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.name == candidate.source_name)
        .map(|item| item.group_names.clone())
        .unwrap_or_default()
}
fn candidate_matches_filter(groups: &[String], key: &str, filter: &BookSwitchGroupFilter) -> bool {
    if filter.all {
        return true;
    }
    if filter.sources.iter().any(|item| item == key) {
        return true;
    }
    groups.iter().any(|group| filter.groups.contains(group))
}

/// 返回当前应显示的候选（筛选、分组过滤、初始前 3 条/校验后逐条显露均由 UI 状态推导）。
fn visible_candidates(
    state: &Rc<RefCell<AppState>>,
    query: &str,
) -> Vec<(SourceSwitchCandidate, Vec<String>)> {
    let (candidates, filter, done) = {
        let borrowed = state.borrow();
        (
            borrowed.host.book_switch().candidates().to_vec(),
            borrowed.book_switch_group_filter.clone(),
            borrowed.book_switch_verify_done,
        )
    };
    let needle = query.trim().to_lowercase();
    let filtering = !needle.is_empty() || !filter.all;
    let total = candidates.len();
    let visible_limit = if filtering {
        total
    } else if done > 0 {
        std::cmp::min(total, 3 + done)
    } else {
        std::cmp::min(total, 3)
    };
    let mut rows = Vec::new();
    for candidate in candidates {
        let groups = candidate_groups(state, &candidate);
        if !candidate_matches_filter(&groups, &candidate.detail_key, &filter) {
            continue;
        }
        if !needle.is_empty() {
            let mut haystack = vec![
                candidate.source_name.to_lowercase(),
                candidate.author.to_lowercase(),
                candidate.name.to_lowercase(),
            ];
            haystack.extend(groups.iter().map(|group| group.to_lowercase()));
            if !haystack.iter().any(|value| value.contains(&needle)) {
                continue;
            }
        }
        rows.push((candidate, groups));
    }
    rows.truncate(visible_limit);
    rows
}

/// 候选卡来源行：一边逐条校验一边实时显示当前项「校验中…」和已完成项的「可用/校验失败」。
fn format_source_line(source_name: &str, is_current: bool, status: u8, checking: bool) -> String {
    let mut parts = vec![source_name.to_string()];
    if is_current {
        parts.push("当前".to_string());
    }
    if checking {
        parts.push("校验中…".to_string());
    } else if status == 1 {
        parts.push("可用".to_string());
    } else if status == 2 {
        parts.push("校验失败".to_string());
    }
    parts.join(" · ")
}
fn project_verify_state(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let borrowed = state.borrow();
    window.set_switch_menu_options(borrowed.book_switch_menu_options);
    window.set_switch_options(borrowed.book_switch_options);
    window.set_switch_verify_running(borrowed.book_switch_verify_running);
    window.set_switch_verify_done(borrowed.book_switch_verify_done as i32);
    window.set_switch_verify_total(borrowed.host.book_switch().candidates().len() as i32);
    window.set_switch_verify_ok(borrowed.book_switch_verify_ok as i32);
    window.set_switch_group_active(!borrowed.book_switch_group_filter.all);
}
pub(crate) fn apply_book_switch_snapshot(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &BookSwitchState,
    query: &str,
) {
    let current_source = current_source_name(state);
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
                display_detail: format!("{} · {}", candidate.author, candidate.name).into(),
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
fn close_overlay(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.overlays.remove_book_switch_family();
        borrowed.book_switch_verify_running = false;
        borrowed.book_switch_group_draft = None;
    }
    project_verify_state(state, window);
    sync_reader_overlays(state, window);
}

/// 打开换源时由 More 菜单切换为换源主弹层（后续子层由各自回调压栈）。
fn open_switch_overlay(state: &Rc<RefCell<AppState>>) {
    let mut borrowed = state.borrow_mut();
    borrowed.overlays.remove(Overlay::ReaderMoreMenu);
    borrowed.overlays.remove_book_switch_family();
    borrowed.overlays.push(Overlay::BookSwitchMain);
}

/// 换源主弹层顶部 ⋮ 菜单的开关；打开其他子弹层时由各自的 open 回调移除。
pub(crate) fn toggle_switch_options_menu(state: &Rc<RefCell<AppState>>) {
    let mut borrowed = state.borrow_mut();
    if borrowed.overlays.contains(Overlay::BookSwitchTopMenu) {
        borrowed.overlays.remove(Overlay::BookSwitchTopMenu);
    } else {
        borrowed.overlays.remove(Overlay::BookSwitchOptions);
        borrowed.overlays.remove(Overlay::BookSwitchGroups);
        borrowed.overlays.push(Overlay::BookSwitchTopMenu);
    }
}

fn project_group_sheet(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (draft, candidates, group_names) = {
        let borrowed = state.borrow();
        let Some(draft) = borrowed.book_switch_group_draft.clone() else {
            return;
        };
        let candidates = borrowed.host.book_switch().candidates().to_vec();
        let mut group_names: Vec<String> = Vec::new();
        for item in borrowed.host.sources().items() {
            for group in &item.group_names {
                if !group_names.iter().any(|name| name == group) {
                    group_names.push(group.clone());
                }
            }
        }
        drop(borrowed);
        for candidate in &candidates {
            for group in candidate_groups(state, candidate) {
                if !group_names.iter().any(|name| name == &group) {
                    group_names.push(group);
                }
            }
        }
        (draft, candidates, group_names)
    };
    let needle = draft.query.trim().to_lowercase();
    let mut group_items: Vec<SourceGroupFilterItem> = group_names
        .iter()
        .filter(|name| needle.is_empty() || name.to_lowercase().contains(&needle))
        .map(|name| {
            let count = candidates
                .iter()
                .filter(|candidate| candidate_groups(state, candidate).contains(name))
                .count();
            SourceGroupFilterItem {
                name: name.clone().into(),
                count_text: format!("{} 个源", count).into(),
                selected: !draft.all && draft.groups.contains(name),
            }
        })
        .collect();
    group_items.sort_by(|a, b| a.name.as_str().cmp(b.name.as_str()));
    let source_items: Vec<SourceFilterSourceItem> = candidates
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            let groups = candidate_groups(state, candidate);
            if !needle.is_empty()
                && !candidate.source_name.to_lowercase().contains(&needle)
                && !groups
                    .iter()
                    .any(|group| group.to_lowercase().contains(&needle))
            {
                return None;
            }
            let subtitle = if groups.is_empty() {
                "未分组".to_string()
            } else {
                groups.join(" / ")
            };
            Some(SourceFilterSourceItem {
                index: index as i32,
                name: candidate.source_name.clone().into(),
                subtitle: subtitle.into(),
                selected: !draft.all && draft.sources.contains(&candidate.detail_key),
            })
        })
        .collect();
    window.set_switch_group_tab(draft.tab);
    window.set_switch_group_query(draft.query.clone().into());
    window.set_switch_group_all(draft.all);
    window.set_switch_group_total(candidates.len() as i32);
    window.set_switch_group_items(slint::ModelRc::new(slint::VecModel::from(group_items)));
    window.set_switch_source_items(slint::ModelRc::new(slint::VecModel::from(source_items)));
}

/// 登记换源浮层回调（XY-IMPL-020 R-2b）；换源只在阅读页底部弹层内发生，不切换独立页面。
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
                borrowed.book_switch_verify_running = false;
                borrowed.book_switch_verify_done = 0;
                borrowed.book_switch_verify_ok = 0;
                borrowed.book_switch_verify_status.clear();
                borrowed.book_switch_group_draft = None;
                borrowed.book_switch_group_filter = Default::default();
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
            let requested_job = requested_book.clone();
            let spawned = state.borrow().tasks.spawn(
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
                            .apply_load_candidates_result(&requested_job, result)
                    };
                    let query = window.get_switch_query().to_string();
                    apply_book_switch_snapshot(state, window, &snapshot, &query);
                },
            );
            if !spawned {
                fb::candidates_failed(&state, &window, token, &requested_book);
            }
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
        window.on_toggle_switch_menu_option(move |option| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let bit = 1i32 << option.clamp(0, 3);
            if bit != MENU_CHECK_AUTHOR
                && bit != MENU_LOAD_DETAIL
                && bit != MENU_LOAD_CATALOG
                && bit != MENU_SHOW_MORE
            {
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                borrowed.book_switch_menu_options ^= bit;
            }
            let query = window.get_switch_query().to_string();
            let snapshot = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &snapshot, &query);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_switch_options(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if !borrowed.overlays.contains(Overlay::BookSwitchMain) {
                    return;
                }
                borrowed.overlays.remove(Overlay::BookSwitchTopMenu);
                borrowed.overlays.remove(Overlay::BookSwitchGroups);
                borrowed.overlays.push(Overlay::BookSwitchOptions);
            }
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_switch_options(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state
                .borrow_mut()
                .overlays
                .remove(Overlay::BookSwitchOptions);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_confirm_switch_options(move |options| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (count, query) = {
                let mut borrowed = state.borrow_mut();
                borrowed.book_switch_options = options & 0xFF;
                borrowed.overlays.remove(Overlay::BookSwitchOptions);
                (
                    borrowed.book_switch_options.count_ones(),
                    window.get_switch_query().to_string(),
                )
            };
            let snapshot = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &snapshot, &query);
            sync_reader_overlays(&state, &window);
            window.set_reader_toast(format!("换源选项已保存 · 已启用 {} 项", count).into());
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_switch_groups(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if !borrowed.overlays.contains(Overlay::BookSwitchMain) {
                    return;
                }
                borrowed.overlays.remove(Overlay::BookSwitchTopMenu);
                borrowed.overlays.remove(Overlay::BookSwitchOptions);
                let filter = borrowed.book_switch_group_filter.clone();
                borrowed.book_switch_group_draft = Some(BookSwitchGroupDraft {
                    all: filter.all,
                    groups: filter.groups,
                    sources: filter.sources,
                    tab: 0,
                    query: String::new(),
                });
                borrowed.overlays.push(Overlay::BookSwitchGroups);
            }
            project_group_sheet(&state, &window);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_switch_groups(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.book_switch_group_draft = None;
                borrowed.overlays.remove(Overlay::BookSwitchGroups);
            }
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_select_all_switch_groups(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if let Some(draft) = state.borrow_mut().book_switch_group_draft.as_mut() {
                draft.all = true;
                draft.groups.clear();
                draft.sources.clear();
            }
            project_group_sheet(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_switch_group(move |name| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let name = name.to_string();
            if let Some(draft) = state.borrow_mut().book_switch_group_draft.as_mut() {
                if draft.all {
                    draft.all = false;
                    draft.groups = vec![name];
                    draft.sources.clear();
                } else if let Some(pos) = draft.groups.iter().position(|item| item == &name) {
                    draft.groups.remove(pos);
                } else {
                    draft.groups.push(name);
                }
                if !draft.all && draft.groups.is_empty() && draft.sources.is_empty() {
                    draft.all = true;
                }
            }
            project_group_sheet(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_switch_source(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let detail_key = state
                .borrow()
                .host
                .book_switch()
                .candidates()
                .get(index.max(0) as usize)
                .map(|candidate| candidate.detail_key.clone());
            let Some(detail_key) = detail_key else {
                return;
            };
            if let Some(draft) = state.borrow_mut().book_switch_group_draft.as_mut() {
                if draft.all {
                    draft.all = false;
                    draft.sources = vec![detail_key];
                    draft.groups.clear();
                } else if let Some(pos) = draft.sources.iter().position(|item| item == &detail_key)
                {
                    draft.sources.remove(pos);
                } else {
                    draft.sources.push(detail_key);
                }
                if !draft.all && draft.groups.is_empty() && draft.sources.is_empty() {
                    draft.all = true;
                }
            }
            project_group_sheet(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_set_switch_group_tab(move |tab| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if let Some(draft) = state.borrow_mut().book_switch_group_draft.as_mut() {
                draft.tab = if tab == 1 { 1 } else { 0 };
            }
            project_group_sheet(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_filter_switch_groups(move |query| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if let Some(draft) = state.borrow_mut().book_switch_group_draft.as_mut() {
                draft.query = query.to_string();
            }
            project_group_sheet(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_confirm_switch_groups(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let label = {
                let mut borrowed = state.borrow_mut();
                let Some(draft) = borrowed.book_switch_group_draft.take() else {
                    return;
                };
                let label = if draft.all {
                    "全部书源".to_string()
                } else {
                    format!("已选 {} 项", draft.groups.len() + draft.sources.len())
                };
                borrowed.book_switch_group_filter = BookSwitchGroupFilter {
                    all: draft.all,
                    groups: draft.groups,
                    sources: draft.sources,
                };
                borrowed.overlays.remove(Overlay::BookSwitchGroups);
                label
            };
            let query = window.get_switch_query().to_string();
            let snapshot = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &snapshot, &query);
            sync_reader_overlays(&state, &window);
            window.set_reader_toast(format!("已应用书源分组筛选：{}", label).into());
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_switch_verify(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let total = state.borrow().host.book_switch().candidates().len();
            let (running, done) = {
                let mut borrowed = state.borrow_mut();
                if borrowed.book_switch_verify_running {
                    borrowed.book_switch_verify_running = false;
                    (false, borrowed.book_switch_verify_done)
                } else {
                    if borrowed.book_switch_verify_done >= total {
                        borrowed.book_switch_verify_done = 0;
                        borrowed.book_switch_verify_ok = 0;
                        borrowed.book_switch_verify_status.clear();
                    }
                    borrowed.book_switch_verify_running = true;
                    (true, borrowed.book_switch_verify_done)
                }
            };
            let query = window.get_switch_query().to_string();
            let snapshot = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &snapshot, &query);
            sync_reader_overlays(&state, &window);
            if running {
                window.set_reader_toast("开始校验书源…".into());
            } else {
                window.set_reader_toast(format!("已停止校验 · {}/{}", done, total).into());
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_switch_verify_tick(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (finished, toast) = {
                let mut borrowed = state.borrow_mut();
                if !borrowed.book_switch_verify_running {
                    return;
                }
                let total = borrowed.host.book_switch().candidates().len();
                if borrowed.book_switch_verify_done >= total {
                    borrowed.book_switch_verify_running = false;
                    (
                        true,
                        format!("书源校验完成 · {} 个可用", borrowed.book_switch_verify_ok),
                    )
                } else {
                    let candidate = borrowed
                        .host
                        .book_switch()
                        .candidates()
                        .get(borrowed.book_switch_verify_done)
                        .cloned();
                    let Some(candidate) = candidate else {
                        borrowed.book_switch_verify_running = false;
                        return;
                    };
                    // 真实候选在进入列表前已完成详情/目录加载：有章节即真实可用，不伪造网络结果。
                    let ok = candidate.chapter_count > 0;
                    borrowed
                        .book_switch_verify_status
                        .insert(candidate.detail_key.clone(), if ok { 1 } else { 2 });
                    if ok {
                        borrowed.book_switch_verify_ok += 1;
                    }
                    borrowed.book_switch_verify_done += 1;
                    let done = borrowed.book_switch_verify_done;
                    let all_done = done >= total;
                    if all_done {
                        borrowed.book_switch_verify_running = false;
                        (
                            true,
                            format!("书源校验完成 · {} 个可用", borrowed.book_switch_verify_ok),
                        )
                    } else if ok {
                        (false, String::new())
                    } else {
                        (
                            false,
                            format!("{}: 无法加载目录，暂不可用", candidate.source_name),
                        )
                    }
                }
            };
            let query = window.get_switch_query().to_string();
            let snapshot = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &snapshot, &query);
            sync_reader_overlays(&state, &window);
            if finished || !toast.is_empty() {
                window.set_reader_toast(toast.into());
            }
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
            let candidate = visible_candidates(&state, &query)
                .get(index.max(0) as usize)
                .map(|(candidate, _)| candidate.clone());
            let Some(candidate) = candidate else {
                return;
            };
            if candidate.source_name == current_source_name(&state) {
                window.set_switch_error("".into());
                window.set_reader_toast("当前已在使用该来源".into());
                return;
            }
            let failed = state
                .borrow()
                .book_switch_verify_status
                .get(&candidate.detail_key)
                .copied()
                == Some(2);
            if failed {
                window.set_reader_toast(
                    format!("{}: 校验失败，暂不可用", candidate.source_name).into(),
                );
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
                        window.set_switch_error(se(&error, "切换书源失败，请稍后重试").into());
                        return;
                    }
                };
                (token, task)
            };
            let progress = state.borrow().host.book_switch().snapshot();
            apply_book_switch_snapshot(&state, &window, &progress, &query);
            window.set_switch_message("正在切换书源…".into());
            let spawned = state.borrow().tasks.spawn(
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
                            let switch_log = format!(
                                "切换至「{}」 · 共 {} 章，进度已保留",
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
                                        record_reader_log(state, window, "换源", switch_log);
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
            if !spawned {
                fb::confirm_failed(&state, &window, token);
            }
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_line_shows_live_verify_states() {
        assert_eq!(format_source_line("松风书阁", false, 0, false), "松风书阁");
        assert_eq!(
            format_source_line("松风书阁", false, 0, true),
            "松风书阁 · 校验中…"
        );
        assert_eq!(
            format_source_line("松风书阁", false, 1, false),
            "松风书阁 · 可用"
        );
        assert_eq!(
            format_source_line("驿站书阁", false, 2, false),
            "驿站书阁 · 校验失败"
        );
        assert_eq!(
            format_source_line("本地示例", true, 1, false),
            "本地示例 · 当前 · 可用"
        );
        assert_eq!(
            format_source_line("本地示例", true, 0, true),
            "本地示例 · 当前 · 校验中…"
        );
    }
}
