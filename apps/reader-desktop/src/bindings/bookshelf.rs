use crate::form_state::PendingConfirm;
use crate::navigation::{DetailOrigin, Route};
use crate::*;
use slint::ComponentHandle;
use std::path::Path;
use xy_reader_app::{safe_error_text as se, BookGroupSummary, BOOK_PIN_BASE};
use xy_reader_app::{BookshelfState, ShelfGroupFilter};
/// 去掉核心/数据层错误里的英文分类前缀，只保留可展示的中文原因。
pub(crate) fn clean_error_text(text: &str) -> String {
    for prefix in [
        "invalid input: ",
        "book not found: ",
        "storage error: ",
        "chapter not found: ",
        "chapter content unavailable: ",
        "chapter layout failed: ",
        "book has no readable chapters: ",
        "subscription source not found: ",
        "subscription article not found: ",
    ] {
        if let Some(rest) = text.strip_prefix(prefix) {
            return rest.to_string();
        }
    }
    text.to_string()
}

/// Slint 1.19 的 `Image.source` 只接受 `image`（不再从 string 隐式转换），
/// 因此书架模型同时携带 `cover-url`（业务来源）与 Binder 解析后的 `cover-image`。
/// 本地路径 / `file://` 可加载；远程 http(s) 或缺失文件返回空图，由卡片显示纸墨占位，不伪造封面。
fn load_cover_image(url: &str) -> slint::Image {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return slint::Image::default();
    }
    let path = trimmed.strip_prefix("file://").unwrap_or(trimmed);
    let path = Path::new(path);
    if path.is_file() {
        slint::Image::load_from_path(path).unwrap_or_default()
    } else {
        slint::Image::default()
    }
}

/// 将 epoch 毫秒格式化为可读的本地日期时间（东八区，移动端/桌面默认展示口径）。
fn format_added_at(ms: i64) -> String {
    let secs = ms.div_euclid(1000) + 8 * 3600;
    let z = secs.div_euclid(86400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 {
        year += 1;
    }
    let sod = secs.rem_euclid(86400);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        sod / 3600,
        (sod % 3600) / 60
    )
}

fn filter_for_code(code: &str) -> ShelfGroupFilter {
    match code {
        "all" => ShelfGroupFilter::All,
        "default" => ShelfGroupFilter::Default,
        other => ShelfGroupFilter::Custom(other.to_string()),
    }
}

fn summary_code(summary: &BookGroupSummary) -> String {
    if let Some(id) = summary.id.as_ref() {
        id.clone()
    } else {
        summary
            .group_code
            .clone()
            .unwrap_or_else(|| BookGroupSummary::ALL_CODE.to_string())
    }
}

pub(crate) fn shelf_items(state: &mut AppState) -> Result<Vec<ShelfBookItem>, String> {
    shelf_items_with_query(state, "")
}

pub(crate) fn shelf_items_with_query(
    state: &mut AppState,
    query: &str,
) -> Result<Vec<ShelfBookItem>, String> {
    let code = state.active_group_code.clone();
    let filter = filter_for_code(&code);
    let state_result = state
        .host
        .bookshelf_mut()
        .load_filter_with_query(filter, query)
        .clone();
    let selected: std::collections::BTreeSet<String> =
        state.host.bookshelf().selected_book_ids().clone();
    match state_result {
        BookshelfState::Ready(books) => {
            state.shelf_ids = books.iter().map(|book| book.id.clone()).collect();
            state.shelf_pinned = books
                .iter()
                .map(|book| book.manual_order >= BOOK_PIN_BASE)
                .collect();
            Ok(books
                .iter()
                .enumerate()
                .map(|(index, book)| ShelfBookItem {
                    index: index as i32,
                    title: book.name.clone().into(),
                    author: book.author.clone().into(),
                    cover_url: book.cover_url.clone().unwrap_or_default().into(),
                    cover_image: load_cover_image(book.cover_url.as_deref().unwrap_or("")),
                    subtitle: format!(
                        "{}{} 章 · {}",
                        if book.manual_order >= BOOK_PIN_BASE {
                            "已置顶 · "
                        } else {
                            ""
                        },
                        book.total_chapter_count,
                        book.source_name
                    )
                    .into(),
                    pinned: book.manual_order >= BOOK_PIN_BASE,
                    selected: selected.contains(&book.id),
                })
                .collect())
        }
        BookshelfState::Empty => {
            state.shelf_ids.clear();
            state.shelf_pinned.clear();
            Ok(Vec::new())
        }
        BookshelfState::Error(error) => Err(error.clone()),
        BookshelfState::Idle | BookshelfState::Loading => Ok(Vec::new()),
    }
}

