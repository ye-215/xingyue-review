use crate::app_state::ReaderLogEntry;
use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::shell::Overlay;
use crate::*;
use chrono::Local;
use slint::ComponentHandle;
use xy_reader_app::{safe_error_text as se, DictionaryLookupTask};
pub(crate) fn show_reader_notice(window: &ReaderSliceWindow, message: String) {
    window.set_error_text(message.into());
}
pub(crate) fn apply_snapshot(window: &ReaderSliceWindow, snapshot: &ReaderState) {
    window.set_book_title(snapshot.book_title.clone().unwrap_or_default().into());
    window.set_chapter_title(snapshot.chapter_title.clone().unwrap_or_default().into());
    window.set_page_text(snapshot.page_text.clone().into());
    let progress = if snapshot.page_count == 0 {
        "准备中".to_string()
    } else {
        let percent = (snapshot.page + 1) as f32 / snapshot.page_count as f32 * 100.0;
        format!(
            "第 {} / {} 屏 · {:.1}%",
            snapshot.page + 1,
            snapshot.page_count,
            percent
        )
    };
    let status = if snapshot.page_count == 0 {
        "准备中".to_string()
    } else {
        format!(
            "第 {} / {} 页 · 字符偏移 {}",
            snapshot.page + 1,
            snapshot.page_count,
            snapshot.offset
        )
    };
    window.set_status_text(status.into());
    window.set_reader_progress_text(progress.into());
    window.set_reader_page(snapshot.page as i32);
    window.set_reader_page_count(snapshot.page_count as i32);
    window.set_reader_progress_ratio(if snapshot.page_count == 0 {
        0.0
    } else {
        (snapshot.page + 1) as f32 / snapshot.page_count as f32
    });
    window.set_reader_scroll_ratio(0.0);
    window.set_reader_scroll_thumb_ratio(1.0);
    window.set_reader_scrollable(false);
    window.set_error_text(snapshot.error.clone().unwrap_or_default().into());
    window
        .global::<ReaderUi>()
        .set_filter_warning(snapshot.filter_warning.clone().unwrap_or_default().into());
    window.set_can_prev_page(snapshot.can_previous_page);
    window.set_can_next_page(snapshot.can_next_page);
    window.set_can_prev_chapter(snapshot.can_previous_chapter);
    window.set_can_next_chapter(snapshot.can_next_chapter);
}
/// 把当前阅读来源、目录和本书书签投影到 UI；所有数据来自 Reader/Bookmark Feature。
pub(crate) fn refresh_reader_meta(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (book_id, source_name, chapter_url, current_chapter_index, chapters, reversed) = {
        let borrowed = state.borrow();
        let reader = borrowed.host.reader();
        (
            reader.book().map(|book| book.id.clone()),
            reader
                .book()
                .map(|book| book.source_name.clone())
                .unwrap_or_default(),
            reader
                .chapter()
                .map(|chapter| chapter.url.clone())
                .unwrap_or_default(),
            reader.chapter().map(|chapter| chapter.chapter_index),
            reader.chapters().to_vec(),
            borrowed.toc_reversed,
        )
    };
    window.set_reader_source_name(source_name.clone().into());
    window.set_reader_chapter_url(chapter_url.into());
    window
        .global::<crate::ReaderUi>()
        .set_replace_rule_count(state.borrow().host.reader().replace_rule_count() as i32);
    let mut items: Vec<ReaderChapterItem> = chapters
        .iter()
        .enumerate()
        .map(|(index, chapter)| {
            let is_current = current_chapter_index == Some(chapter.chapter_index);
            ReaderChapterItem {
                index: index as i32,
                chapter_index: chapter.chapter_index as i32,
                title: chapter.title.clone().into(),
                display_title: format!(
                    "{}. {}{}",
                    index + 1,
                    chapter.title,
                    if is_current { " · 当前" } else { "" }
                )
                .into(),
                is_current,
                is_volume: chapter.is_volume,
            }
        })
        .collect();
    if reversed {
        items.reverse();
    }
    let readable_count = chapters.iter().filter(|chapter| !chapter.is_volume).count();
    window.set_reader_chapters(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_reader_chapter_count(readable_count as i32);
    window.set_reader_chapter_summary(
        format!("共 {} 章 · 来源：{}", readable_count, source_name).into(),
    );
    let (chapter_index, offset) = {
        let borrowed = state.borrow();
        let reader = borrowed.host.reader();
        (
            reader.chapter().map(|chapter| chapter.chapter_index),
            reader.offset(),
        )
    };
    let bookmark_snapshot = {
        let mut borrowed = state.borrow_mut();
        let mut snapshot = match book_id.as_deref() {
            Some(book_id) => borrowed.host.bookmarks_mut().load_for_book(book_id),
            None => borrowed.host.bookmarks().snapshot(),
        };
        if let (Some(book_id), Some(chapter_index)) = (book_id.as_deref(), chapter_index) {
            borrowed
                .host
                .bookmarks_mut()
                .refresh_current(book_id, chapter_index, offset);
            snapshot = borrowed.host.bookmarks_mut().snapshot();
        }
        snapshot
    };
    let bookmarks: Vec<ReaderBookmarkItem> = bookmark_snapshot
        .bookmarks
        .iter()
        .enumerate()
        .map(|(index, bookmark)| {
            let is_current = bookmark_snapshot.current_bookmarked
                && current_chapter_index == Some(bookmark.chapter_index)
                && offset == bookmark.chapter_offset;
            let excerpt = if bookmark.excerpt.trim().is_empty() {
                "无摘录".to_string()
            } else {
                bookmark.excerpt.trim().to_string()
            };
            ReaderBookmarkItem {
                index: index as i32,
                chapter_index: bookmark.chapter_index as i32,
                chapter_title: bookmark.chapter_title.clone().into(),
                offset: bookmark.chapter_offset as i32,
                excerpt: excerpt.clone().into(),
                display_title: format!(
                    "第 {} 章 · {}{}",
                    bookmark.chapter_index + 1,
                    bookmark.chapter_title,
                    if is_current { " · 当前位置" } else { "" }
                )
                .into(),
                display_subtitle: format!("偏移 {} · {}", bookmark.chapter_offset, excerpt).into(),
                is_current,
            }
        })
        .collect();
    let count = bookmarks.len() as i32;
    window.set_reader_bookmarks(slint::ModelRc::new(slint::VecModel::from(bookmarks)));
    window.set_reader_bookmark_count(count);
    window.set_reader_bookmark_summary(format!("{} 个书签 · 按章节与偏移排序", count).into());
    window.set_reader_bookmark_tab_label(format!("书签 · {}", count).into());
    window.set_bookmarked_current(bookmark_snapshot.current_bookmarked);
}
pub(crate) fn refresh_after_action(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    refresh_after_action_with(state, window, false);
}
/// 设置/窗口宽度变化导致重排时，滚动模式按原文锚点重新定位（不清空阅读位置）。
pub(crate) fn refresh_after_action_reanchor(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    refresh_after_action_with(state, window, true);
}
fn refresh_after_action_with(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    reanchor_scroll: bool,
) {
    let (snapshot, settings, settings_error) = {
        let state = state.borrow();
        (
            state.host.reader().snapshot(),
            state.host.settings().current().clone(),
            state.host.settings().last_error().map(str::to_string),
        )
    };
    crate::reader_images::ensure_reader_images(state, window);
    apply_settings_to_window(window, &settings);
    apply_snapshot(window, &snapshot);
    if settings.page_turn_mode == PageTurnMode::Scroll {
        if !rebuild_scroll_reader_page(state, window, &snapshot, reanchor_scroll) {
            state.borrow_mut().reader_scroll_active = false;
            rebuild_reader_page(state, window, &snapshot, &settings);
            window.set_error_text("当前章节不支持滚动排版，已回退分页显示".into());
        }
    } else {
        state.borrow_mut().reader_scroll_active = false;
        rebuild_reader_page(state, window, &snapshot, &settings);
    }
    if let Some(error) = settings_error {
        window.set_error_text(error.into());
    }
    refresh_reader_meta(state, window);
    sync_reader_overlays(state, window);
    crate::reader_page_prelayout::schedule_neighbor_prelayout(state, window);
}
fn render_theme_for(theme: xy_reader_model::ReadingTheme) -> xy_reader_render::RenderTheme {
    match theme {
        xy_reader_model::ReadingTheme::Paper => xy_reader_render::RenderTheme::paper(),
        xy_reader_model::ReadingTheme::EyeCare => xy_reader_render::RenderTheme::sepia(),
        xy_reader_model::ReadingTheme::Dark => xy_reader_render::RenderTheme::dark(),
        xy_reader_model::ReadingTheme::Bean => xy_reader_render::RenderTheme::bean(),
    }
}
/// 从后端当前页 `PageScene` 取页图与选区几何；前端不再估算字宽或重排正文。
pub(crate) fn rebuild_reader_page(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &ReaderState,
    settings: &ReaderSettings,
) {
    // 取消上一页尚未触发的缩略占位升级，避免旧主题/旧页覆盖新帧。
    state.borrow_mut().reader_page_upgrade_timer = None;
    let title = snapshot.chapter_title.clone().unwrap_or_default();
    let page = snapshot.page;
    let dpr = window.window().scale_factor().max(0.1) as f32;
    let theme = render_theme_for(settings.reading_theme);
    let result = {
        let mut borrowed = state.borrow_mut();
        let book_scope = borrowed
            .host
            .reader()
            .book()
            .map(|book| format!("{}\u{1f}{}", book.source_key, book.book_url))
            .unwrap_or_default();
        borrowed.reader_page_renderer.prepare_book_scope(&book_scope);
        borrowed.reader_page_renderer.sync_geometry(
            &book_scope,
            snapshot.chapter_index,
            false,
            &title,
        );
        let rendered = borrowed
            .reader_page_renderer
            .render_page_with_placeholder(&title, page, dpr, &theme);
        match rendered {
            Ok(Some(page)) => {
                borrowed.reader_page_geometry = page.geometry.clone();
                Some(page)
            }
            _ => {
                borrowed.reader_page_geometry = crate::reader_page::ReaderPageGeometry::default();
                None
            }
        }
    };
    let mut placeholder_pending = false;
    match result {
        Some(page) => {
            placeholder_pending = page.placeholder;
            let cells = page.geometry.to_slint_cells();
            let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                &page.rgba,
                page.width,
                page.height,
            );
            window.set_reader_page_image(slint::Image::from_rgba8(buffer));
            window.set_reader_cells(slint::ModelRc::new(slint::VecModel::from(cells)));
        }
        None => {
            window.set_reader_page_image(slint::Image::default());
            window.set_reader_cells(slint::ModelRc::new(slint::VecModel::from(Vec::<
                ReaderCharCell,
            >::new(
            ))));
        }
    }
    {
        let mut borrowed = state.borrow_mut();
        borrowed.reader_selection = None;
        borrowed.reader_selection_anchor = 0;
    }
    clear_selection_projection(window);
    if placeholder_pending {
        crate::reader_page_upgrade::schedule_page_upgrade(state, window, title, page, dpr, theme);
    }
}
fn clear_selection_projection(window: &ReaderSliceWindow) {
    window.set_reader_selection_active(false);
    window.set_reader_selection_start(0);
    window.set_reader_selection_end(0);
    window.set_reader_selection_text("".into());
    window.set_reader_selection_rect_x(0.0);
    window.set_reader_selection_rect_y(0.0);
    window.set_reader_selection_rect_w(0.0);
    window.set_reader_selection_rect_h(0.0);
}
fn clear_dictionary_projection(window: &ReaderSliceWindow) {
    window.set_dictionary_query("".into());
    window.set_dictionary_status("idle".into());
    window.set_dictionary_title("".into());
    window.set_dictionary_definition("".into());
    window.set_dictionary_rule_name("".into());
    window.set_dictionary_source("".into());
    window.set_dictionary_error_text("".into());
    window.set_dictionary_attempted_text("".into());
}

