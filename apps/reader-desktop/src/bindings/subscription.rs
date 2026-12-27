use chrono::TimeZone;
use xy_reader_app::SubscriptionArticle;

use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;

/// Phase 4 订阅资源列表默认每批展示条数（本地 limit，不落库）。
const SUB_PAGE_SIZE: i32 = 4;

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

fn sub_ui(window: &ReaderSliceWindow) -> crate::SubscriptionUi<'_> {
    window.global::<crate::SubscriptionUi>()
}

fn source_failed(source: &xy_reader_app::SubscriptionSource) -> bool {
    source.last_update_status.as_deref() == Some("error")
}

fn excerpt(text: &str, limit: usize) -> String {
    let mut out = String::new();
    for (index, ch) in text.trim().chars().enumerate() {
        if index >= limit {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

fn cover_text(title: &str) -> String {
    let text: String = title.trim().chars().take(2).collect();
    if text.is_empty() {
        "订".to_string()
    } else {
        text
    }
}

fn article_time_text(article: &SubscriptionArticle) -> String {
    if let Some(date) = article.pub_date.as_deref() {
        let trimmed = date.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Some(ms) = article.published_at {
        if let Some(dt) = chrono::Local.timestamp_millis_opt(ms).single() {
            return dt.format("%m-%d %H:%M").to_string();
        }
    }
    String::new()
}

fn kind_action_label(kind: SubscriptionKind) -> &'static str {
    match kind {
        SubscriptionKind::Video => "播放视频",
        SubscriptionKind::Comic => "阅读漫画",
        SubscriptionKind::Audio => "播放歌曲",
        SubscriptionKind::Article => "阅读文章",
        SubscriptionKind::Image => "查看图片",
    }
}

fn kind_stage_label(kind: SubscriptionKind) -> &'static str {
    match kind {
        SubscriptionKind::Video => "视频播放",
        SubscriptionKind::Comic => "漫画阅读",
        SubscriptionKind::Audio => "歌曲播放",
        SubscriptionKind::Article => "文章阅读",
        SubscriptionKind::Image => "图片查看",
    }
}

fn source_badge(
    source: &xy_reader_app::SubscriptionSource,
    selected: bool,
    active_unread: Option<usize>,
) -> (String, i32) {
    if source_failed(source) {
        return ("失败".to_string(), 3);
    }
    if !source.is_enabled {
        return ("停用".to_string(), 0);
    }
    if selected {
        if let Some(unread) = active_unread {
            return if unread > 0 {
                (unread.to_string(), 2)
            } else {
                ("0".to_string(), 0)
            };
        }
    }
    match source.last_update_status.as_deref() {
        Some("ok") => ("正常".to_string(), 1),
        _ => ("待刷新".to_string(), 0),
    }
}

fn source_state_text(source: &xy_reader_app::SubscriptionSource) -> String {
    let status = match source.last_update_status.as_deref() {
        Some("ok") => "最近刷新成功".to_string(),
        Some("error") => format!(
            "最近刷新失败：{}",
            source.last_update_error.as_deref().unwrap_or("未知错误")
        ),
        _ => "尚未刷新".to_string(),
    };
    format!(
        "{} · {} · {}",
        source.kind.label(),
        if source.is_enabled {
            "启用"
        } else {
            "停用"
        },
        status
    )
}

pub(crate) fn refresh_subscription_sources(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let snapshot = {
        let mut borrowed = state.borrow_mut();
        borrowed.host.subscription_mut().load_sources().clone()
    };
    let mut borrowed = state.borrow_mut();
    let ui = sub_ui(window);
    match snapshot {
        SubscriptionSourcesState::Ready(sources) => {
            let ids: Vec<String> = sources.iter().map(|source| source.id.clone()).collect();
            borrowed.sub_source_ids = ids;
            let active_id = borrowed
                .host
                .subscription()
                .active_source_id()
                .map(str::to_string);
            let active_unread = match borrowed.host.subscription().articles_state() {
                SubscriptionArticlesState::Ready {
                    source_id,
                    articles,
                } if active_id.as_deref() == Some(source_id.as_str()) => {
                    Some(articles.iter().filter(|article| !article.is_read).count())
                }
                SubscriptionArticlesState::Empty { source_id }
                    if active_id.as_deref() == Some(source_id.as_str()) =>
                {
                    Some(0)
                }
                _ => None,
            };
            let all_count = sources.len() as i32;
            let failed_count = sources
                .iter()
                .filter(|source| source_failed(source))
                .count() as i32;
            let unread_label = match active_unread {
                Some(count) => format!("未读 {count}"),
                None => "未读 —".to_string(),
            };
            let filter = if borrowed.sub_source_filter == 1 {
                1
            } else {
                0
            };
            let items: Vec<SubscriptionSourceItem> = sources
                .iter()
                .enumerate()
                .filter(|(_, source)| filter == 0 || source_failed(source))
                .map(|(index, source)| {
                    let selected = active_id.as_deref() == Some(source.id.as_str());
                    let (badge, badge_tone) = source_badge(source, selected, active_unread);
                    SubscriptionSourceItem {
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
                        badge: badge.into(),
                        badge_tone,
                        selected,
                        failed: source_failed(source),
                        state: source_state_text(source).into(),
                    }
                })
                .collect();
            ui.set_subscription_sources(slint::ModelRc::new(slint::VecModel::from(items)));
            ui.set_sub_source_filter(filter);
            ui.set_sub_all_count(all_count);
            ui.set_sub_failed_count(failed_count);
            ui.set_sub_unread_label(unread_label.into());
        }
        SubscriptionSourcesState::Empty => {
            borrowed.sub_source_ids.clear();
            ui.set_subscription_sources(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
            ui.set_sub_source_filter(borrowed.sub_source_filter);
            ui.set_sub_all_count(0);
            ui.set_sub_failed_count(0);
            ui.set_sub_unread_label("未读 —".into());
            ui.set_sub_message("还没有订阅源，先添加一个".into());
        }
        SubscriptionSourcesState::Error(error) => {
            borrowed.sub_source_ids.clear();
            ui.set_subscription_sources(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
            ui.set_sub_source_filter(borrowed.sub_source_filter);
            ui.set_sub_all_count(0);
            ui.set_sub_failed_count(0);
            ui.set_sub_unread_label("未读 —".into());
            ui.set_sub_message(format!("加载订阅源失败：{error}").into());
        }
        SubscriptionSourcesState::Idle | SubscriptionSourcesState::Loading => {
            ui.set_subscription_sources(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
        }
    }
}

fn only_all_category() -> Vec<SubscriptionCategoryItem> {
    vec![SubscriptionCategoryItem {
        label: "全部".into(),
        active: true,
    }]
}

fn project_subscription_list(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let snapshot = {
        let borrowed = state.borrow();
        borrowed.host.subscription().articles_state().clone()
    };
    let active_source_id = {
        let borrowed = state.borrow();
        borrowed
            .host
            .subscription()
            .active_source_id()
            .map(str::to_string)
    };
    let mut borrowed = state.borrow_mut();
    let ui = sub_ui(window);

    let SubscriptionArticlesState::Ready {
        source_id,
        articles,
    } = snapshot
    else {
        let (status, message) = match snapshot {
            SubscriptionArticlesState::Empty { .. } => ("empty".to_string(), String::new()),
            SubscriptionArticlesState::Error(error) => {
                ("error".to_string(), format!("加载资源失败：{error}"))
            }
            _ => ("loading".to_string(), String::new()),
        };
        borrowed.sub_active_category = "全部".to_string();
        borrowed.sub_article_ids.clear();
        ui.set_sub_categories(slint::ModelRc::new(slint::VecModel::from(
            only_all_category(),
        )));
        ui.set_sub_resources(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
        ui.set_sub_resources_status(status.into());
        ui.set_sub_resources_message(message.into());
        ui.set_sub_has_more(false);
        ui.set_sub_grid_view(borrowed.sub_grid_view);
        return;
    };

    if active_source_id.as_deref() != Some(source_id.as_str()) {
        borrowed.sub_active_category = "全部".to_string();
        borrowed.sub_article_ids.clear();
        ui.set_sub_categories(slint::ModelRc::new(slint::VecModel::from(
            only_all_category(),
        )));
        ui.set_sub_resources(slint::ModelRc::new(slint::VecModel::from(Vec::new())));
        ui.set_sub_resources_status("loading".into());
        ui.set_sub_resources_message("".into());
        ui.set_sub_has_more(false);
        ui.set_sub_grid_view(borrowed.sub_grid_view);
        return;
    }

    borrowed.sub_article_ids = articles.iter().map(|article| article.id.clone()).collect();
    let source_name = if borrowed.sub_active_source_name.trim().is_empty() {
        "订阅源".to_string()
    } else {
        borrowed.sub_active_source_name.clone()
    };
    let mut groups: Vec<String> = Vec::new();
    for article in &articles {
        if let Some(group) = article
            .group_name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if !groups.iter().any(|existing| existing == group) {
                groups.push(group.to_string());
            }
        }
    }
    if borrowed.sub_active_category != "全部"
        && !groups
            .iter()
            .any(|group| group == &borrowed.sub_active_category)
    {
        borrowed.sub_active_category = "全部".to_string();
    }
    let active_category = borrowed.sub_active_category.clone();
    let mut categories = Vec::with_capacity(groups.len() + 1);
    categories.push(SubscriptionCategoryItem {
        label: "全部".into(),
        active: active_category == "全部",
    });
    for group in &groups {
        categories.push(SubscriptionCategoryItem {
            label: group.clone().into(),
            active: &active_category == group,
        });
    }
    let filtered: Vec<&SubscriptionArticle> = articles
        .iter()
        .filter(|article| {
            active_category == "全部"
                || article.group_name.as_deref() == Some(active_category.as_str())
        })
        .collect();
    let limit = borrowed.sub_resource_limit.max(1) as usize;
    let visible: Vec<&SubscriptionArticle> = filtered.iter().take(limit).copied().collect();
    let items: Vec<SubscriptionResourceItem> = visible
        .iter()
        .enumerate()
        .map(|(shown_index, article)| {
            let original_index = articles
                .iter()
                .position(|candidate| candidate.id == article.id)
                .unwrap_or(shown_index);
            let category = article
                .group_name
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("未分类")
                .to_string();
            let meta = if category == "未分类" {
                source_name.clone()
            } else {
                format!("{} · {}", source_name, category)
            };
            let summary_source = if article.summary.trim().is_empty() {
                article.content.as_deref().unwrap_or("")
            } else {
                article.summary.as_str()
            };
            SubscriptionResourceItem {
                id: article.id.clone().into(),
                title: article.title.clone().into(),
                summary: excerpt(summary_source, 160).into(),
                category: category.into(),
                kind_label: article.content_type.label().into(),
                kind_key: article.content_type.as_str().into(),
                cover_index: original_index as i32,
                cover_text: cover_text(&article.title).into(),
                meta: meta.into(),
                time_text: article_time_text(article).into(),
                is_read: article.is_read,
            }
        })
        .collect();
    let has_more = filtered.len() > visible.len();
    ui.set_sub_categories(slint::ModelRc::new(slint::VecModel::from(categories)));
    ui.set_sub_resources(slint::ModelRc::new(slint::VecModel::from(items)));
    ui.set_sub_resources_status(if visible.is_empty() { "empty" } else { "ready" }.into());
    ui.set_sub_resources_message("".into());
    ui.set_sub_has_more(has_more);
    ui.set_sub_grid_view(borrowed.sub_grid_view);
}

pub(crate) fn refresh_subscription_articles(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    project_subscription_list(state, window);
}

fn apply_subscription_detail(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let snapshot = {
        let borrowed = state.borrow();
        borrowed.host.subscription().articles_state().clone()
    };
    let (selected_id, source_name) = {
        let borrowed = state.borrow();
        (
            borrowed.sub_active_article_id.clone(),
            borrowed.sub_active_source_name.clone(),
        )
    };
    let source_name = if source_name.trim().is_empty() {
        "订阅源".to_string()
    } else {
        source_name
    };
    let found = match snapshot {
        SubscriptionArticlesState::Ready { articles, .. } => selected_id.as_ref().and_then(|id| {
            articles
                .iter()
                .position(|article| &article.id == id)
                .map(|index| (articles[index].clone(), index))
        }),
        _ => None,
    };
    let ui = sub_ui(window);
    if let Some((article, index)) = found {
        let kind = article.content_type;
        let category = article
            .group_name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("未分类")
            .to_string();
        let time_text = article_time_text(&article);
        let meta = if time_text.is_empty() {
            source_name.clone()
        } else {
            format!("{} · {}", source_name, time_text)
        };
        let summary_source = if article.summary.trim().is_empty() {
            article.content.as_deref().unwrap_or("")
        } else {
            article.summary.as_str()
        };
        let summary = excerpt(summary_source, 260);
        ui.set_sub_detail_title(article.title.clone().into());
        ui.set_sub_detail_category(category.into());
        ui.set_sub_detail_kind(kind.label().into());
        ui.set_sub_detail_meta(meta.clone().into());
        ui.set_sub_detail_summary(summary.into());
        ui.set_sub_detail_action_label(kind_action_label(kind).into());
        ui.set_sub_detail_cover_index(index as i32);
        ui.set_sub_detail_cover_text(cover_text(&article.title).into());
        // 舞台初始回退值：打开失败或加载中仍保留正确标题/类型与封面。
        ui.set_sub_stage_kind(kind.as_str().into());
        ui.set_sub_stage_kind_label(kind_stage_label(kind).into());
        ui.set_sub_stage_progress(0);
        ui.set_sub_stage_progress_label("".into());
        ui.set_sub_stage_meta(meta.into());
        ui.set_sub_reader_title(article.title.clone().into());
        ui.set_sub_reader_subtitle(format!("{} · {}", source_name, kind.label()).into());
        ui.set_sub_reader_text("".into());
        ui.set_sub_reader_status("".into());
        ui.set_sub_reader_is_media(kind != SubscriptionKind::Article);
        ui.set_sub_reader_step(
            if matches!(kind, SubscriptionKind::Comic | SubscriptionKind::Image) {
                1
            } else {
                25
            },
        );
    } else {
        ui.set_sub_detail_title("".into());
        ui.set_sub_detail_category("".into());
        ui.set_sub_detail_kind("".into());
        ui.set_sub_detail_meta("".into());
        ui.set_sub_detail_summary("".into());
        ui.set_sub_detail_action_label("".into());
        ui.set_sub_detail_cover_index(0);
        ui.set_sub_detail_cover_text("".into());
        ui.set_sub_stage_kind("article".into());
        ui.set_sub_stage_kind_label("文章阅读".into());
        ui.set_sub_stage_progress(0);
        ui.set_sub_stage_progress_label("".into());
        ui.set_sub_stage_meta("".into());
        ui.set_sub_reader_title("".into());
        ui.set_sub_reader_subtitle("".into());
        ui.set_sub_reader_text("".into());
        ui.set_sub_reader_status("".into());
        ui.set_sub_reader_is_media(false);
        ui.set_sub_reader_step(1);
    }
}

pub(crate) fn apply_subscription_reader(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let reader_snapshot = state.borrow().host.subscription().reader_state().clone();
    let ui = sub_ui(window);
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
            let page_count = view.layout.page_count();
            let progress_percent = if page_count > 0 {
                ((view.page + 1) * 100 / page_count) as i32
            } else {
                0
            };
            let time_text = article_time_text(&view.article);
            let meta = if time_text.is_empty() {
                view.source_name.clone()
            } else {
                format!("{} · {}", view.source_name, time_text)
            };
            ui.set_sub_stage_kind("article".into());
            ui.set_sub_stage_kind_label("文章阅读".into());
            ui.set_sub_stage_progress(progress_percent);
            ui.set_sub_stage_progress_label(
                format!("第 {} / {} 页", view.page + 1, page_count).into(),
            );
            ui.set_sub_stage_meta(meta.into());
            ui.set_sub_reader_title(view.article.title.clone().into());
            ui.set_sub_reader_subtitle(format!("{} · 文章", view.source_name).into());
            ui.set_sub_reader_status(
                format!(
                    "第 {} / {} 页 · 字符偏移 {}{}",
                    view.page + 1,
                    page_count,
                    view.offset,
                    if view.article.is_read {
                        " · 已读"
                    } else {
                        ""
                    }
                )
                .into(),
            );
            ui.set_sub_reader_text(text.into());
            ui.set_sub_reader_is_media(false);
            ui.set_sub_reader_step(1);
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
                    "音频播放占位 · 进度 {}%{}",
                    progress,
                    if is_read { " · 已读" } else { "" }
                ),
                SubscriptionKind::Video => format!(
                    "视频播放占位 · 进度 {}%{}",
                    progress,
                    if is_read { " · 已读" } else { "" }
                ),
                SubscriptionKind::Article => "文章".to_string(),
            };
            let progress_percent = match kind {
                SubscriptionKind::Comic | SubscriptionKind::Image => {
                    ((progress.clamp(0, 4)) * 100 / 4) as i32
                }
                _ => progress.clamp(0, 100) as i32,
            };
            let progress_label = match kind {
                SubscriptionKind::Comic => format!("第 {} 页 · 漫画阅读占位", progress + 1),
                SubscriptionKind::Image => format!("图片查看占位 · 进度 {progress}"),
                SubscriptionKind::Audio => format!("播放进度 {progress}%"),
                SubscriptionKind::Video => format!("播放进度 {progress}%"),
                SubscriptionKind::Article => String::new(),
            };
            let time_text = article_time_text(&article);
            let meta = if time_text.is_empty() {
                source_name.clone()
            } else {
                format!("{} · {}", source_name, time_text)
            };
            ui.set_sub_stage_kind(kind.as_str().into());
            ui.set_sub_stage_kind_label(kind_stage_label(kind).into());
            ui.set_sub_stage_progress(progress_percent);
            ui.set_sub_stage_progress_label(progress_label.into());
            ui.set_sub_stage_meta(meta.into());
            ui.set_sub_reader_title(article.title.clone().into());
            ui.set_sub_reader_subtitle(format!("{} · {}", source_name, kind.label()).into());
            ui.set_sub_reader_status(status.into());
            ui.set_sub_reader_text(content_text.into());
            ui.set_sub_reader_is_media(true);
            ui.set_sub_reader_step(if kind == SubscriptionKind::Comic {
                1
            } else {
                25
            });
        }
        SubscriptionReaderState::Error(error) => {
            ui.set_sub_message(format!("打开内容失败：{error}").into());
        }
        SubscriptionReaderState::Idle | SubscriptionReaderState::Loading => {}
    }
}

/// 登记订阅页回调（XY-IMPL-020 + XY-PLAN-016 Phase 4）：源列表、动态分类/资源、详情与舞台。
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
            let ui = window.global::<crate::SubscriptionUi>();
            ui.set_sub_kind_index(0);
            ui.set_sub_kind_label("文章".into());
            ui.set_sub_message("".into());
            let wide = state.borrow().layout_class.code() >= 2;
            {
                let mut borrowed = state.borrow_mut();
                borrowed.routes.clear_to(Route::Shelf);
                borrowed.routes.push(Route::SubscriptionSources);
                borrowed.sub_has_articles = false;
                borrowed.sub_has_reader = false;
                borrowed.sub_source_filter = 0;
                borrowed.sub_active_category = "全部".to_string();
                borrowed.sub_grid_view = false;
                borrowed.sub_resource_limit = SUB_PAGE_SIZE;
                borrowed.sub_active_article_id = None;
                borrowed.sub_article_ids.clear();
                borrowed.sub_active_source_name.clear();
            }
            sync_route_projection(&state, &window);
            refresh_subscription_sources(&state, &window);
            let candidate = {
                let borrowed = state.borrow();
                match borrowed.host.subscription().sources_state() {
                    SubscriptionSourcesState::Ready(sources) => borrowed
                        .host
                        .subscription()
                        .active_source_id()
                        .and_then(|id| sources.iter().find(|source| source.id == id))
                        .or_else(|| sources.first())
                        .map(|source| (source.id.clone(), source.name.clone())),
                    _ => None,
                }
            };
            if let Some((source_id, source_name)) = candidate {
                {
                    let mut borrowed = state.borrow_mut();
                    borrowed.host.subscription_mut().load_articles(&source_id);
                    borrowed.sub_active_source_name = source_name;
                    // 宽屏直接展示右栏；窄屏保持源列表，点选源后进入路由 6。
                    borrowed.sub_has_articles = wide;
                    borrowed.sub_has_reader = false;
                }
                ui.set_sub_active_source(state.borrow().sub_active_source_name.clone().into());
                refresh_subscription_articles(&state, &window);
                refresh_subscription_sources(&state, &window);
            } else {
                refresh_subscription_articles(&state, &window);
            }
            sync_route_projection(&state, &window);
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
                            xy_reader_app::SubscriptionSourceWriteOutcome::Created => {
                                "订阅源已添加"
                            }
                            xy_reader_app::SubscriptionSourceWriteOutcome::Updated => {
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
            let ui = window.global::<crate::SubscriptionUi>();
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
                // 加载失败会写入 articles_state=Error，由资源列表状态展示。
                borrowed.host.subscription_mut().load_articles(&source_id);
                borrowed.sub_active_source_name = source_name.unwrap_or_else(|| source_id.clone());
                borrowed.sub_active_category = "全部".to_string();
                borrowed.sub_resource_limit = SUB_PAGE_SIZE;
                borrowed.sub_active_article_id = None;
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
            ui.set_sub_message("".into());
            ui.set_sub_active_source(state.borrow().sub_active_source_name.clone().into());
            refresh_subscription_articles(&state, &window);
            refresh_subscription_sources(&state, &window);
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
                    let active_is_refreshed = {
                        let borrowed = state.borrow();
                        borrowed
                            .host
                            .subscription()
                            .active_source_id()
                            .map(|id| id == refreshed_source.as_str())
                            .unwrap_or(false)
                    };
                    if active_is_refreshed {
                        let mut borrowed = state.borrow_mut();
                        borrowed
                            .host
                            .subscription_mut()
                            .load_articles(&refreshed_source);
                    }
                    refresh_subscription_articles(state, window);
                    refresh_subscription_sources(state, window);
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
            let current = state.borrow().routes.current();
            if current == Route::SubscriptionArticles {
                let mut borrowed = state.borrow_mut();
                borrowed.routes.back();
                borrowed.sub_has_articles = false;
                borrowed.sub_has_reader = false;
            }
            window.set_sub_message("".into());
            refresh_subscription_sources(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    // 旧路由 7 恢复兼容：保留原有按索引打开文章/媒体阅读器的回调。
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

    // Phase 4 新回调：源筛选/分类/视图/加载更多。
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_select_sub_source_filter(move |filter| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.sub_source_filter = if filter == 1 { 1 } else { 0 };
            }
            refresh_subscription_sources(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_select_sub_category(move |category| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.sub_active_category = category.to_string();
                borrowed.sub_resource_limit = SUB_PAGE_SIZE;
            }
            window.set_sub_message("".into());
            project_subscription_list(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_toggle_sub_view(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let grid_view = {
                let mut borrowed = state.borrow_mut();
                borrowed.sub_grid_view = !borrowed.sub_grid_view;
                borrowed.sub_grid_view
            };
            window
                .global::<crate::SubscriptionUi>()
                .set_sub_grid_view(grid_view);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_load_more_sub_resources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.sub_resource_limit =
                    borrowed.sub_resource_limit.saturating_add(SUB_PAGE_SIZE);
            }
            project_subscription_list(&state, &window);
        });
    }

    // Phase 4 新回调：资源详情与舞台路由。
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_open_subscription_resource(move |id| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.sub_active_article_id = Some(id.to_string());
                borrowed.sub_has_articles = true;
                borrowed.sub_has_reader = false;
                match borrowed.routes.current() {
                    Route::SubscriptionSources | Route::SubscriptionArticles => {
                        borrowed.routes.push(Route::SubscriptionResource);
                    }
                    _ => borrowed.routes.replace_all(vec![
                        Route::Shelf,
                        Route::SubscriptionSources,
                        Route::SubscriptionResource,
                    ]),
                }
            }
            window.set_sub_message("".into());
            apply_subscription_detail(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_close_subscription_resource(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if state.borrow().routes.current() == Route::SubscriptionResource {
                let mut borrowed = state.borrow_mut();
                borrowed.routes.back();
                if borrowed.layout_class.code() < 2
                    && borrowed.routes.current() == Route::SubscriptionSources
                    && borrowed.sub_has_articles
                {
                    borrowed.routes.push(Route::SubscriptionArticles);
                }
            }
            let active_source = state
                .borrow()
                .host
                .subscription()
                .active_source_id()
                .map(str::to_string);
            if let Some(source_id) = active_source {
                let mut borrowed = state.borrow_mut();
                borrowed.host.subscription_mut().load_articles(&source_id);
            }
            window.set_sub_message("".into());
            refresh_subscription_articles(&state, &window);
            refresh_subscription_sources(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_open_subscription_stage(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let Some(article_id) = state.borrow().sub_active_article_id.clone() else {
                window.set_sub_message("请先选择资源".into());
                return;
            };
            apply_subscription_detail(&state, &window);
            {
                let mut borrowed = state.borrow_mut();
                borrowed
                    .host
                    .subscription_mut()
                    .open_article(&article_id, &LayoutSpec::default());
                borrowed.sub_has_reader = false;
                if borrowed.routes.current() == Route::SubscriptionResource {
                    borrowed.routes.push(Route::SubscriptionStage);
                } else {
                    borrowed.routes.replace_all(vec![
                        Route::Shelf,
                        Route::SubscriptionSources,
                        Route::SubscriptionResource,
                        Route::SubscriptionStage,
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
        sub_ui(window).on_close_subscription_stage(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            if state.borrow().routes.current() == Route::SubscriptionStage {
                state.borrow_mut().routes.back();
            }
            let active_source = state
                .borrow()
                .host
                .subscription()
                .active_source_id()
                .map(str::to_string);
            if let Some(source_id) = active_source {
                let mut borrowed = state.borrow_mut();
                borrowed.host.subscription_mut().load_articles(&source_id);
            }
            window.set_sub_message("".into());
            refresh_subscription_articles(&state, &window);
            refresh_subscription_sources(&state, &window);
            apply_subscription_detail(&state, &window);
            sync_route_projection(&state, &window);
        });
    }

    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        sub_ui(window).on_retry_subscription_resources(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let active_source = state
                .borrow()
                .host
                .subscription()
                .active_source_id()
                .map(str::to_string);
            let Some(source_id) = active_source else {
                window.set_sub_message("请先选择订阅源".into());
                return;
            };
            {
                let mut borrowed = state.borrow_mut();
                borrowed.host.subscription_mut().load_articles(&source_id);
            }
            window.set_sub_message("".into());
            refresh_subscription_articles(&state, &window);
            refresh_subscription_sources(&state, &window);
        });
    }

    {
        let ui_weak = window.as_weak();
        sub_ui(window).on_sub_more_hint(move |which| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let which = which.trim();
            let label = if which.is_empty() { "订阅" } else { which };
            window.set_sub_message(format!("{}更多操作暂不可用", label).into());
        });
    }

    // 舞台进度/已读命令（沿用现有 Feature 入口，同时作用于文章分页与媒体进度）。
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
                    SubscriptionReaderState::ArticleReady(_) => {
                        let now = borrowed.host.now_ms();
                        borrowed
                            .host
                            .subscription_mut()
                            .save_article_progress_now(now)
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