fn publish_summaries(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> Result<(), String> {
    let mut borrowed = state.borrow_mut();
    let summaries = match borrowed.host.bookshelf_mut().refresh_summaries() {
        Ok(summaries) => summaries,
        Err(error) => {
            return Err(se(&error, "加载书架失败，请稍后重试"));
        }
    };
    // 当前分组失效（被删/迁移/不存在）时回退「全部」。
    if !summaries
        .iter()
        .any(|summary| summary_code(summary) == borrowed.active_group_code)
    {
        borrowed.active_group_code = "all".to_string();
    }
    let active_code = borrowed.active_group_code.clone();
    let active_label = summaries
        .iter()
        .find(|summary| summary_code(summary) == active_code)
        .map(|summary| summary.name.clone())
        .unwrap_or_else(|| "全部".to_string());
    let chips: Vec<ShelfGroupChipItem> = summaries
        .iter()
        .enumerate()
        .map(|(index, summary)| {
            let code = summary_code(summary);
            ShelfGroupChipItem {
                index: index as i32,
                code: code.clone().into(),
                name: summary.name.clone().into(),
                count_text: summary.book_count.to_string().into(),
                active: code == active_code,
                builtin: summary.is_builtin,
            }
        })
        .collect();
    let custom_total = summaries
        .iter()
        .filter(|summary| !summary.is_builtin)
        .count();
    let mut custom_index = 0usize;
    let manage_items: Vec<ManageGroupItem> = summaries
        .iter()
        .enumerate()
        .map(|(index, summary)| {
            let builtin = summary.is_builtin;
            let (is_first, is_last) = if builtin {
                (true, true)
            } else {
                let first = custom_index == 0;
                let last = custom_index + 1 == custom_total;
                custom_index += 1;
                (first, last)
            };
            ManageGroupItem {
                index: index as i32,
                id: summary_code(summary).into(),
                name: summary.name.clone().into(),
                count_text: summary.book_count.to_string().into(),
                builtin,
                is_first,
                is_last,
            }
        })
        .collect();
    let move_options: Vec<ShelfMoveOptionItem> = summaries
        .iter()
        .filter(|summary| summary_code(summary) != BookGroupSummary::ALL_CODE)
        .enumerate()
        .map(|(index, summary)| ShelfMoveOptionItem {
            index: index as i32,
            target_code: summary_code(summary).into(),
            label: format!("{} · {} 本", summary.name, summary.book_count).into(),
        })
        .collect();
    window.set_shelf_group_chips(slint::ModelRc::new(slint::VecModel::from(chips)));
    window.set_active_group_label(active_label.into());
    window.set_shelf_active_code(active_code.into());
    window.set_book_group_items(slint::ModelRc::new(slint::VecModel::from(manage_items)));
    window.set_shelf_move_options(slint::ModelRc::new(slint::VecModel::from(move_options)));
    borrowed.shelf_groups = borrowed.host.bookshelf().groups().unwrap_or_default();
    Ok(())
}

pub(crate) fn refresh_groups_view(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> Option<String> {
    publish_summaries(state, window).err()
}

fn sync_selection_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (selection_mode, selected_count, has_unpinned) = {
        let borrowed = state.borrow();
        let feature = borrowed.host.bookshelf();
        let has_unpinned = match feature.state() {
            BookshelfState::Ready(books) => books.iter().any(|b| b.manual_order < BOOK_PIN_BASE),
            _ => false,
        };
        (
            feature.selection_mode(),
            feature.selected_count(),
            has_unpinned,
        )
    };
    let active_all = state.borrow().active_group_code == "all";
    let query_empty = window.get_shelf_query().is_empty();
    window.set_shelf_selection_mode(selection_mode);
    window.set_shelf_selected_count(selected_count as i32);
    if !selection_mode || selected_count == 0 {
        window.set_shelf_move_menu_open(false);
    }
    window.set_shelf_can_drag(active_all && !selection_mode && query_empty && has_unpinned);
}

pub(crate) fn refresh_shelf_view(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    query: &str,
) {
    let group_error = refresh_groups_view(state, window);
    let (items, mut error) = {
        let mut borrowed = state.borrow_mut();
        match shelf_items_with_query(&mut borrowed, query) {
            Ok(items) => (items, String::new()),
            Err(error) => (Vec::new(), error),
        }
    };
    if error.is_empty() {
        if let Some(group_error) = group_error {
            error = clean_error_text(&group_error);
        }
    } else {
        error = clean_error_text(&error);
    }
    window.set_books(slint::ModelRc::new(slint::VecModel::from(items)));
    sync_selection_view(state, window);
    window.set_shelf_error(error.into());
    window.set_shelf_confirm_delete_index(-1);
}

fn clear_feedback(window: &ReaderSliceWindow) {
    window.set_shelf_error(String::new().into());
    window.set_shelf_message(String::new().into());
}

fn publish_manage_feedback(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (message, error) = {
        let borrowed = state.borrow();
        (
            borrowed
                .host
                .bookshelf()
                .operation_message()
                .map(str::to_string),
            borrowed
                .host
                .bookshelf()
                .operation_error()
                .map(clean_error_text),
        )
    };
    window.set_book_groups_message(message.clone().unwrap_or_default().into());
    window.set_book_groups_error(error.clone().unwrap_or_default().into());
    window.set_shelf_message(message.unwrap_or_default().into());
    window.set_shelf_error(error.unwrap_or_default().into());
}

pub(crate) fn open_book_groups_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() != Route::BookGroups {
            borrowed.routes.push(Route::BookGroups);
        }
    }
    window.set_book_groups_renaming_id(String::new().into());
    window.set_book_groups_rename_name(String::new().into());
    window.set_book_groups_error(String::new().into());
    window.set_book_groups_message(String::new().into());
    if let Some(error) = refresh_groups_view(state, window) {
        window.set_book_groups_error(error.into());
    }
    sync_route_projection(state, window);
}