fn is_scroll_reading(settings: &ReaderSettings) -> bool {
    settings.page_turn_mode == PageTurnMode::Scroll
}

fn selection_text_for_state(state: &AppState, start: usize, end: usize) -> String {
    if is_scroll_reading(state.host.settings().current()) && state.reader_scroll_active {
        let title = state
            .host
            .reader()
            .chapter()
            .map(|chapter| chapter.title.clone())
            .unwrap_or_default();
        if let Some(text) = state
            .reader_page_renderer
            .chapter_text_range(&title, start, end)
        {
            return text;
        }
    }
    state.reader_page_geometry.selection_text(start, end)
}

pub(crate) fn apply_rendered_frame(
    window: &ReaderSliceWindow,
    rendered: Option<crate::reader_render::RenderedPage>,
) {
    match rendered {
        Some(page) => {
            let cells = page.geometry.to_slint_cells();
            let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                &page.rgba,
                page.width,
                page.height,
            );
            window.set_reader_page_image(slint::Image::from_rgba8(buffer));
            window.set_reader_cells(slint::ModelRc::new(slint::VecModel::from(cells)));
        }
        None => {
            window.set_reader_page_image(slint::Image::default());
            window.set_reader_cells(slint::ModelRc::new(slint::VecModel::from(Vec::<
                ReaderCharCell,
            >::new(
            ))));
        }
    }
}

fn apply_scroll_chrome(
    window: &ReaderSliceWindow,
    snapshot: &ReaderState,
    scroll_y: f32,
    max_scroll: f32,
    total_height: f32,
    viewport_height: f32,
    offset: usize,
    char_count: usize,
) {
    let safe_chars = char_count.max(1);
    let progress = (offset as f32 / safe_chars as f32).clamp(0.0, 1.0);
    let ratio = if max_scroll <= 0.01 {
        0.0
    } else {
        (scroll_y / max_scroll).clamp(0.0, 1.0)
    };
    let thumb = if total_height <= viewport_height + 0.5 {
        1.0
    } else {
        (viewport_height / total_height.max(1.0)).clamp(0.08, 1.0)
    };
    window.set_reader_progress_ratio(progress);
    window.set_reader_progress_text(
        format!(
            "本章 {:.1}% · 字符 {} / {}",
            progress * 100.0,
            offset,
            char_count
        )
        .into(),
    );
    window.set_status_text(format!("滚动阅读 · 字符偏移 {} / {}", offset, char_count).into());
    window.set_reader_scroll_ratio(ratio);
    window.set_reader_scroll_thumb_ratio(thumb);
    window.set_reader_scrollable(total_height > viewport_height + 0.5);
    window.set_can_prev_page(scroll_y > 0.5 || snapshot.can_previous_chapter);
    window.set_can_next_page(scroll_y < max_scroll - 0.5 || snapshot.can_next_chapter);
}

