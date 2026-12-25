use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;

pub(crate) fn sub_kind_label(index: i32) -> &'static str {
    SUB_KINDS
        .get(index.max(0) as usize % SUB_KINDS.len())
        .copied()
        .unwrap_or(SubscriptionKind::Article)
        .label()
}

pub(crate) fn sub_kind_at(index: i32) -> SubscriptionKind {
    SUB_KINDS
        .get(index.max(0) as usize % SUB_KINDS.len())
        .copied()
        .unwrap_or(SubscriptionKind::Article)
}

pub(crate) fn refresh_subscription_sources(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (items, message) = {
        let mut borrowed = state.borrow_mut();
        let snapshot = borrowed.host.subscription_mut().load_sources().clone();
        match snapshot {
            SubscriptionSourcesState::Ready(sources) => {
                let ids: Vec<String> = sources.iter().map(|source| source.id.clone()).collect();
                borrowed.sub_source_ids = ids;
                let items: Vec<SubscriptionSourceItem> = sources
                    .iter()
                    .enumerate()
                    .map(|(index, source)| SubscriptionSourceItem {
                        index: index as i32,
                        title: source.name.clone().into(),
                        icon: source
                            .name
                            .trim()
                            .chars()
                            .next()
                            .unwrap_or('订')
                            .to_string()
                            .into(),
                        subtitle: format!("{} · {}", source.kind.label(), source.source_url).into(),
                        state: format!(
                            "分组：{} · {}",
                            if source.group_names.is_empty() {
                                "无".to_string()
                            } else {
                                source.group_names.join(" / ")
                            },
                            match source.last_update_status.as_deref() {
                                Some("ok") => "最近刷新成功".to_string(),
                                Some("error") => format!(
                                    "最近刷新失败：{}",
                                    source.last_update_error.as_deref().unwrap_or("未知错误")
                                ),
                                _ => "尚未刷新".to_string(),
                            }
                        )
                        .into(),
                    })
                    .collect();
                (items, None)
            }
            SubscriptionSourcesState::Empty => {
                borrowed.sub_source_ids.clear();
                (Vec::new(), Some("还没有订阅源，先添加一个".to_string()))
            }
            SubscriptionSourcesState::Error(error) => {
                borrowed.sub_source_ids.clear();
                (Vec::new(), Some(format!("加载订阅源失败：{error}")))
            }
            SubscriptionSourcesState::Idle | SubscriptionSourcesState::Loading => {
                (Vec::new(), None)
            }
        }
    };
    window.set_subscription_sources(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_sub_message(message.clone().unwrap_or_default().into());
}

pub(crate) fn refresh_subscription_articles(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (items, message) = {
        let mut borrowed = state.borrow_mut();
        let snapshot = borrowed.host.subscription().articles_state().clone();
        match snapshot {
            SubscriptionArticlesState::Ready { articles, .. } => {
                let ids: Vec<String> = articles.iter().map(|article| article.id.clone()).collect();
                borrowed.sub_article_ids = ids;
                let items: Vec<SubscriptionArticleItem> = articles
                    .iter()
                    .enumerate()
                    .map(|(index, article)| SubscriptionArticleItem {
                        index: index as i32,
                        title: article.title.clone().into(),
                        subtitle: format!(
                            "{} · {}",
                            article.content_type.label(),
                            if article.is_read { "已读" } else { "未读" }
                        )
                        .into(),
                        state: format!("进度 {}", article.read_progress).into(),
                    })
                    .collect();
                (items, None)
            }
            SubscriptionArticlesState::Empty { .. } => {
                borrowed.sub_article_ids.clear();
                (Vec::new(), Some("该订阅暂无条件，点击刷新拉取".to_string()))
            }
            SubscriptionArticlesState::Error(error) => {
                borrowed.sub_article_ids.clear();
                (Vec::new(), Some(format!("加载条目失败：{error}")))
            }
            SubscriptionArticlesState::Idle | SubscriptionArticlesState::Loading => {
                (Vec::new(), None)
            }
        }
    };
    window.set_subscription_articles(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_sub_message(message.clone().unwrap_or_default().into());
}

pub(crate) fn apply_subscription_reader(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let reader_snapshot = state.borrow().host.subscription().reader_state().clone();
    match reader_snapshot {
        SubscriptionReaderState::ArticleReady(view) => {
            let text = view
                .layout
                .page_span(view.page)
                .map(|span| {
                    let chars: Vec<char> = view.content_text.chars().collect();
                    let start = span.start_offset.max(0) as usize;
                    let end = (span.end_offset.max(0) as usize).min(chars.len());
                    chars
                        .get(start..end)
                        .map(|slice| slice.iter().collect::<String>())
                        .unwrap_or_default()
                })
                .unwrap_or_default();
            window.set_sub_reader_title(view.article.title.clone().into());
            window.set_sub_reader_subtitle(format!("{} · 文章", view.source_name).into());
            window.set_sub_reader_status(
                format!(
                    "第 {} / {} 页 · 字符偏移 {}{}",
                    view.page + 1,
                    view.layout.page_count(),
                    view.offset,
                    if view.article.is_read {
                        " · 已读"
                    } else {
                        ""
                    }
                )
                .into(),
            );
            window.set_sub_reader_text(text.into());
            window.set_sub_reader_is_media(false);
            window.set_sub_reader_step(1);
        }
        SubscriptionReaderState::MediaReady {
            source_name,
            article,
            content_text,
            progress,
            is_read,
        } => {
            let kind = article.content_type;
            let status = match kind {
                SubscriptionKind::Comic => format!(
                    "漫画查看 · 第 {} 页 · 进度 {}{}",
                    progress + 1,
                    progress,
                    if is_read { " · 已读" } else { "" }
                ),
                SubscriptionKind::Image => format!(
                    "图片查看 · 进度 {}{}",
                    progress,
                    if is_read { " · 已读" } else { "" }
                ),
                SubscriptionKind::Audio => format!(
                    "音频占位播放 · 进度 {}%{}",
                    progress,
                    if is_read { " · 已读" } else { "" }
                ),
                SubscriptionKind::Video => format!(
                    "视频占位播放 · 进度 {}%{}",
                    progress,
                    if is_read { " · 已读" } else { "" }
                ),
                SubscriptionKind::Article => "文章".to_string(),
            };
            window.set_sub_reader_title(article.title.clone().into());
            window.set_sub_reader_subtitle(format!("{} · {}", source_name, kind.label()).into());
            window.set_sub_reader_status(status.into());
            window.set_sub_reader_text(content_text.into());
            window.set_sub_reader_is_media(true);
            window.set_sub_reader_step(if kind == SubscriptionKind::Comic {
                1
            } else {
                25
            });
        }
        SubscriptionReaderState::Error(error) => {
            window.set_sub_message(format!("打开条目失败：{error}").into());
        }
        SubscriptionReaderState::Idle | SubscriptionReaderState::Loading => {}
    }
}

/// 登记订阅页回调（XY-IMPL-020 R-2d）：订阅源、条目列表与订阅阅读器。
pub(crate) fn install_subscription_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_subscriptions(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            window.set_sub_kind_index(0);
            window.set_sub_kind_label("文章".into());
            {
                let mut borrowed = state.borrow_mut();
                borrowed.routes.clear_to(Route::Shelf);
                borrowed.routes.push(Route::SubscriptionSources);
                borrowed.sub_has_articles = false;
                borrowed.sub_has_reader = false;
            }
            sync_route_projection(&state, &window);
            refresh_subscription_sources(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_subscriptions(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let query = window.get_shelf_query().to_string();
            reset_route_to_shelf(&state, &window);
            refresh_shelf_view(&state, &window, &query);
        });
    }

    {
        let ui_weak = window.as_weak();
        window.on_cycle_sub_kind(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let next = (window.get_sub_kind_index() + 1) % SUB_KINDS.len() as i32;
            window.set_sub_kind_index(next);
            window.set_sub_kind_label(sub_kind_label(next).into());
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_add_subscription(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let draft = SubscriptionSourceDraft {
                source_url: window.get_sub_url().to_string(),
                name: window.get_sub_name().to_string(),
                kind: sub_kind_at(window.get_sub_kind_index()),
                group_names: window
                    .get_sub_group()
                    .to_string()
                    .split([',', '，'])
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect(),
            };
            let outcome = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                borrowed.host.subscription_mut().add_source(&draft, now)
            };
            match outcome {
                Ok(result) => {
                    window.set_sub_url("".into());
                    window.set_sub_name("".into());
                    window.set_sub_group("".into());
                    refresh_subscription_sources(&state, &window);
                    window.set_sub_message(
                        match result {
                            xy_reader_core::SubscriptionSourceWriteOutcome::Created => {
                                "订阅源已添加"
                            }
                            xy_reader_core::SubscriptionSourceWriteOutcome::Updated => {
                                "订阅源已更新"
                            }
                        }
                        .into(),
                    );
                }
                Err(error) => {
                    window.set_sub_message(format!("添加失败：{error}").into());
                }
            }
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_select_subscription_source(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (source_id, source_name) = {
                let borrowed = state.borrow();
                let source_id = borrowed.sub_source_ids.get(index.max(0) as usize).cloned();
                let source_name = match borrowed.host.subscription().sources_state() {
                    SubscriptionSourcesState::Ready(sources) => sources
                        .iter()
                        .find(|source| Some(&source.id) == source_id.as_ref())
                        .map(|source| source.name.clone()),
                    _ => None,
                };
                (source_id, source_name)
            };
            let Some(source_id) = source_id else {
                return;
            };
            let wide = state.borrow().layout_class.code() >= 2;
            {
                let mut borrowed = state.borrow_mut();
                // 加载失败会写入 articles_state=Error，由 refresh_subscription_articles 展示。
                borrowed.host.subscription_mut().load_articles(&source_id);
                borrowed.sub_active_source_name = source_name.unwrap_or_else(|| source_id.clone());
                borrowed.sub_has_articles = true;
                borrowed.sub_has_reader = false;
                if wide {
                    borrowed
                        .routes
                        .replace_all(vec![Route::Shelf, Route::SubscriptionSources]);
                } else if borrowed.routes.current() == Route::SubscriptionSources {
                    borrowed.routes.push(Route::SubscriptionArticles);
                } else {
                    borrowed.routes.replace_all(vec![
                        Route::Shelf,
                        Route::SubscriptionSources,
                        Route::SubscriptionArticles,
                    ]);
                }
            }
            window.set_sub_message("".into());
            let active_name = state.borrow().sub_active_source_name.clone();
            window.set_sub_active_source(active_name.into());
            refresh_subscription_articles(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_refresh_subscription_source(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let source_id = state
                .borrow()
                .host
                .subscription()
                .active_source_id()
                .map(str::to_string);
            let Some(source_id) = source_id else {
                window.set_sub_message("请先选择订阅源".into());
                return;
            };
            let (token, task) = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                let token =
                    RequestGenerations::next(&mut borrowed.generations.subscription_refresh);
                let task = borrowed
                    .host
                    .subscription_mut()
                    .prepare_refresh_source(&source_id, now);
                (token, task)
            };
            window.set_sub_message("正在刷新订阅源…".into());
            let refreshed_source = source_id.clone();
            state.borrow().tasks.spawn(
                move || task.run(),
                move |result, state, window| {
                    let message = {
                        let mut borrowed = state.borrow_mut();
                        if borrowed.generations.subscription_refresh != token {
                            return;
                        }
                        match borrowed
                            .host
                            .subscription_mut()
                            .apply_refresh_source_result(&refreshed_source, result)
                        {
                            Ok(result) => format!(
                                "刷新完成：拉取 {} 条，新增 {}，更新 {}",
                                result.fetched_count, result.inserted_count, result.updated_count
                            ),
                            Err(error) => format!("刷新失败（已保留上次条目）：{error}"),
                        }
                    };
                    refresh_subscription_sources(state, window);
                    refresh_subscription_articles(state, window);
                    window.set_sub_message(message.into());
                },
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_back_to_subscriptions(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (wide, current) = {
                let borrowed = state.borrow();
                (borrowed.layout_class.code() >= 2, borrowed.routes.current())
            };
            if wide && current == Route::SubscriptionSources {
                {
                    let mut borrowed = state.borrow_mut();
                    borrowed.sub_has_articles = false;
                    borrowed.sub_has_reader = false;
                }
                window.set_sub_message("".into());
                refresh_subscription_sources(&state, &window);
                sync_route_projection(&state, &window);
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                if current == Route::SubscriptionArticles {
                    borrowed.routes.back();
                } else {
                    borrowed
                        .routes
                        .replace_all(vec![Route::Shelf, Route::SubscriptionSources]);
                }
                borrowed.sub_has_articles = false;
                borrowed.sub_has_reader = false;
            }
            window.set_sub_message("".into());
            refresh_subscription_sources(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_subscription_article(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let article_id = state
                .borrow()
                .sub_article_ids
                .get(index.max(0) as usize)
                .cloned();
            let Some(article_id) = article_id else {
                return;
            };
            let wide = state.borrow().layout_class.code() >= 2;
            {
                let mut borrowed = state.borrow_mut();
                // 打开失败会进入 SubscriptionReaderState::Error，由 apply_subscription_reader 展示。
                borrowed
                    .host
                    .subscription_mut()
                    .open_article(&article_id, &LayoutSpec::default());
                borrowed.sub_active_article_id = Some(article_id.clone());
                borrowed.sub_has_articles = true;
                borrowed.sub_has_reader = true;
                if wide {
                    borrowed
                        .routes
                        .replace_all(vec![Route::Shelf, Route::SubscriptionSources]);
                } else if borrowed.routes.current() == Route::SubscriptionArticles {
                    borrowed.routes.push(Route::SubscriptionReader);
                } else {
                    borrowed.routes.replace_all(vec![
                        Route::Shelf,
                        Route::SubscriptionSources,
                        Route::SubscriptionArticles,
                        Route::SubscriptionReader,
                    ]);
                }
            }
            window.set_sub_message("".into());
            apply_subscription_reader(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_subscription_reader(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (wide, current) = {
                let borrowed = state.borrow();
                (borrowed.layout_class.code() >= 2, borrowed.routes.current())
            };
            if wide && current == Route::SubscriptionSources {
                {
                    let mut borrowed = state.borrow_mut();
                    if let Some(source_id) = borrowed.host.subscription().active_source_id() {
                        let source_id = source_id.to_string();
                        // 加载失败会写入 articles_state=Error，由 refresh_subscription_articles 展示。
                        borrowed.host.subscription_mut().load_articles(&source_id);
                    }
                    borrowed.sub_has_reader = false;
                }
                refresh_subscription_articles(&state, &window);
                sync_route_projection(&state, &window);
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                if let Some(source_id) = borrowed.host.subscription().active_source_id() {
                    let source_id = source_id.to_string();
                    // 加载失败会写入 articles_state=Error，由 refresh_subscription_articles 展示。
                    borrowed.host.subscription_mut().load_articles(&source_id);
                }
                if current == Route::SubscriptionReader {
                    borrowed.routes.back();
                }
                if borrowed.routes.current() != Route::SubscriptionArticles {
                    borrowed.routes.replace_all(vec![
                        Route::Shelf,
                        Route::SubscriptionSources,
                        Route::SubscriptionArticles,
                    ]);
                }
                borrowed.sub_has_articles = true;
                borrowed.sub_has_reader = false;
            }
            window.set_sub_message("".into());
            refresh_subscription_articles(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_sub_reader_prev(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (is_article, moved) = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                match borrowed.host.subscription().reader_state() {
                    SubscriptionReaderState::ArticleReady(_) => {
                        let moved = borrowed.host.subscription_mut().prev_article_page(now);
                        (true, moved)
                    }
                    SubscriptionReaderState::MediaReady {
                        article,
                        progress,
                        is_read,
                        ..
                    } => {
                        let kind = article.content_type;
                        let current_progress = *progress;
                        let current_read = *is_read;
                        let step =
                            if matches!(kind, SubscriptionKind::Comic | SubscriptionKind::Image) {
                                1
                            } else {
                                25
                            };
                        let max =
                            if matches!(kind, SubscriptionKind::Comic | SubscriptionKind::Image) {
                                4
                            } else {
                                100
                            };
                        let next = (current_progress - step).clamp(0, max);
                        let moved = borrowed.host.subscription_mut().save_media_progress(
                            next,
                            current_read,
                            now,
                        );
                        (false, moved)
                    }
                    _ => (false, false),
                }
            };
            apply_subscription_reader(&state, &window);
            window.set_sub_message(
                if moved {
                    if is_article {
                        "已保存阅读进度"
                    } else {
                        "已保存进度"
                    }
                } else if is_article {
                    "已经是第一页"
                } else {
                    "已经是起点"
                }
                .into(),
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_sub_reader_next(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let (is_article, moved) = {
                let mut borrowed = state.borrow_mut();
                let now = borrowed.host.now_ms();
                match borrowed.host.subscription().reader_state() {
                    SubscriptionReaderState::ArticleReady(_) => {
                        let moved = borrowed.host.subscription_mut().next_article_page(now);
                        (true, moved)
                    }
                    SubscriptionReaderState::MediaReady {
                        article,
                        progress,
                        is_read,
                        ..
                    } => {
                        let kind = article.content_type;
                        let current_progress = *progress;
                        let current_read = *is_read;
                        let step =
                            if matches!(kind, SubscriptionKind::Comic | SubscriptionKind::Image) {
                                1
                            } else {
                                25
                            };
                        let max =
                            if matches!(kind, SubscriptionKind::Comic | SubscriptionKind::Image) {
                                4
                            } else {
                                100
                            };
                        let next = (current_progress + step).clamp(0, max);
                        let read = current_read || next >= max;
                        let moved = borrowed
                            .host
                            .subscription_mut()
                            .save_media_progress(next, read, now);
                        (false, moved)
                    }
                    _ => (false, false),
                }
            };
            apply_subscription_reader(&state, &window);
            window.set_sub_message(
                if moved {
                    if is_article {
                        "已保存阅读进度"
                    } else {
                        "已保存进度"
                    }
                } else if is_article {
                    "已经是最后一页"
                } else {
                    "已经是终点"
                }
                .into(),
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_sub_reader_save(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let saved = {
                let mut borrowed = state.borrow_mut();
                match borrowed.host.subscription().reader_state() {
                    SubscriptionReaderState::ArticleReady(_) => {
                        let now = borrowed.host.now_ms();
                        borrowed
                            .host
                            .subscription_mut()
                            .save_article_progress_now(now)
                    }
                    SubscriptionReaderState::MediaReady {
                        progress, is_read, ..
                    } => {
                        let progress = *progress;
                        let is_read = *is_read;
                        let now = borrowed.host.now_ms();
                        borrowed
                            .host
                            .subscription_mut()
                            .save_media_progress(progress, is_read, now)
                    }
                    _ => false,
                }
            };
            apply_subscription_reader(&state, &window);
            window.set_sub_message(
                if saved {
                    "已保存进度"
                } else {
                    "保存失败"
                }
                .into(),
            );
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_sub_reader_mark_read(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let saved = {
                let mut borrowed = state.borrow_mut();
                match borrowed.host.subscription().reader_state() {
                    SubscriptionReaderState::MediaReady { article, .. } => {
                        let kind = article.content_type;
                        let max =
                            if matches!(kind, SubscriptionKind::Comic | SubscriptionKind::Image) {
                                4
                            } else {
                                100
                            };
                        let now = borrowed.host.now_ms();
                        borrowed
                            .host
                            .subscription_mut()
                            .save_media_progress(max, true, now)
                    }
                    _ => false,
                }
            };
            apply_subscription_reader(&state, &window);
            window.set_sub_message(
                if saved {
                    "已标记已读"
                } else {
                    "操作失败"
                }
                .into(),
            );
        });
    }
}