/// 确认框回调：删除全部已选书籍（单事务级联清理）。
pub(crate) fn confirm_delete_selected_books(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let result = state.borrow_mut().host.bookshelf_mut().delete_selected();
    match result {
        Ok(count) => {
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(state, window, &query);
            clear_feedback(window);
            window.set_shelf_message(format!("已删除 {count} 本书").into());
        }
        Err(error) => {
            window.set_shelf_message(String::new().into());
            window.set_shelf_error(se(&error, "书架操作失败，请稍后重试").into());
        }
    }
}

/// 确认框回调：删除自定义分组（不删书），当前分组回退全部。
pub(crate) fn confirm_delete_book_group(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    group_id: &str,
) {
    let result = state
        .borrow_mut()
        .host
        .bookshelf_mut()
        .delete_group(group_id);
    match result {
        Ok(changed) => {
            if changed && state.borrow().active_group_code == group_id {
                state.borrow_mut().active_group_code = "all".to_string();
            }
            if let Some(error) = refresh_groups_view(state, window) {
                window.set_book_groups_error(error.into());
                return;
            }
            publish_manage_feedback(state, window);
            let route = state.borrow().routes.current();
            if route != Route::BookGroups {
                let query = window.get_shelf_query().to_string();
                refresh_shelf_view(state, window, &query);
            }
        }
        Err(error) => {
            window.set_book_groups_message(String::new().into());
            window.set_book_groups_error(se(&error, "分组操作失败，请稍后重试").into());
        }
    }
}