/// 从当前 `reader_scroll_y` 渲染滚动视口帧、更新选区几何与底栏进度；不清空核心字符偏移。
pub(crate) fn render_scroll_from_state(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    clear_selection: bool,
) -> bool {
    let (title, scroll_y, dpr, theme, total_height, viewport_height, max_scroll) = {
        let borrowed = state.borrow();
        let title = borrowed
            .host
            .reader()
            .chapter()
            .map(|chapter| chapter.title.clone())
            .unwrap_or_default();
        let dpr = window.window().scale_factor().max(0.1) as f32;
        let theme = render_theme_for(borrowed.host.settings().current().reading_theme);
        (
            title,
            borrowed.reader_scroll_y,
            dpr,
            theme,
            borrowed.reader_scroll_total_height,
            borrowed.reader_scroll_viewport_height,
            borrowed.reader_scroll_max,
        )
    };
    let rendered = {
        let mut borrowed = state.borrow_mut();
        let book_title = borrowed
            .host
            .reader()
            .book()
            .map(|book| format!("{}\u{1f}{}", book.source_key, book.book_url))
            .unwrap_or_default();
        borrowed.reader_page_renderer.prepare_book_scope(&book_title);
        let ci = borrowed.host.reader().current_chapter_index();
        borrowed.reader_page_renderer.sync_geometry(&book_title, ci, true, &title);
        let rendered = borrowed
            .reader_page_renderer
            .render_scroll_viewport(&title, scroll_y, dpr, &theme);
        match rendered {
            Ok(Some(page)) => {
                borrowed.reader_page_geometry = page.geometry.clone();
                Some(page)
            }
            _ => {
                borrowed.reader_page_geometry = crate::reader_page::ReaderPageGeometry::default();
                None
            }
        }
    };
    apply_rendered_frame(window, rendered);
    if clear_selection {
        let mut borrowed = state.borrow_mut();
        borrowed.reader_selection = None;
        borrowed.reader_selection_anchor = 0;
        drop(borrowed);
        clear_selection_projection(window);
    }
    let (snapshot, offset, char_count) = {
        let borrowed = state.borrow();
        let snapshot = borrowed.host.reader().snapshot();
        let offset = borrowed.host.reader().offset().max(0) as usize;
        let char_count = borrowed
            .host
            .reader()
            .content()
            .map(|content| content.char_len())
            .unwrap_or(0);
        let bookmarked_current = borrowed.host.bookmarks().snapshot().current_bookmarked;
        drop(borrowed);
        window.set_bookmarked_current(bookmarked_current);
        (snapshot, offset, char_count)
    };
    apply_scroll_chrome(
        window,
        &snapshot,
        scroll_y,
        max_scroll,
        total_height,
        viewport_height,
        offset,
        char_count,
    );
    if state.borrow().reader_selection.is_some() {
        project_selection(state, window);
    }
    true
}

/// 进入/恢复/重排滚动模式：按原文锚点定位，再渲染当前视口。
pub(crate) fn rebuild_scroll_reader_page(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &ReaderState,
    reanchor: bool,
) -> bool {
    let title = snapshot.chapter_title.clone().unwrap_or_default();
    let offset = snapshot.offset.max(0) as usize;
    let anchor = {
        let mut borrowed = state.borrow_mut();
        let book_scope = borrowed
            .host
            .reader()
            .book()
            .map(|book| format!("{}\u{1f}{}", book.source_key, book.book_url))
            .unwrap_or_default();
        borrowed.reader_page_renderer.prepare_book_scope(&book_scope);
        borrowed.reader_page_renderer.sync_geometry(
            &book_scope,
            snapshot.chapter_index,
            true,
            &title,
        );
        let Some((total, viewport_height, max_scroll)) =
            borrowed.reader_page_renderer.scroll_metrics(&title)
        else {
            borrowed.reader_scroll_active = false;
            return false;
        };
        let layout_fp = borrowed
            .reader_page_renderer
            .scroll_layout_fingerprint(&title)
            .unwrap_or(0);
        let external_change = !borrowed.reader_scroll_active
            || borrowed.reader_scroll_chapter.as_deref() != Some(title.as_str())
            || borrowed.reader_scroll_chapter_index != snapshot.chapter_index
            || borrowed.reader_scroll_synced_offset != snapshot.offset
            || borrowed.reader_scroll_layout_fp != layout_fp;
        let anchor = reanchor || external_change;
        let y = if anchor {
            borrowed
                .reader_page_renderer
                .scroll_y_for_offset(&title, offset)
                .unwrap_or(0.0)
        } else {
            borrowed.reader_scroll_y
        }
        .clamp(0.0, max_scroll);
        borrowed.reader_scroll_y = y;
        borrowed.reader_scroll_max = max_scroll;
        borrowed.reader_scroll_total_height = total;
        borrowed.reader_scroll_viewport_height = viewport_height;
        borrowed.reader_scroll_active = true;
        borrowed.reader_scroll_chapter = Some(title);
        borrowed.reader_scroll_chapter_index = snapshot.chapter_index;
        borrowed.reader_scroll_layout_fp = layout_fp;
        if anchor {
            borrowed.reader_scroll_synced_offset = snapshot.offset;
        }
        anchor
    };
    render_scroll_from_state(state, window, anchor)
}

/// 滚动到目标 y：更新核心字符偏移与节流保存，再重绘当前视口（保留选区）。
fn scroll_reader_to_y(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    target_y: f32,
    save_now: bool,
) -> bool {
    let title = state
        .borrow()
        .host
        .reader()
        .chapter()
        .map(|chapter| chapter.title.clone())
        .unwrap_or_default();
    {
        let mut borrowed = state.borrow_mut();
        if !borrowed.reader_scroll_active {
            return false;
        }
        let max = borrowed.reader_scroll_max.max(0.0);
        let y = target_y.clamp(0.0, max);
        if (y - borrowed.reader_scroll_y).abs() < 0.01 {
            return false;
        }
        let snapshot_offset = borrowed.host.reader().offset();
        let offset = borrowed
            .reader_page_renderer
            .offset_for_scroll_y(&title, y)
            .unwrap_or(snapshot_offset.max(0) as usize);
        borrowed.reader_scroll_y = y;
        borrowed.reader_scroll_synced_offset = offset as i64;
        borrowed.host.reader_mut().set_offset(offset as i64);
        let now = borrowed.host.now_ms();
        if save_now || now - borrowed.reader_scroll_last_save_ms >= 400 {
            match borrowed.host.reader_mut().save_progress(now) {
                Ok(_) => borrowed.reader_scroll_last_save_ms = now,
                // 保存失败保留上一次节流时间，下一次滚动继续重试并明确提示。
                Err(error) => {
                    window.set_error_text(se(&error, "保存阅读进度失败，请稍后重试").into())
                }
            }
        }
    }
    render_scroll_from_state(state, window, false);
    true
}

/// 滚轮/触控板/触屏拖动：正 delta 向下滚；到达章首/章末继续滚动时切换相邻章。
fn scroll_reader_by(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, delta: f32) {
    if delta.abs() < 0.01 {
        return;
    }
    let (at_top, at_bottom, can_prev_chapter, can_next_chapter, scroll_y) = {
        let borrowed = state.borrow();
        if !borrowed.reader_scroll_active {
            return;
        }
        let snapshot = borrowed.host.reader().snapshot();
        (
            borrowed.reader_scroll_y <= 0.5,
            borrowed.reader_scroll_y >= borrowed.reader_scroll_max - 0.5,
            snapshot.can_previous_chapter,
            snapshot.can_next_chapter,
            borrowed.reader_scroll_y,
        )
    };
    if delta > 0.0 && at_bottom {
        if can_next_chapter {
            chapter_turn_async(state, window, true);
        }
        return;
    }
    if delta < 0.0 && at_top {
        if can_prev_chapter {
            chapter_turn_async(state, window, false);
        }
        return;
    }
    scroll_reader_to_y(state, window, scroll_y + delta, false);
}

/// 滚动翻屏（PageUp/PageDown/Space/底栏按钮）：按一屏高度滚动，章界沿用滚轮口径。
fn scroll_reader_page(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, down: bool) {
    let step = state.borrow().reader_scroll_viewport_height.max(1.0) * 0.85;
    scroll_reader_by(state, window, if down { step } else { -step });
}

/// 方向键逐行滚动：一次 3 行左右的舒适步长。
fn scroll_reader_line(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, direction: i32) {
    let delta = if direction >= 0 { 48.0 } else { -48.0 };
    scroll_reader_by(state, window, delta);
}

/// 拖动/点击滚动条：ratio 为 0–1 的滚动进度。
fn scroll_reader_to_ratio(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, ratio: f32) {
    let max_scroll = state.borrow().reader_scroll_max.max(0.0);
    let target = ratio.clamp(0.0, 1.0) * max_scroll;
    scroll_reader_to_y(state, window, target, true);
}

