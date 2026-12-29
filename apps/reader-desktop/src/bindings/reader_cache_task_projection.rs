//! 离线缓存任务投影：范围/章节/缓存计数由 Host 只读预览或 CacheTaskSnapshot 真实投影。
use crate::*;
use std::cell::RefCell;
use std::rc::Rc;
use xy_reader_app::safe_error_text as se;
use xy_reader_app::{CacheRangeMode, CacheTaskState};

pub(super) fn mode_from_code(code: i32) -> CacheRangeMode {
    match code {
        1 => CacheRangeMode::FromCurrent,
        2 => CacheRangeMode::WholeBook,
        _ => CacheRangeMode::AfterCurrent,
    }
}

fn mode_code(mode: CacheRangeMode) -> i32 {
    match mode {
        CacheRangeMode::AfterCurrent => 0,
        CacheRangeMode::FromCurrent => 1,
        CacheRangeMode::WholeBook => 2,
    }
}

pub(super) fn state_text(state: CacheTaskState) -> &'static str {
    match state {
        CacheTaskState::Idle => "idle",
        CacheTaskState::Running => "running",
        CacheTaskState::Pausing => "pausing",
        CacheTaskState::Paused => "paused",
        CacheTaskState::Cancelling => "cancelling",
    }
}

/// 打开浮层/调整范围/任务轮询时刷新投影；无当前书时所有计数归零并禁用开始。
pub(super) fn refresh_reader_cache_task_surface(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (book_id, current_index) = {
        let borrowed = state.borrow();
        let reader = borrowed.host.reader();
        (
            reader.book().map(|book| book.id.clone()),
            reader.chapter().map(|chapter| chapter.chapter_index),
        )
    };
    let snapshot = state.borrow().host.chapter_cache_task_snapshot();
    let mut total = 0usize;
    let mut cached = 0usize;
    let mut first_index = 0i64;
    let mut last_index = 0i64;
    let mut selected = 0usize;
    let mut missing = 0usize;
    let mut range_mode = CacheRangeMode::AfterCurrent;
    let mut start_index = 0i64;
    let mut end_index = 0i64;
    let mut can_start = false;
    let mut preview_error: Option<String> = None;

    if let Some(book_id) = book_id.as_deref() {
        {
            let mut borrowed = state.borrow_mut();
            if borrowed.reader_cache_book_id.as_deref() != Some(book_id) {
                borrowed.reader_cache_book_id = Some(book_id.to_string());
                borrowed.reader_cache_range_mode = 0;
                borrowed.reader_cache_start_index = current_index;
                borrowed.reader_cache_end_index = None;
            }
        }
        let whole = state.borrow().host.preview_chapter_cache_range(
            book_id,
            CacheRangeMode::WholeBook,
            0,
            i64::MAX,
        );
        match whole {
            Ok(whole) => {
                total = whole.total;
                cached = whole.cached;
                first_index = whole.first_index;
                last_index = whole.last_index;
                let (code, start, end) = {
                    let mut borrowed = state.borrow_mut();
                    if borrowed.reader_cache_start_index.is_none() {
                        borrowed.reader_cache_start_index =
                            Some(current_index.unwrap_or(first_index));
                    }
                    if borrowed.reader_cache_end_index.is_none() {
                        borrowed.reader_cache_end_index = Some(last_index);
                    }
                    (
                        borrowed.reader_cache_range_mode,
                        borrowed.reader_cache_start_index.unwrap_or(first_index),
                        borrowed.reader_cache_end_index.unwrap_or(last_index),
                    )
                };
                range_mode = mode_from_code(code);
                if range_mode == CacheRangeMode::WholeBook {
                    start_index = first_index;
                    end_index = last_index;
                } else {
                    start_index = start;
                    end_index = end;
                }
                let preview = state.borrow().host.preview_chapter_cache_range(
                    book_id,
                    range_mode,
                    start_index,
                    end_index,
                );
                match preview {
                    Ok(range) => {
                        selected = range.total;
                        missing = range.missing;
                        let in_bounds = range_mode == CacheRangeMode::WholeBook
                            || (start_index >= first_index
                                && end_index <= last_index
                                && start_index <= end_index);
                        can_start =
                            snapshot.state == CacheTaskState::Idle && in_bounds && range.total > 0;
                    }
                    Err(error) => preview_error = Some(se(&error, "读取缓存范围失败，请稍后重试")),
                }
            }
            Err(error) => preview_error = Some(se(&error, "读取章节缓存统计失败，请稍后重试")),
        }
    }

    let active = snapshot.state != CacheTaskState::Idle;
    let (waiting, downloading, paused, failed) = if active {
        let waiting = snapshot.waiting;
        let paused = if matches!(
            snapshot.state,
            CacheTaskState::Paused | CacheTaskState::Pausing
        ) {
            waiting
        } else {
            0
        };
        (
            if paused > 0 { 0 } else { waiting },
            snapshot.downloading,
            paused,
            snapshot.failed,
        )
    } else {
        (0, 0, 0, 0)
    };
    if active {
        selected = snapshot.total;
        missing = snapshot.missing;
        can_start = false;
    }
    let progress = if total > 0 {
        (cached as f32 / total as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let can_pause = matches!(
        snapshot.state,
        CacheTaskState::Running | CacheTaskState::Pausing | CacheTaskState::Paused
    );
    let can_retry = snapshot.failed > 0 && snapshot.state != CacheTaskState::Cancelling;
    let error = {
        let borrowed = state.borrow();
        borrowed
            .reader_cache_task_error
            .clone()
            .or_else(|| borrowed.host.maintenance().snapshot().cache_error.clone())
            .or(preview_error)
            .unwrap_or_default()
    };
    let total_for_ui = if book_id.is_some() { total as i32 } else { 0 };
    let ui = window.global::<crate::ReaderUi>();
    ui.set_reader_cache_total_chapters(total_for_ui);
    ui.set_reader_cache_cached_chapters(cached as i32);
    ui.set_reader_cache_progress_ratio(progress);
    ui.set_reader_cache_range_mode(mode_code(range_mode));
    ui.set_reader_cache_start_index(start_index as i32);
    ui.set_reader_cache_end_index(end_index as i32);
    ui.set_reader_cache_selected_count(selected as i32);
    ui.set_reader_cache_missing_count(missing as i32);
    ui.set_reader_cache_waiting_count(waiting as i32);
    ui.set_reader_cache_downloading_count(downloading as i32);
    ui.set_reader_cache_paused_count(paused as i32);
    ui.set_reader_cache_failed_count(failed as i32);
    ui.set_reader_cache_task_state(state_text(snapshot.state).into());
    ui.set_reader_cache_can_start(can_start);
    ui.set_reader_cache_can_pause(can_pause);
    ui.set_reader_cache_can_retry(can_retry);
    ui.set_reader_cache_error(error.into());
}
