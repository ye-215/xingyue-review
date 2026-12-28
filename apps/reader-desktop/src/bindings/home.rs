use super::home_format::format_duration;
use crate::async_tasks::RequestGenerations;
use crate::navigation::{DetailOrigin, Route};
use crate::*;

fn format_goal_summary(minutes: Option<u32>, words: Option<u32>) -> String {
    let mut parts = Vec::new();
    if let Some(minutes) = minutes {
        parts.push(format!("每日 {minutes} 分钟"));
    }
    if let Some(words) = words {
        parts.push(format!("每日 {words} 字"));
    }
    if parts.is_empty() {
        "未设置目标".to_string()
    } else {
        parts.join(" · ")
    }
}
fn format_goal_progress(progress: Option<&xy_reader_app::GoalProgress>) -> String {
    let Some(progress) = progress else {
        return String::new();
    };
    let mut parts = Vec::new();
    if let Some(percent) = progress.minutes_percent {
        parts.push(format!("时长达成 {percent}%"));
    }
    if let Some(percent) = progress.words_percent {
        parts.push(format!("字数达成 {percent}%"));
    }
    parts.join(" · ")
}
pub(crate) fn apply_home_snapshot(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &HomeState,
) {
    let mut book_ids = Vec::new();
    let recent: Vec<HomeRecentItem> = snapshot
        .recent
        .iter()
        .enumerate()
        .map(|(index, item)| {
            book_ids.push(item.book_id.clone());
            let chapter = item
                .chapter_title
                .as_deref()
                .filter(|title| !title.is_empty())
                .unwrap_or("暂无章节进度");
            HomeRecentItem {
                index: index as i32,
                title: format!("{} · {}", item.book_name, item.book_author).into(),
                subtitle: format!("{} · 累计 {}", chapter, format_duration(item.total_read_ms))
                    .into(),
            }
        })
        .collect();
    let records: Vec<HomeRecordItem> = snapshot
        .records
        .iter()
        .enumerate()
        .map(|(index, session)| HomeRecordItem {
            index: index as i32,
            title: format!(
                "{} · {}",
                session.book_name,
                session
                    .chapter_index
                    .map(|index| format!("第 {} 章", index + 1))
                    .unwrap_or_else(|| "章节未记录".to_string())
            )
            .into(),
            subtitle: format!(
                "{} · {} 字",
                format_duration((session.end_at - session.start_at).max(0)),
                session.word_count
            )
            .into(),
        })
        .collect();
    let mut recommendation_keys = Vec::new();
    let recommendations: Vec<HomeRecommendItem> = snapshot
        .recommendations
        .iter()
        .enumerate()
        .map(|(index, item)| {
            recommendation_keys.push(item.detail_key.clone());
            HomeRecommendItem {
                index: index as i32,
                title: format!("{} · {}", item.name, item.author).into(),
                subtitle: format!("{} · {}", item.source_name, item.book_type).into(),
            }
        })
        .collect();
    {
        let mut borrowed = state.borrow_mut();
        borrowed.home_book_ids = book_ids;
        borrowed.home_record_book_ids = snapshot.record_book_ids.clone();
        borrowed.home_recommendation_keys = recommendation_keys;
    }
    window.set_home_recent(slint::ModelRc::new(slint::VecModel::from(recent)));
    window.set_home_records(slint::ModelRc::new(slint::VecModel::from(records)));
    window.set_home_recommendations(slint::ModelRc::new(slint::VecModel::from(recommendations)));
    let active_source_name = snapshot
        .active_source_key
        .as_deref()
        .and_then(|key| {
            snapshot
                .sources
                .iter()
                .find(|option| option.source_key == key)
                .map(|option| option.source_name.clone())
        })
        .unwrap_or_else(|| "全部".to_string());
    window.set_home_source_label(format!("推荐源：{active_source_name}").into());
    window.set_home_stale(snapshot.stale);
    // 统计卡已有「今日阅读」标题，投影值只保留时长与字数；旧值「今日阅读 0 秒 · 0 字」会与标题重复。
    window.set_home_today(
        format!(
            "{} · {} 字",
            format_duration(snapshot.today_read_ms),
            snapshot.today_read_words
        )
        .into(),
    );
    window.set_home_goal_summary(
        format_goal_summary(snapshot.goal_minutes, snapshot.goal_words).into(),
    );
    window.set_home_goal_progress(format_goal_progress(snapshot.goal_progress.as_ref()).into());
    window.set_home_goal_editing(snapshot.goal_editing);
    window.set_home_goal_input_minutes(snapshot.goal_input_minutes.clone().into());
    window.set_home_goal_input_words(snapshot.goal_input_words.clone().into());
    window.set_home_stats(
        format!(
            "已读 {} 本 · 累计 {} · {} 字",
            snapshot.overview.total_books,
            format_duration(snapshot.overview.total_read_ms),
            snapshot.overview.total_read_words
        )
        .into(),
    );
    window.set_home_error(snapshot.error.clone().unwrap_or_default().into());
}
fn refresh_home_async(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (token, context, task, immediate) = {
        let mut borrowed = state.borrow_mut();
        if let Err(error) = borrowed.host.ensure_local_date_summaries() {
            eprintln!("刷新首页时校验本地日期汇总失败：{error}");
            borrowed
                .host
                .home_mut()
                .set_local_summary_error("本地日期汇总更新失败，已沿用上次统计");
        }
        let token = RequestGenerations::next(&mut borrowed.generations.home_refresh);
        let (context, task) = borrowed.host.home_mut().prepare_refresh();
        let immediate = borrowed.host.home().snapshot();
        (token, context, task, immediate)
    };
    // 先展示本地统计/最近阅读，推荐结果在后台线程返回后回填；失败保留旧推荐。
    apply_home_snapshot(state, window, &immediate);
    let job_context = context.clone();
    let spawned = state.borrow().tasks.spawn(
        move || (job_context, task.run()),
        move |(context, result), state, window| {
            let snapshot = {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.home_refresh != token {
                    return;
                }
                borrowed
                    .host
                    .home_mut()
                    .apply_refresh_result(context, result)
            };
            apply_home_snapshot(state, window, &snapshot);
        },
    );
    if !spawned {
        super::spawn_fallbacks::home_refresh_failed(state, window, token, context);
    }
}