fn scroll_reader_end(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    if !state.borrow().reader_scroll_active {
        return;
    }
    let result = {
        let mut borrowed = state.borrow_mut();
        let now = borrowed.host.now_ms();
        let result = borrowed.host.reader_mut().save_progress(now);
        if result.is_ok() {
            borrowed.reader_scroll_last_save_ms = now;
        }
        result
    };
    if let Err(error) = result {
        window.set_error_text(se(&error, "保存阅读进度失败，请稍后重试").into());
    }
    refresh_reader_meta(state, window);
    sync_reader_overlays(state, window);
}

fn project_selection(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let projection = {
        let borrowed = state.borrow();
        match borrowed.reader_selection {
            Some((start, end)) => {
                let text = selection_text_for_state(&borrowed, start, end);
                let rect = borrowed.reader_page_geometry.selection_rect(start, end);
                Some((start, end, text, rect))
            }
            None => None,
        }
    };
    match projection {
        Some((start, end, text, rect)) => {
            window.set_reader_selection_active(!text.is_empty());
            window.set_reader_selection_start(start as i32);
            window.set_reader_selection_end(end as i32);
            window.set_reader_selection_text(text.into());
            // 滚动到选区完全离开视口时清空高亮矩形，避免残留旧位置。
            let (x, y, w, h) = rect.unwrap_or((0.0, 0.0, 0.0, 0.0));
            window.set_reader_selection_rect_x(x);
            window.set_reader_selection_rect_y(y);
            window.set_reader_selection_rect_w(w);
            window.set_reader_selection_rect_h(h);
        }
        None => clear_selection_projection(window),
    }
}

fn project_dictionary_state(window: &ReaderSliceWindow, state: &DictionaryState) {
    window.set_dictionary_query(state.query.clone().into());
    let status = if state.status == DictionaryStatus::Loading {
        "loading"
    } else if state.error.is_some() {
        "failed"
    } else if let Some(result) = &state.result {
        if let Some(matched) = &result.matched {
            window.set_dictionary_title(matched.title.clone().into());
            window.set_dictionary_definition(matched.definition.clone().into());
            window.set_dictionary_rule_name(matched.rule_name.clone().into());
            window.set_dictionary_source(matched.source.clone().into());
            "hit"
        } else if result.attempted_rules == 0 {
            "no-rules"
        } else {
            window.set_dictionary_attempted_text(
                format!(
                    "已尝试 {} 条启用规则，均未命中。此状态为正常结果态，不会打断阅读。",
                    result.attempted_rules
                )
                .into(),
            );
            "nomatch"
        }
    } else {
        "idle"
    };
    window.set_dictionary_status(status.into());
    window.set_dictionary_error_text(state.error.clone().unwrap_or_default().into());
    if status != "hit" {
        window.set_dictionary_title("".into());
        window.set_dictionary_definition("".into());
        window.set_dictionary_rule_name("".into());
        window.set_dictionary_source("".into());
    }
    if status != "nomatch" {
        window.set_dictionary_attempted_text("".into());
    }
}

fn clear_reader_selection(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.reader_selection = None;
        borrowed.reader_selection_anchor = 0;
    }
    clear_selection_projection(window);
}

pub(crate) fn save_best_effort(state: &mut AppState) -> Result<(), xy_reader_app::ReadingError> {
    if matches!(
        state.host.reader().status(),
        xy_reader_app::ReaderStatus::Ready
    ) {
        let now = state.host.now_ms();
        state.host.reader_mut().save_progress(now)?;
    }
    Ok(())
}

pub(crate) enum ReaderOpenTarget<'a> {
    Resume(&'a str),
    Anchor {
        book_id: &'a str,
        chapter_index: i64,
        chapter_offset: i64,
        excerpt: Option<&'a str>,
    },
}

enum ReaderUiLoad {
    Open(xy_reader_app::ReaderOpenAction),
    Jump(xy_reader_app::ReaderChapterTask),
}

fn reader_open_error(state: &Rc<RefCell<AppState>>) -> String {
    state
        .borrow()
        .host
        .reader()
        .last_error()
        .map(str::to_string)
        .unwrap_or_else(|| "打开书籍失败".to_string())
}

/// 阅读页真正可用后的统一收尾：开始会话、更新记忆、清浮层、切路由并刷新界面。
fn finish_open_success(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    preserve_forward: bool,
) {
    let mut borrowed = state.borrow_mut();
    let now = borrowed.host.now_ms();
    borrowed.host.reader_mut().begin_session(now);
    borrowed.last_reader_book_id = borrowed.host.reader().book().map(|book| book.id.clone());
    borrowed.overlays.clear();
    borrowed.host.dictionary_mut().clear();
    borrowed.reader_selection = None;
    borrowed.reader_selection_anchor = 0;
    borrowed.reader_chrome_visible = false;
    borrowed.reader_exit_armed_until = None;
    if preserve_forward {
        borrowed.routes.replace_preserve_forward(Route::Reader);
    } else {
        borrowed.routes.replace(Route::Reader);
    }
    window.set_error_text("".into());
    window.set_reader_toast("".into());
    drop(borrowed);
    sync_route_projection(state, window);
    sync_reader_overlays(state, window);
    refresh_after_action(state, window);
    let chapter_title = state
        .borrow()
        .host
        .reader()
        .chapter()
        .map(|chapter| chapter.title.clone())
        .unwrap_or_default();
    if !chapter_title.is_empty() {
        record_reader_log(state, window, "加载", format!("加载章节：{chapter_title}"));
    }
}

