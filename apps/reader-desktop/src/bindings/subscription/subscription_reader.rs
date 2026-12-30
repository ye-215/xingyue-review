//! 订阅阅读页投影与后台打开任务（CHAIN-01）：从 subscription.rs 拆出以控制存量文件行数。

use super::subscription_images;
use super::{article_time_text, kind_stage_label, sub_ui};
use crate::async_tasks::RequestGenerations;
use crate::*;
use xy_reader_app::ReadingError;

pub(crate) fn apply_subscription_reader(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let reader_snapshot = state.borrow().host.subscription().reader_state().clone();
    let ui = sub_ui(window);
    match reader_snapshot {
        SubscriptionReaderState::ArticleReady(view) => {
            let span = view.layout.page_span(view.page);
            let (page_start, page_end, text) = match span {
                Some(span) => {
                    let chars: Vec<char> = view.content_text.chars().collect();
                    let start = span.start_offset.max(0) as usize;
                    let end = (span.end_offset.max(0) as usize).min(chars.len());
                    let page_text = chars
                        .get(start..end)
                        .map(|slice| slice.iter().collect::<String>())
                        .unwrap_or_default();
                    (start.min(end), end, page_text)
                }
                None => (0, 0, String::new()),
            };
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
            ui.set_sub_reader_text(text.clone().into());
            let blocks = {
                let borrowed = state.borrow();
                subscription_images::build_stage_blocks(
                    &borrowed.sub_images,
                    &text,
                    page_start,
                    page_end,
                    &view.content_images,
                )
            };
            ui.set_sub_reader_blocks(blocks);
            ui.set_sub_reader_is_media(false);
            ui.set_sub_reader_step(1);
            ui.set_sub_message("".into());
            subscription_images::ensure_subscription_images(state, window);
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
            ui.set_sub_reader_blocks(subscription_images::empty_blocks());
            ui.set_sub_reader_is_media(true);
            ui.set_sub_reader_step(if kind == SubscriptionKind::Comic {
                1
            } else {
                25
            });
            ui.set_sub_message("".into());
        }
        SubscriptionReaderState::Error(error) => {
            // 抓取/抽取失败不展示假正文：清空正文并给出明确的原文提示。
            ui.set_sub_reader_text("".into());
            ui.set_sub_reader_blocks(subscription_images::empty_blocks());
            ui.set_sub_reader_status("".into());
            ui.set_sub_message(error.into());
        }
        SubscriptionReaderState::Loading => {
            ui.set_sub_reader_text("".into());
            ui.set_sub_reader_blocks(subscription_images::empty_blocks());
            ui.set_sub_reader_status("加载正文中…".into());
        }
        SubscriptionReaderState::Idle => {}
    }
}

/// 后台打开订阅文章：网络抓正文/排版不阻塞 UI 线程，完成后按代次回填。
pub(super) fn begin_open_subscription_article(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    article_id: String,
) {
    subscription_images::reset_subscription_images(state, window);
    let (task, token) = {
        let mut borrowed = state.borrow_mut();
        let token = RequestGenerations::next(&mut borrowed.generations.subscription_open);
        let task = borrowed
            .host
            .subscription_mut()
            .prepare_open_article(&article_id, &LayoutSpec::default());
        (task, token)
    };
    window.set_sub_message("正在加载正文…".into());
    let source_label = {
        let borrowed = state.borrow();
        let name = borrowed.sub_active_source_name.trim();
        if name.is_empty() {
            "订阅正文".to_string()
        } else {
            name.to_string()
        }
    };
    let spawned = state.borrow().tasks.spawn(
        move || {
            let started = std::time::Instant::now();
            let result = task.run();
            (result, started.elapsed().as_millis() as u64)
        },
        move |(result, elapsed_ms), state, window| {
            {
                let mut borrowed = state.borrow_mut();
                if borrowed.generations.subscription_open != token {
                    return;
                }
                if let Err(error) = &result {
                    borrowed.record_reading_error("订阅正文", &source_label, error, elapsed_ms);
                }
                borrowed
                    .host
                    .subscription_mut()
                    .apply_open_article_result(result);
            }
            apply_subscription_reader(state, window);
        },
    );
    if !spawned {
        state
            .borrow_mut()
            .host
            .subscription_mut()
            .apply_open_article_result(Err(ReadingError::ContentUnavailable(
                "打开订阅内容失败，请稍后重试".into(),
            )));
        apply_subscription_reader(state, window);
    }
}