pub(crate) fn open_home_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    refresh_home_async(state, window);
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() != Route::Maintenance {
            borrowed.routes.clear_to(Route::Shelf);
        }
        borrowed.routes.push(Route::Home);
    }
    sync_route_projection(state, window);
}

/// 登记首页回调（XY-IMPL-020 R-2d）：刷新、切换推荐源、推荐/记录进入详情与继续阅读。
pub(crate) fn install_home_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_home(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_home_view(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_refresh_home(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            refresh_home_async(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_cycle_home_source(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow_mut().host.home_mut().cycle_source();
            apply_home_snapshot(&state, &window, &snapshot);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_home_goal_editor(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow_mut().host.home_mut().open_goal_editor();
            apply_home_snapshot(&state, &window, &snapshot);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_cancel_home_goal_editor(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow_mut().host.home_mut().cancel_goal_editor();
            apply_home_snapshot(&state, &window, &snapshot);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_save_home_goal(move |minutes, words| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state
                .borrow_mut()
                .host
                .home_mut()
                .save_reading_goal(&minutes, &words);
            apply_home_snapshot(&state, &window, &snapshot);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_clear_home_goal(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let snapshot = state.borrow_mut().host.home_mut().clear_reading_goal();
            let cleared = snapshot.error.is_none();
            apply_home_snapshot(&state, &window, &snapshot);
            if cleared {
                refresh_home_async(&state, &window);
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_home_detail(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let detail_key = {
                let borrowed = state.borrow();
                borrowed
                    .home_recommendation_keys
                    .get(index.max(0) as usize)
                    .cloned()
            };
            let Some(detail_key) = detail_key else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.search_detail = false;
                borrowed
                    .routes
                    .replace_all(vec![Route::Shelf, Route::Home, Route::BookDetail]);
            }
            load_detail_key(&state, &window, &detail_key, DetailOrigin::Home);
            window.set_detail_back_label("← 首页".into());
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_home_book_detail(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = {
                let borrowed = state.borrow();
                borrowed
                    .home_record_book_ids
                    .get(index.max(0) as usize)
                    .cloned()
            };
            let Some(Some(book_id)) = book_id else {
                window.set_home_error("书籍已删除，无法打开详情".into());
                return;
            };
            let (mut added, mut detail_book_id) = {
                let mut borrowed = state.borrow_mut();
                // 加载失败会进入 BookDetailState::Error，由 apply_detail_state 展示。
                borrowed.host.detail_mut().load_for_book(&book_id);
                borrowed.detail_key = None;
                borrowed.detail_book_id = Some(book_id.clone());
                borrowed.detail_from_home = true;
                borrowed.detail_origin = Some(DetailOrigin::Home);
                borrowed.search_detail = false;
                borrowed
                    .routes
                    .replace_all(vec![Route::Shelf, Route::Home, Route::BookDetail]);
                (true, Some(book_id))
            };
            {
                let mut borrowed = state.borrow_mut();
                apply_detail_state(
                    &window,
                    borrowed.host.detail(),
                    &mut added,
                    &mut detail_book_id,
                );
            }
            crate::bindings::book_detail::project_detail_cover_and_schedule(&state, &window);
            window.set_detail_back_label("← 首页".into());
            window.set_detail_added(true);
            window.set_detail_message("".into());
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_home(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            super::home_actions::go_home_shelf(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_home_book(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let book_id = {
                let borrowed = state.borrow();
                match borrowed.home_book_ids.get(index.max(0) as usize) {
                    Some(id) => id.clone(),
                    None => return,
                }
            };
            open_reading_async(
                &state,
                &window,
                ReaderOpenTarget::Resume(&book_id),
                false,
                move |result, _state, window| {
                    if let Err(error) = result {
                        let message = if error.starts_with("打开书籍失败") {
                            error
                        } else {
                            format!("打开书籍失败：{error}")
                        };
                        window.set_home_error(message.clone().into());
                        window.set_error_text(message.into());
                    }
                },
            );
        });
    }
}
pub(crate) fn back_home_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    super::home_actions::back_home(state, window);
}