fn dispatch_dictionary_task(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    token: u64,
    task: DictionaryLookupTask,
) {
    let loading = state.borrow().host.dictionary().snapshot();
    project_dictionary_state(window, &loading);
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |result, state, window| {
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.dictionary != token {
                    return;
                }
                borrowed.host.dictionary_mut().apply_lookup_result(result)
            };
            sync_reader_overlays(state, window);
            project_dictionary_state(window, &snapshot);
        },
    );
    if !spawned {
        let snapshot = {
            let mut borrowed = state.borrow_mut();
            if borrowed.generations.dictionary != token {
                return;
            }
            borrowed.host.dictionary_mut().apply_lookup_result(Err(
                xy_reader_app::ReadingError::InvalidInput("查词服务暂时不可用，请稍后重试".into()),
            ))
        };
        sync_reader_overlays(state, window);
        project_dictionary_state(window, &snapshot);
    }
}
/// 仅保留本次会话的阅读日志（倒序、最多 30 条）；不写库、不伪造演示条目。
pub(crate) fn record_reader_log(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    tag: &str,
    message: String,
) {
    let timestamp = Local::now().format("%H:%M").to_string();
    {
        let mut borrowed = state.borrow_mut();
        borrowed.reader_log_entries.insert(
            0,
            ReaderLogEntry {
                time: timestamp,
                tag: tag.to_string(),
                message,
            },
        );
        borrowed.reader_log_entries.truncate(30);
    }
    project_reader_log(state, window);
}
/// 把会话日志投影到日志浮层（空态由组件渲染）。
pub(crate) fn project_reader_log(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let items: Vec<ReaderLogItem> = {
        let borrowed = state.borrow();
        borrowed
            .reader_log_entries
            .iter()
            .enumerate()
            .map(|(index, entry)| ReaderLogItem {
                index: index as i32,
                time: entry.time.clone().into(),
                tag: entry.tag.clone().into(),
                message: entry.message.clone().into(),
            })
            .collect()
    };
    let meta = format!("最近 {} 条记录 · 仅保留本次会话", items.len());
    window.set_reader_log_items(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_reader_log_meta_text(meta.into());
}
/// 真实缓存概览投影：章节缓存汇总 + 当前章 cached 状态；无逐章明细能力时由组件明示。
pub(crate) fn project_reader_cache(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    super::maintenance_tasks::refresh_cache_async(state, window);
}
/// 用调用方已取得（可能含失败错误）的维护快照重投影阅读缓存浮层，避免刷新清掉清理失败原因。
pub(crate) fn project_reader_cache_from_snapshot(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &MaintenanceState,
) {
    let (subtitle, pill, total_line, can_clear, error) = match snapshot.cache_overview.as_ref() {
        Some(overview) => {
            let chapter = overview
                .by_kind
                .iter()
                .find(|row| row.kind == xy_reader_app::CacheKind::Chapter);
            let (entries, bytes) = chapter
                .map(|row| (row.entry_count, row.byte_size))
                .unwrap_or((0, 0));
            (
                format!("章节缓存 {} 项 · 约 {}", entries, format_bytes(bytes)),
                format!("{entries} 项"),
                format!(
                    "全部缓存 {} 项 · 约 {}",
                    overview.total_entries,
                    format_bytes(overview.total_bytes)
                ),
                entries > 0 && !snapshot.cache_busy,
                snapshot.cache_error.clone().unwrap_or_default(),
            )
        }
        None if snapshot.cache_busy => (
            "正在读取缓存概览…".to_string(),
            "…".to_string(),
            "正在读取全部缓存…".to_string(),
            false,
            String::new(),
        ),
        None => (
            "缓存统计暂不可用".to_string(),
            "—".to_string(),
            "全部缓存统计暂不可用".to_string(),
            false,
            snapshot
                .cache_error
                .clone()
                .unwrap_or_else(|| "缓存概览尚未读取".to_string()),
        ),
    };
    let (current_title, current_state, current_cached) = {
        let borrowed = state.borrow();
        let reader = borrowed.host.reader();
        let title = reader
            .chapter()
            .map(|chapter| chapter.title.clone())
            .unwrap_or_default();
        // GAP-068：按当前书/章的真实缓存键查询，避免清空后仍以旧正文或“本次命中”误显示已缓存。
        let (state_text, cached) = match (reader.book(), reader.chapter(), reader.content()) {
            (Some(book), Some(chapter), Some(_)) => {
                match borrowed.host.chapter_cached(&book.id, &chapter.id) {
                    Ok(true) => ("已缓存", true),
                    Ok(false) => ("未缓存", false),
                    Err(_) => ("缓存状态暂不可用", false),
                }
            }
            (_, _, Some(_)) => ("未缓存", false),
            _ => ("未加载", false),
        };
        (title, state_text, cached)
    };
    window.set_reader_cache_subtitle(subtitle.into());
    window.set_reader_cache_pill(pill.into());
    window.set_reader_cache_current_title(current_title.into());
    window.set_reader_cache_current_state(current_state.into());
    window.set_reader_cache_current_cached(current_cached);
    window.set_reader_cache_total_line(total_line.into());
    window.set_reader_cache_error(error.into());
    window.set_reader_cache_can_clear(can_clear);
}
/// 把全局浮层栈与阅读 chrome 投影到 Slint 窗口（阅读页/确认框唯一写入口）。
pub(crate) fn sync_reader_overlays(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let mut borrowed = state.borrow_mut();
    let dictionary_open = borrowed.overlays.contains(Overlay::ReaderDictionary);
    let search_open = borrowed.overlays.contains(Overlay::ReaderSearch);
    let has_overlay = !borrowed.overlays.is_empty();
    let chrome_visible = borrowed.reader_chrome_visible;
    let on_reader = borrowed.routes.current() == Route::Reader;
    let selection_active = on_reader && borrowed.reader_selection.is_some();
    if !dictionary_open {
        // 词典浮层关闭后立即清空 query/result/error 并作废在途查词；选区与操作条保留。
        RequestGenerations::next(&mut borrowed.generations.dictionary);
        borrowed.host.dictionary_mut().clear();
    }
    if !search_open {
        // 搜索浮层关闭后作废在途搜索，避免旧结果回填下次打开的浮层。
        RequestGenerations::next(&mut borrowed.generations.reader_search);
    }
    if !on_reader {
        borrowed.reader_selection = None;
        borrowed.reader_selection_anchor = 0;
        borrowed.reader_search_text = None;
    }
    drop(borrowed);
    window.set_reader_toc_open(overlays_contains(state, Overlay::ReaderToc));
    window.set_reader_more_open(overlays_contains(state, Overlay::ReaderMoreMenu));
    window.set_reader_settings_open(
        overlays_contains(state, Overlay::ReaderSettings)
            || overlays_contains(state, Overlay::ReaderMargin),
    );
    // 设置抽屉子页仅在抽屉打开时有效；关闭后下次打开从首页开始。
    let settings_open = overlays_contains(state, Overlay::ReaderSettings)
        || overlays_contains(state, Overlay::ReaderMargin);
    let settings_page = {
        let mut borrowed = state.borrow_mut();
        if !settings_open {
            borrowed.reader_settings_page = 0;
        }
        borrowed.reader_settings_page
    };
    window.set_reader_settings_page(settings_page);
    window.set_reader_font_open(overlays_contains(state, Overlay::ReaderFont));
    window.set_reader_cache_open(overlays_contains(state, Overlay::ReaderCache));
    window.set_reader_search_open(overlays_contains(state, Overlay::ReaderSearch));
    window.set_reader_log_open(overlays_contains(state, Overlay::ReaderLog));
    window.set_reader_switch_menu_open(overlays_contains(state, Overlay::BookSwitchTopMenu));
    window.set_book_switch_open(overlays_contains(state, Overlay::BookSwitchMain));
    window.set_switch_options_open(overlays_contains(state, Overlay::BookSwitchOptions));
    window.set_switch_groups_open(overlays_contains(state, Overlay::BookSwitchGroups));
    {
        let mut borrowed = state.borrow_mut();
        if !borrowed.overlays.contains(Overlay::BookSwitchMain) {
            borrowed.book_switch_verify_running = false;
        }
        let menu_options = borrowed.book_switch_menu_options;
        let options = borrowed.book_switch_options;
        let running = borrowed.book_switch_verify_running;
        let done = borrowed.book_switch_verify_done as i32;
        let ok = borrowed.book_switch_verify_ok as i32;
        let total = borrowed.host.book_switch().candidates().len() as i32;
        drop(borrowed);
        window.set_switch_menu_options(menu_options);
        window.set_switch_options(options);
        window.set_switch_verify_running(running);
        window.set_switch_verify_done(done);
        window.set_switch_verify_total(total);
        window.set_switch_verify_ok(ok);
    }
    window.set_reader_dictionary_open(dictionary_open);
    window.set_reader_overlay_open(has_overlay);
    window.set_reader_chrome_visible(chrome_visible);
    if !dictionary_open {
        clear_dictionary_projection(window);
    }
    if selection_active {
        project_selection(state, window);
    } else {
        clear_selection_projection(window);
    }
}
fn overlays_contains(state: &Rc<RefCell<AppState>>, overlay: Overlay) -> bool {
    state.borrow().overlays.contains(overlay)
}
/// 按 Esc/遮罩语义关闭当前最高优先级浮层；确认框关闭等同取消。
pub(crate) fn dismiss_top_overlay(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    // 设置子页打开时 Esc 先返回设置首页，再按一次才关闭抽屉。
    let settings_page = state.borrow().reader_settings_page;
    let settings_top =
        state.borrow().overlays.top_dismiss_target() == Some(Overlay::ReaderSettings);
    if settings_top && settings_page != 0 {
        state.borrow_mut().reader_settings_page = 0;
        sync_reader_overlays(state, window);
        return;
    }
    let top = {
        let mut borrowed = state.borrow_mut();
        let top = borrowed.overlays.dismiss_top();
        if top == Some(Overlay::Confirm) {
            borrowed.pending_confirm = None;
        }
        top
    };
    if top == Some(Overlay::Confirm) {
        window.set_confirm_visible(false);
    }
    sync_reader_overlays(state, window);
}
/// 结束阅读会话并清空阅读浮层；保存/会话失败返回错误文本但不阻断跳转。
pub(crate) fn leave_reader_session(state: &Rc<RefCell<AppState>>) -> Option<String> {
    let mut errors = Vec::new();
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() == Route::Reader
            && matches!(
                borrowed.host.reader().status(),
                xy_reader_app::ReaderStatus::Ready
            )
        {
            let now = borrowed.host.now_ms();
            if let Err(error) = borrowed.host.reader_mut().save_progress(now) {
                errors.push(se(&error, "保存阅读进度失败，请稍后重试"));
            }
            let now = borrowed.host.now_ms();
            if let Err(error) = borrowed.host.reader_mut().finish_session(now) {
                errors.push(se(&error, "结束阅读会话失败，请稍后重试"));
            }
        }
        borrowed.overlays.clear();
        borrowed.host.dictionary_mut().clear();
        borrowed.reader_selection = None;
        borrowed.reader_selection_anchor = 0;
        borrowed.reader_chrome_visible = false; borrowed.prelayout_key = None; borrowed.reader_page_renderer.reset_geometry();
        borrowed.reader_exit_armed_until = None;
    }
    if errors.is_empty() {
        None
    } else {
        Some(errors.join("；"))
    }
}
/// 统一异步打开阅读页：只有阅读器真正进入 Ready 才开始会话并切到阅读页；
/// 失败原样返回错误，且在途结果按代次与来源路由丢弃，避免用户已离开后页面被抢占。
pub(crate) fn open_reading_async<F>(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    target: ReaderOpenTarget<'_>,
    preserve_forward: bool,
    on_done: F,
) where
    F: FnOnce(Result<(), String>, &Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static,
{
    let (book_id, anchor) = match target {
        ReaderOpenTarget::Resume(book_id) => (book_id.to_string(), None),
        ReaderOpenTarget::Anchor {
            book_id,
            chapter_index,
            chapter_offset,
            excerpt,
        } => (
            book_id.to_string(),
            Some((chapter_index, chapter_offset, excerpt.map(str::to_string))),
        ),
    };
    let (token, origin_route, load) = {
        let mut borrowed = state.borrow_mut();
        let token = RequestGenerations::next(&mut borrowed.generations.reader_load);
        let origin_route = borrowed.routes.current();
        let load = if let Some((chapter_index, chapter_offset, excerpt)) = anchor {
            let same_book_ready = matches!(
                borrowed.host.reader().status(),
                xy_reader_app::ReaderStatus::Ready
            ) && borrowed
                .host
                .reader()
                .book()
                .map(|book| book.id == book_id)
                .unwrap_or(false);
            if same_book_ready {
                match borrowed.host.reader_mut().begin_jump_in_book_with_excerpt(
                    chapter_index,
                    chapter_offset,
                    excerpt.as_deref(),
                ) {
                    Some(task) => ReaderUiLoad::Jump(task),
                    None => {
                        ReaderUiLoad::Open(borrowed.host.reader_mut().begin_open_at_with_excerpt(
                            &book_id,
                            chapter_index,
                            chapter_offset,
                            excerpt.as_deref(),
                        ))
                    }
                }
            } else {
                ReaderUiLoad::Open(borrowed.host.reader_mut().begin_open_at_with_excerpt(
                    &book_id,
                    chapter_index,
                    chapter_offset,
                    excerpt.as_deref(),
                ))
            }
        } else {
            ReaderUiLoad::Open(borrowed.host.reader_mut().begin_open(&book_id))
        };
        (token, origin_route, load)
    };
    match load {
        ReaderUiLoad::Open(xy_reader_app::ReaderOpenAction::Completed(status)) => {
            let result = if matches!(status, xy_reader_app::ReaderStatus::Ready) {
                finish_open_success(state, window, preserve_forward);
                Ok(())
            } else {
                Err(reader_open_error(state))
            };
            on_done(result, state, window);
        }
        ReaderUiLoad::Open(xy_reader_app::ReaderOpenAction::Load(task)) => {
            let on_done = std::sync::Arc::new(std::sync::Mutex::new(Some(on_done)));
            let done = on_done.clone();
            let spawned = state.borrow().tasks.spawn(
                move || task.run(),
                move |outcome, state, window| {
                    let status = {
                        let mut borrowed = state.borrow_mut();
                        if borrowed.generations.reader_load != token
                            || borrowed.routes.current() != origin_route
                        {
                            return;
                        }
                        borrowed.host.reader_mut().finish_open(outcome)
                    };
                    let result = if matches!(status, xy_reader_app::ReaderStatus::Ready) {
                        finish_open_success(state, window, preserve_forward);
                        Ok(())
                    } else {
                        Err(reader_open_error(state))
                    };
                    if let Some(done) = done.lock().ok().and_then(|mut guard| guard.take()) {
                        done(result, state, window);
                    }
                },
            );
            if !spawned {
                if let Some(done) = on_done.lock().ok().and_then(|mut guard| guard.take()) {
                    done(Err("阅读页加载暂不可用，请稍后重试".into()), state, window);
                }
            }
        }
        ReaderUiLoad::Jump(task) => {
            let on_done = std::sync::Arc::new(std::sync::Mutex::new(Some(on_done)));
            let done = on_done.clone();
            let spawned = state.borrow().tasks.spawn(
                move || task.run(),
                move |outcome, state, window| {
                    let ok = {
                        let mut borrowed = state.borrow_mut();
                        if borrowed.generations.reader_load != token
                            || borrowed.routes.current() != origin_route
                        {
                            return;
                        }
                        borrowed.host.reader_mut().finish_chapter_load(outcome)
                    };
                    let result = if ok {
                        finish_open_success(state, window, preserve_forward);
                        Ok(())
                    } else {
                        Err(reader_open_error(state))
                    };
                    if let Some(done) = done.lock().ok().and_then(|mut guard| guard.take()) {
                        done(result, state, window);
                    }
                },
            );
            if !spawned {
                if let Some(done) = on_done.lock().ok().and_then(|mut guard| guard.take()) {
                    done(Err("阅读页加载暂不可用，请稍后重试".into()), state, window);
                }
            }
        }
    }
}
pub(crate) fn dispatch_reader_chapter_task<F>(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    token: u64,
    task: xy_reader_app::ReaderChapterTask,
    on_done: F,
) where
    F: FnOnce(bool, &Rc<RefCell<AppState>>, &ReaderSliceWindow) + Send + 'static,
{
    let on_done = std::sync::Arc::new(std::sync::Mutex::new(Some(on_done)));
    let done = on_done.clone();
    let spawned = state.borrow().tasks.spawn(
        move || task.run(),
        move |outcome, state, window| {
            let ok = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.reader_load != token
                    || borrowed.routes.current() != Route::Reader
                {
                    return;
                }
                borrowed.host.reader_mut().finish_chapter_load(outcome)
            };
            if let Some(done) = done.lock().ok().and_then(|mut guard| guard.take()) {
                done(ok, state, window);
            }
        },
    );
    if !spawned {
        if let Some(done) = on_done.lock().ok().and_then(|mut guard| guard.take()) {
            done(false, state, window);
        }
    }
}