fn finish_group_mutation(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    if let Some(error) = refresh_groups_view(state, window) {
        window.set_book_groups_error(error.into());
        return;
    }
    publish_manage_feedback(state, window);
}

pub(crate) fn install_bookshelf_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    // 书架拖拽所需的 Slint DataTransfer 载荷（仅用于触发本窗口内 DropArea 排序）。
    {
        window.global::<ShelfUi>().on_shelf_drag_transfer(|| {
            slint::DataTransfer::from(slint::SharedString::from("xingyue-shelf-book"))
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_book(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = {
                let borrowed = state.borrow();
                match borrowed.shelf_ids.get(index.max(0) as usize) {
                    Some(id) => id.clone(),
                    None => return,
                }
            };
            open_reading_async(
                &state,
                &window,
                ReaderOpenTarget::Resume(&book_id),
                false,
                move |result, state, window| match result {
                    Ok(()) => {
                        state.borrow_mut().routes.replace(Route::Reader);
                        sync_route_projection(state, window);
                    }
                    Err(error) => {
                        window.set_shelf_error(format!("打开书籍失败：{error}").into());
                    }
                },
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_shelf_detail(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = {
                let borrowed = state.borrow();
                match borrowed.shelf_ids.get(index.max(0) as usize) {
                    Some(id) => id.clone(),
                    None => return,
                }
            };
            load_detail_for_book(&state, &window, &book_id, DetailOrigin::Bookshelf);
            {
                let mut borrowed = state.borrow_mut();
                borrowed.search_detail = false;
                borrowed
                    .routes
                    .replace_all(vec![Route::Shelf, Route::BookDetail]);
            }
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_back_to_shelf(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let errors = {
                let mut borrowed = state.borrow_mut();
                borrowed.host.bookshelf_mut().exit_selection();
                let mut errors = Vec::new();
                if let Err(error) = save_best_effort(&mut borrowed) {
                    errors.push(se(&error, "保存阅读进度失败，请稍后重试"));
                }
                let now = borrowed.host.now_ms();
                if let Err(error) = borrowed.host.reader_mut().finish_session(now) {
                    errors.push(se(&error, "结束阅读会话失败，请稍后重试"));
                }
                errors.join("；")
            };
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            window.set_shelf_error(errors.into());
            {
                let mut borrowed = state.borrow_mut();
                borrowed.overlays.clear();
                borrowed.reader_chrome_visible = false;
                borrowed.reader_exit_armed_until = None;
                borrowed.search_detail = false;
                borrowed.detail_origin = None;
                borrowed.sub_has_articles = false;
                borrowed.sub_has_reader = false;
            }
            reset_route_to_shelf(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_pin_book(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (book_id, pinned) = {
                let borrowed = state.borrow();
                (
                    borrowed.shelf_ids.get(index.max(0) as usize).cloned(),
                    borrowed
                        .shelf_pinned
                        .get(index.max(0) as usize)
                        .copied()
                        .unwrap_or(false),
                )
            };
            let Some(book_id) = book_id else {
                return;
            };
            let now = state.borrow().host.now_ms();
            let result = state
                .borrow_mut()
                .host
                .bookshelf_mut()
                .set_pinned(&book_id, !pinned, now);
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            match result {
                Ok(()) => {
                    clear_feedback(&window);
                    window.set_shelf_message(
                        if pinned {
                            "已取消置顶"
                        } else {
                            "已置顶"
                        }
                        .into(),
                    );
                }
                Err(error) => {
                    window.set_shelf_message(String::new().into());
                    window.set_shelf_error(se(&error, "书架操作失败，请稍后重试").into());
                }
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_delete_shelf_book(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = index.max(0);
            if window.get_shelf_confirm_delete_index() != index {
                window.set_shelf_confirm_delete_index(index);
                clear_feedback(&window);
                return;
            }
            let book_id = {
                let borrowed = state.borrow();
                borrowed.shelf_ids.get(index as usize).cloned()
            };
            let Some(book_id) = book_id else {
                window.set_shelf_confirm_delete_index(-1);
                return;
            };
            let result = state
                .borrow_mut()
                .host
                .bookshelf_mut()
                .delete_book(&book_id);
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            window.set_shelf_confirm_delete_index(-1);
            match result {
                Ok(true) => {
                    clear_feedback(&window);
                    window.set_shelf_message("已从书架删除该书，相关进度与书签已清理".into());
                }
                Ok(false) => {
                    window.set_shelf_message(String::new().into());
                    window.set_shelf_error("书籍不存在或已删除".into());
                }
                Err(error) => {
                    window.set_shelf_message(String::new().into());
                    window.set_shelf_error(se(&error, "书架操作失败，请稍后重试").into());
                }
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_filter_shelf(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_filter_group_code(move |code| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.host.bookshelf_mut().exit_selection();
                borrowed.active_group_code = code.to_string();
            }
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            clear_feedback(&window);
        });
    }

    // ---- S17 选择模式 ----
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_enter_shelf_selection(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.bookshelf_mut().enter_selection();
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            clear_feedback(&window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_exit_shelf_selection(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            window.set_shelf_move_menu_open(false);
            state.borrow_mut().host.bookshelf_mut().exit_selection();
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            clear_feedback(&window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_shelf_select(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = state.borrow().shelf_ids.get(index.max(0) as usize).cloned();
            let Some(book_id) = book_id else {
                return;
            };
            state
                .borrow_mut()
                .host
                .bookshelf_mut()
                .toggle_select(&book_id);
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_shelf_select_all(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.bookshelf_mut().select_all();
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_shelf_clear_selection(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.bookshelf_mut().clear_selection();
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_shelf_move_menu(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if state.borrow().host.bookshelf().selected_count() == 0 {
                window.set_shelf_message(String::new().into());
                window.set_shelf_error("请先选择要移动的书籍".into());
                return;
            }
            window.set_shelf_move_menu_open(true);
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_close_shelf_move_menu(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_shelf_move_menu_open(false);
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_shelf_move_selected(move |target_code| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let now = state.borrow().host.now_ms();
            let target = if target_code.as_str() == "default" {
                None
            } else {
                Some(target_code.as_str())
            };
            let result = state
                .borrow_mut()
                .host
                .bookshelf_mut()
                .move_selected(target, now);
            match result {
                Ok(_) => {
                    window.set_shelf_move_menu_open(false);
                    let query = window.get_shelf_query().to_string();
                    refresh_shelf_view(&state, &window, &query);
                    publish_manage_feedback(&state, &window);
                }
                Err(error) => {
                    window.set_shelf_move_menu_open(false);
                    window.set_shelf_message(String::new().into());
                    window.set_shelf_error(se(&error, "书架操作失败，请稍后重试").into());
                }
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_shelf_delete_selected(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if state.borrow().host.bookshelf().selected_count() == 0 {
                window.set_shelf_message(String::new().into());
                window.set_shelf_error("请先选择要删除的书籍".into());
                return;
            }
            open_confirm(&state, &window, PendingConfirm::DeleteSelectedBooks);
        });
    }

    // ---- S10 分组管理 ----
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_book_groups(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.bookshelf_mut().exit_selection();
            open_book_groups_view(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_back_to_book_groups(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.routes.current() == Route::BookGroups {
                    borrowed.routes.back();
                }
            }
            window.set_book_groups_renaming_id(String::new().into());
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            sync_route_projection(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_create_book_group(move |name| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let now = state.borrow().host.now_ms();
            let result = state
                .borrow_mut()
                .host
                .bookshelf_mut()
                .create_group(name.as_str(), now);
            if result.is_ok() {
                window.set_book_groups_new_name(String::new().into());
            }
            finish_group_mutation(&state, &window);
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_start_rename_book_group(move |id, name| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            window.set_book_groups_renaming_id(id);
            window.set_book_groups_rename_name(name);
            window.set_book_groups_error(String::new().into());
            window.set_book_groups_message(String::new().into());
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_save_rename_book_group(move |id, name| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let now = state.borrow().host.now_ms();
            let result = state.borrow_mut().host.bookshelf_mut().rename_group(
                id.as_str(),
                name.as_str(),
                now,
            );
            if matches!(result, Ok(true)) {
                window.set_book_groups_renaming_id(String::new().into());
                window.set_book_groups_rename_name(String::new().into());
            }
            finish_group_mutation(&state, &window);
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_cancel_rename_book_group(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_book_groups_renaming_id(String::new().into());
                window.set_book_groups_rename_name(String::new().into());
                window.set_book_groups_error(String::new().into());
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_move_book_group(move |id, offset| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let now = state.borrow().host.now_ms();
            let result =
                state
                    .borrow_mut()
                    .host
                    .bookshelf_mut()
                    .move_group(id.as_str(), offset, now);
            if result.is_err() {
                publish_manage_feedback(&state, &window);
            } else {
                finish_group_mutation(&state, &window);
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_delete_book_group(move |id| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_confirm(
                &state,
                &window,
                PendingConfirm::DeleteBookGroup(id.to_string()),
            );
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_book_group_from_manage(move |code| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.host.bookshelf_mut().exit_selection();
                borrowed.active_group_code = code.to_string();
                if borrowed.routes.current() == Route::BookGroups {
                    borrowed.routes.back();
                }
            }
            let query = window.get_shelf_query().to_string();
            refresh_shelf_view(&state, &window, &query);
            clear_feedback(&window);
            sync_route_projection(&state, &window);
        });
    }

    // ---- 拖拽排序 ----
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_shelf_drag_reorder(move |source, target| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (source_id, target_id) = {
                let borrowed = state.borrow();
                (
                    borrowed.shelf_ids.get(source.max(0) as usize).cloned(),
                    borrowed.shelf_ids.get(target.max(0) as usize).cloned(),
                )
            };
            let (Some(source_id), Some(target_id)) = (source_id, target_id) else {
                return;
            };
            let result = state
                .borrow_mut()
                .host
                .bookshelf_mut()
                .drag_reorder(&source_id, &target_id);
            match result {
                Ok(changed) => {
                    if changed {
                        let query = window.get_shelf_query().to_string();
                        refresh_shelf_view(&state, &window, &query);
                        clear_feedback(&window);
                        window.set_shelf_message("已保存书架顺序".into());
                    }
                }
                Err(error) => {
                    window.set_shelf_message(String::new().into());
                    window.set_shelf_error(se(&error, "排序未生效，请稍后重试").into());
                }
            }
        });
    }

    // ---- 书籍信息与换源 ----
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_shelf_info(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = state.borrow().shelf_ids.get(index.max(0) as usize).cloned();
            let Some(book_id) = book_id else {
                return;
            };
            let result = state
                .borrow_mut()
                .host
                .bookshelf_mut()
                .load_shelf_book_info(&book_id);
            match result {
                Ok(info) => {
                    state.borrow_mut().shelf_info_book_id = Some(book_id);
                    window.set_shelf_info_title(info.name.into());
                    window.set_shelf_info_author(info.author.into());
                    window.set_shelf_info_source(info.source_name.into());
                    window.set_shelf_info_chapters(info.chapter_count.to_string().into());
                    let progress = match (info.progress_chapter_title, info.progress_percent) {
                        (Some(title), Some(percent)) => format!("{title} · {percent}%"),
                        (Some(title), None) => title,
                        _ => "—（尚未开始阅读）".to_string(),
                    };
                    window.set_shelf_info_progress(progress.into());
                    window.set_shelf_info_added(format_added_at(info.added_at).into());
                    window.set_shelf_info_visible(true);
                    window.set_shelf_switch_open(false);
                    window.set_shelf_switch_message(String::new().into());
                    window.set_shelf_switch_error(String::new().into());
                    clear_feedback(&window);
                }
                Err(error) => {
                    window.set_shelf_message(String::new().into());
                    window.set_shelf_error(se(&error, "书架操作失败，请稍后重试").into());
                }
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_shelf_info(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().host.bookshelf_mut().clear_shelf_info();
            state.borrow_mut().shelf_info_book_id = None;
            state.borrow_mut().shelf_switch_keys.clear();
            window.set_shelf_info_visible(false);
            window.set_shelf_switch_open(false);
            window.set_shelf_switch_message(String::new().into());
            window.set_shelf_switch_error(String::new().into());
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_shelf_switch(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = state.borrow().shelf_info_book_id.clone();
            let Some(book_id) = book_id else {
                return;
            };
            let snapshot = state
                .borrow_mut()
                .host
                .shelf_book_switch_candidates(&book_id);
            let keys: Vec<String> = snapshot
                .candidates
                .iter()
                .map(|candidate| candidate.detail_key.clone())
                .collect();
            let items: Vec<ShelfSwitchCandidateItem> = snapshot
                .candidates
                .iter()
                .enumerate()
                .map(|(index, candidate)| ShelfSwitchCandidateItem {
                    index: index as i32,
                    source_name: candidate.source_name.clone().into(),
                    detail: format!("{}章", candidate.chapter_count).into(),
                })
                .collect();
            state.borrow_mut().shelf_switch_keys = keys;
            window.set_shelf_switch_candidates(slint::ModelRc::new(slint::VecModel::from(items)));
            window.set_shelf_switch_open(true);
            window.set_shelf_switch_message(
                snapshot
                    .message
                    .unwrap_or_else(|| "选择要切换的书源".to_string())
                    .into(),
            );
            window.set_shelf_switch_error(
                clean_error_text(&snapshot.error.unwrap_or_default()).into(),
            );
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_close_shelf_switch(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_shelf_switch_open(false);
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_select_shelf_switch(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (book_id, detail_key) = {
                let borrowed = state.borrow();
                (
                    borrowed.shelf_info_book_id.clone(),
                    borrowed
                        .shelf_switch_keys
                        .get(index.max(0) as usize)
                        .cloned(),
                )
            };
            let (Some(book_id), Some(detail_key)) = (book_id, detail_key) else {
                return;
            };
            let now = state.borrow().host.now_ms();
            let result = state
                .borrow_mut()
                .host
                .shelf_book_switch_to(&book_id, &detail_key, now);
            match result {
                Ok(switched) => {
                    let info = state
                        .borrow_mut()
                        .host
                        .bookshelf_mut()
                        .load_shelf_book_info(&book_id);
                    if let Ok(info) = info {
                        window.set_shelf_info_source(info.source_name.into());
                    }
                    let query = window.get_shelf_query().to_string();
                    refresh_shelf_view(&state, &window, &query);
                    window.set_shelf_switch_open(false);
                    window.set_shelf_switch_error(String::new().into());
                    window.set_shelf_switch_message(
                        format!(
                            "已切换至 {}（{} 章），原有进度与书签已保留",
                            switched.source_name, switched.chapter_count
                        )
                        .into(),
                    );
                    clear_feedback(&window);
                    window
                        .set_shelf_message(format!("已切换书源：{}", switched.source_name).into());
                }
                Err(error) => {
                    window.set_shelf_switch_message(String::new().into());
                    window.set_shelf_switch_error(se(&error, "切换书源失败，请稍后重试").into());
                }
            }
        });
    }
}