fn finish_page_action(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    _changed: bool,
    save_error: Option<xy_reader_app::ReadingError>,
) {
    refresh_after_action(state, window);
    if let Some(error) = save_error {
        window.set_error_text(se(&error, "保存阅读进度失败，请稍后重试").into());
    }
}

/// 统一退出阅读页回书架：先结束会话，再把错误投影到书架错误条。
fn reader_back_to_shelf(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let session_error = leave_reader_session(state);
    let query = window.get_shelf_query().to_string();
    refresh_shelf_view(state, window, &query);
    if let Some(error) = session_error {
        window.set_shelf_error(format!("已返回书架，但{error}").into());
    }
    reset_route_to_shelf(state, window);
    window.set_reader_toast("".into());
    sync_reader_overlays(state, window);
}

/// 返回键语义：统一覆盖浮层 → 阅读 chrome → 再按一次返回书架。
pub(crate) fn reader_back(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let has_overlay = !state.borrow().overlays.is_empty();
    if has_overlay {
        dismiss_top_overlay(state, window);
        return;
    }
    if state.borrow().reader_selection.is_some() {
        clear_reader_selection(state, window);
        return;
    }
    let mut borrowed = state.borrow_mut();
    if borrowed.reader_chrome_visible {
        borrowed.reader_chrome_visible = false;
        drop(borrowed);
        sync_reader_overlays(state, window);
        return;
    }
    let now = borrowed.host.now_ms();
    let armed = borrowed
        .reader_exit_armed_until
        .map(|until| now <= until)
        .unwrap_or(false);
    if armed {
        borrowed.reader_exit_armed_until = None;
        drop(borrowed);
        reader_back_to_shelf(state, window);
        return;
    }
    borrowed.reader_exit_armed_until = Some(now + 2_500);
    drop(borrowed);
    window.set_reader_toast("再按一次返回书架".into());
}

/// 上一章/下一章后台加载：先保存旧进度，成功后提交新章并再保存；失败保留旧章与旧进度。
fn chapter_turn_async(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, next: bool) {
    let (token, task, save_error) = {
        let mut borrowed = state.borrow_mut();
        if matches!(
            borrowed.host.reader().status(),
            xy_reader_app::ReaderStatus::Loading | xy_reader_app::ReaderStatus::Empty
        ) {
            return;
        }
        let now = borrowed.host.now_ms();
        let save_error = borrowed.host.reader_mut().save_progress(now).err();
        let task = if next {
            borrowed.host.reader_mut().begin_next_chapter()
        } else {
            borrowed.host.reader_mut().begin_previous_chapter()
        };
        let token = if task.is_some() {
            RequestGenerations::next(&mut borrowed.generations.reader_load)
        } else {
            borrowed.generations.reader_load
        };
        (token, task, save_error)
    };
    let Some(task) = task else {
        finish_page_action(state, window, true, save_error);
        return;
    };
    dispatch_reader_chapter_task(state, window, token, task, move |changed, state, window| {
        let save_error = if changed {
            let mut borrowed = state.borrow_mut();
            let now = borrowed.host.now_ms();
            borrowed.host.reader_mut().save_progress(now).err()
        } else {
            save_error
        };
        finish_page_action(state, window, changed, save_error);
        if changed {
            let chapter_title = state
                .borrow()
                .host
                .reader()
                .chapter()
                .map(|chapter| chapter.title.clone())
                .unwrap_or_default();
            record_reader_log(state, window, "加载", format!("切换章节：{chapter_title}"));
        }
    });
}

/// 登记阅读页全部回调（XY-IMPL-020 R-2b；W1-R1 统一浮层与返回）。
pub(crate) fn install_reader_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    macro_rules! page_turn {
        ($callback:ident, $method:ident, $scroll_down:expr) => {{
            let state = state.clone();
            let ui_weak = window.as_weak();
            window.$callback(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                // 滚动模式且滚动视口已激活：上一屏/下一屏改为滚动一屏，章末继续触发下一章；
                // 若旧布局回退分页（reader_scroll_active=false），仍走普通分页。
                if is_scroll_reading(state.borrow().host.settings().current())
                    && state.borrow().reader_scroll_active
                {
                    scroll_reader_page(&state, &window, $scroll_down);
                    return;
                }
                let (changed, save_error) = {
                    let mut borrowed = state.borrow_mut();
                    let changed = borrowed.host.reader_mut().$method();
                    let save_error = if changed {
                        let now = borrowed.host.now_ms();
                        borrowed.host.reader_mut().save_progress(now).err()
                    } else {
                        None
                    };
                    (changed, save_error)
                };
                finish_page_action(&state, &window, changed, save_error);
            });
        }};
    }
    page_turn!(on_prev_page, previous_page, false);
    page_turn!(on_next_page, next_page, true);

    // XY-PLAN-015 Phase 7：滚轮/触控板/拖动滚动条/方向键滚动入口。
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui = window.global::<ReaderUi>();
        ui.on_scroll_reader_by(move |delta| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            scroll_reader_by(&state, &window, delta as f32);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui = window.global::<ReaderUi>();
        ui.on_scroll_reader_to(move |ratio| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            scroll_reader_to_ratio(&state, &window, ratio);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui = window.global::<ReaderUi>();
        ui.on_scroll_reader_line(move |direction| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            scroll_reader_line(&state, &window, direction);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        let ui = window.global::<ReaderUi>();
        ui.on_scroll_reader_end(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            scroll_reader_end(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_prev_chapter(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            chapter_turn_async(&state, &window, false);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_next_chapter(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            chapter_turn_async(&state, &window, true);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_save_now(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let result = {
                let mut borrowed = state.borrow_mut();
                save_best_effort(&mut borrowed)
            };
            refresh_after_action(&state, &window);
            match result {
                Ok(()) => window.set_reader_toast("已保存阅读进度".into()),
                Err(error) => {
                    window.set_error_text(se(&error, "保存阅读进度失败，请稍后重试").into())
                }
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_back(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            reader_back(&state, &window);
        });
    }
    {
        // WIN-003：顶栏「←」是显式退出，不受右键/系统返回的 chrome 收起与二次确认影响。
        let state = state.clone();
        let ui_weak = window.as_weak();
        window
            .global::<crate::ReaderUi>()
            .on_reader_exit_to_shelf(move || {
                let Some(window) = ui_weak.upgrade() else {
                    return;
                };
                reader_back_to_shelf(&state, &window);
            });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_dismiss_overlay(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            dismiss_top_overlay(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_reader_chrome(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.reader_chrome_visible = !borrowed.reader_chrome_visible;
            }
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_reader_more(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.overlays.contains(Overlay::ReaderMoreMenu) {
                    borrowed.overlays.remove(Overlay::ReaderMoreMenu);
                } else {
                    borrowed.overlays.push(Overlay::ReaderMoreMenu);
                }
            }
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_toc(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().overlays.push(Overlay::ReaderToc);
            refresh_reader_meta(&state, &window);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_settings(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.reader_settings_page = 0; borrowed.overlays.push(Overlay::ReaderSettings);
            }
            super::refresh_reader_cache_settings(&state, &window);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_set_reader_settings_page(move |page| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().reader_settings_page = page.clamp(0, 6);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_font(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if !borrowed.overlays.contains(Overlay::ReaderSettings) {
                    borrowed.overlays.push(Overlay::ReaderSettings);
                }
                borrowed.overlays.push(Overlay::ReaderFont);
            }
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_reader_font(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().overlays.remove(Overlay::ReaderFont);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_cache(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.overlays.remove(Overlay::ReaderMoreMenu);
                borrowed.overlays.push(Overlay::ReaderCache);
            }
            project_reader_cache(&state, &window);
            super::reader_cache_task_projection::refresh_reader_cache_task_surface(&state, &window);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_search(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().overlays.push(Overlay::ReaderSearch);
            let query = state.borrow().reader_search_query.clone();
            if query.trim().is_empty() {
                window.set_reader_search_query(query.into());
                window.set_reader_search_results(slint::ModelRc::new(slint::VecModel::from(
                    Vec::<ReaderSearchItem>::new(),
                )));
                window.set_reader_search_count_text("".into());
                window
                    .global::<crate::ReaderUi>()
                    .set_reader_search_empty_kind("idle".into());
            } else {
                run_reader_search(&state, &window, &query);
            }
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_search_requested(move |query| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            run_reader_search(&state, &window, query.as_str());
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_search_jump(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (hit, book_id) = {
                let borrowed = state.borrow();
                let hit = borrowed
                    .reader_search_results
                    .get(index.max(0) as usize)
                    .cloned();
                let book_id = borrowed.host.reader().book().map(|book| book.id.clone());
                (hit, book_id)
            };
            let (Some(hit), Some(book_id)) = (hit, book_id) else {
                return;
            };
            let title = hit.chapter_title.clone();
            let page_label = hit.page_label.clone();
            open_reading_async(
                &state,
                &window,
                ReaderOpenTarget::Anchor {
                    book_id: &book_id,
                    chapter_index: hit.chapter_index,
                    chapter_offset: hit.chapter_offset,
                    excerpt: None,
                },
                false,
                move |result, state, window| match result {
                    Ok(()) => {
                        let query = state.borrow().reader_search_query.clone();
                        let query = query.trim().to_string();
                        record_reader_log(
                            state,
                            window,
                            "搜索",
                            format!("搜索跳转到 {title} · {page_label}（关键词：{query}）"),
                        );
                        window.set_reader_toast(
                            format!("已跳转到搜索结果：{title} · {page_label}").into(),
                        );
                    }
                    Err(error) => {
                        window.set_error_text(error.into());
                    }
                },
            );
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_log(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.overlays.remove(Overlay::ReaderMoreMenu);
                borrowed.overlays.push(Overlay::ReaderLog);
            }
            project_reader_log(&state, &window);
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_clear_reader_log(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            state.borrow_mut().reader_log_entries.clear();
            project_reader_log(&state, &window);
            window.set_reader_toast("阅读日志已清空".into());
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_chapters_order(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.toc_reversed = !borrowed.toc_reversed;
            }
            refresh_reader_meta(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_chapter(move |chapter_index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = state
                .borrow()
                .host
                .reader()
                .book()
                .map(|book| book.id.clone());
            let Some(book_id) = book_id else {
                return;
            };
            open_reading_async(
                &state,
                &window,
                ReaderOpenTarget::Anchor {
                    book_id: &book_id,
                    chapter_index: chapter_index.max(0) as i64,
                    chapter_offset: 0,
                    excerpt: None,
                },
                false,
                move |result, _state, window| {
                    if let Err(error) = result {
                        window.set_error_text(error.into());
                    }
                },
            );
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_reader_bookmark(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let bookmark = state
                .borrow()
                .host
                .bookmarks()
                .items()
                .get(index.max(0) as usize)
                .cloned();
            let Some(bookmark) = bookmark else {
                return;
            };
            let Some(book_id) = bookmark.book_id.clone() else {
                window.set_error_text("对应书籍已删除，无法跳转".into());
                return;
            };
            open_reading_async(
                &state,
                &window,
                ReaderOpenTarget::Anchor {
                    book_id: &book_id,
                    chapter_index: bookmark.chapter_index,
                    chapter_offset: bookmark.chapter_offset,
                    excerpt: Some(bookmark.excerpt.as_str()),
                },
                false,
                move |result, _state, window| {
                    if let Err(error) = result {
                        window.set_error_text(error.into());
                    }
                },
            );
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_remove_reader_bookmark(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let bookmark_id = state
                .borrow()
                .host
                .bookmarks()
                .items()
                .get(index.max(0) as usize)
                .map(|bookmark| bookmark.id.clone());
            let Some(bookmark_id) = bookmark_id else {
                return;
            };
            let result = state.borrow_mut().host.bookmarks_mut().remove(&bookmark_id);
            match result {
                Ok(removed) => {
                    refresh_reader_meta(&state, &window);
                    window.set_reader_toast(
                        if removed {
                            "已删除书签"
                        } else {
                            "书签不存在或已删除"
                        }
                        .into(),
                    );
                }
                Err(error) => window.set_error_text(se(&error, "删除书签失败，请稍后重试").into()),
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_refresh_current_chapter(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (token, task) = {
                let mut borrowed = state.borrow_mut();
                if matches!(
                    borrowed.host.reader().status(),
                    xy_reader_app::ReaderStatus::Loading
                ) {
                    return;
                }
                let task = borrowed.host.reader_mut().begin_retry_current();
                let token = if task.is_some() {
                    RequestGenerations::next(&mut borrowed.generations.reader_load)
                } else {
                    borrowed.generations.reader_load
                };
                (token, task)
            };
            let Some(task) = task else {
                refresh_after_action(&state, &window);
                let error = state
                    .borrow()
                    .host
                    .reader()
                    .last_error()
                    .unwrap_or("刷新当前章失败")
                    .to_string();
                window.set_error_text(error.into());
                return;
            };
            window.set_reader_toast("正在刷新当前章…".into());
            dispatch_reader_chapter_task(
                &state,
                &window,
                token,
                task,
                move |refreshed, state, window| {
                    window.set_reader_toast("".into());
                    if refreshed {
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
                            window.set_reader_toast("已刷新当前章并保留当前进度".into());
                        }
                        let chapter_title = state
                            .borrow()
                            .host
                            .reader()
                            .chapter()
                            .map(|chapter| chapter.title.clone())
                            .unwrap_or_default();
                        record_reader_log(
                            state,
                            window,
                            "刷新",
                            format!("刷新当前章：{chapter_title}"),
                        );
                    } else {
                        refresh_after_action(state, window);
                        let error = state
                            .borrow()
                            .host
                            .reader()
                            .last_error()
                            .unwrap_or("刷新当前章失败")
                            .to_string();
                        record_reader_log(state, window, "刷新", error.clone());
                        window.set_error_text(error.into());
                    }
                },
            );
        });
    }
    super::reader_purify::register(&state, &window);
    {
        let ui_weak = window.as_weak();
        window.on_reader_notice(move |message| {
            if let Some(window) = ui_weak.upgrade() {
                window.set_reader_toast(message);
            }
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_dismiss_reader_toast(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_reader_toast("".into());
            }
        });
    }

    // VS-21：长按选词、拖动扩选、取消/复制、查词浮层关闭与重试。
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_long_press(move |x, y| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                let Some(cell) = borrowed.reader_page_geometry.cell_at(x, y).cloned() else {
                    return;
                };
                borrowed.reader_selection_anchor = cell.index;
                borrowed.reader_selection = Some((cell.index, cell.index + 1));
                borrowed.reader_chrome_visible = false;
            }
            sync_reader_overlays(&state, &window);
            project_selection(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_select_extend(move |x, y| {
            let Some(_window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.reader_selection.is_none() {
                    return;
                }
                let Some(cell) = borrowed.reader_page_geometry.cell_at(x, y).cloned() else {
                    return;
                };
                let anchor = borrowed.reader_selection_anchor;
                let (start, end) = if anchor <= cell.index {
                    (anchor, cell.index + 1)
                } else {
                    (cell.index, anchor + 1)
                };
                borrowed.reader_selection = Some((start, end));
            }
            if let Some(window) = ui_weak.upgrade() {
                project_selection(&state, &window);
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_clear_selection(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            clear_reader_selection(&state, &window);
        });
    }
    {
        let ui_weak = window.as_weak();
        window.on_reader_copy_done(move || {
            if let Some(window) = ui_weak.upgrade() {
                window.set_reader_toast("已复制选中文字".into());
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_lookup_selection(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = {
                let borrowed = state.borrow();
                let Some((start, end)) = borrowed.reader_selection else {
                    return;
                };
                selection_text_for_state(&borrowed, start, end)
            };
            if query.trim().is_empty() {
                window.set_reader_toast("请选择要查询的文字".into());
                return;
            }
            let (token, task) = {
                let mut borrowed = state.borrow_mut();
                borrowed.overlays.push(Overlay::ReaderDictionary);
                borrowed.reader_chrome_visible = false;
                let token = RequestGenerations::next(&mut borrowed.generations.dictionary);
                let task = borrowed.host.dictionary_mut().prepare_lookup(&query);
                (token, task)
            };
            // 后台查词期间保持阅读会话不暂停、不改进度；完成后仅当前代次可回填浮层。
            match task {
                Some(task) => dispatch_dictionary_task(&state, &window, token, task),
                None => {
                    let snapshot = state.borrow().host.dictionary().snapshot();
                    project_dictionary_state(&window, &snapshot);
                }
            }
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_dictionary_close(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.overlays.remove(Overlay::ReaderDictionary);
            }
            sync_reader_overlays(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_reader_dictionary_retry(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if !state.borrow().overlays.contains(Overlay::ReaderDictionary) {
                return;
            }
            let (token, task) = {
                let mut borrowed = state.borrow_mut();
                let token = RequestGenerations::next(&mut borrowed.generations.dictionary);
                let task = borrowed.host.dictionary_mut().prepare_retry();
                (token, task)
            };
            match task {
                Some(task) => dispatch_dictionary_task(&state, &window, token, task),
                None => {
                    let snapshot = state.borrow().host.dictionary().snapshot();
                    project_dictionary_state(&window, &snapshot);
                }
            }
        });
    }
}
