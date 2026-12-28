//! 启动期订阅演示种子（显式环境变量开关；生产默认不注入）。
use std::sync::Arc;

use xy_reader_app::{
    Clock, FeedArticleDraft, HostError, SubscriptionKind, SubscriptionSourceDraft,
};
use xy_reader_store::{ReaderSettingsStore, SqliteReaderStore, SubscriptionStore};

/// Phase 4 显式夹具：仅在 `XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO=1` 时写入多源/多分类/多类型订阅演示数据。
/// 生产默认不注入；写入后设置标记避免重复覆盖用户后续修改。
pub(super) fn seed_subscription_demo_if_enabled(
    store: &Arc<SqliteReaderStore>,
    clock: &Arc<dyn Clock>,
) -> Result<(), HostError> {
    if std::env::var("XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO")
        .ok()
        .as_deref()
        != Some("1")
    {
        return Ok(());
    }
    const SEEDED_KEY: &str = "bootstrap.subscription_demo_seeded";
    if store.get_setting(SEEDED_KEY)?.is_some() {
        return Ok(());
    }
    let now_ms = clock.now_ms();
    let draft = |key: &str,
                 title: &str,
                 summary: &str,
                 kind: SubscriptionKind,
                 group: &str,
                 index: i64,
                 content: &str| FeedArticleDraft {
        article_key: format!("fixture://subscription-demo/{key}"),
        link: format!("fixture://subscription-demo/{key}"),
        sort_key: format!("{:04}", 100 - index),
        title: title.to_string(),
        summary: summary.to_string(),
        content: Some(content.to_string()),
        content_key: None,
        content_type: kind,
        cover_url: None,
        media_url: None,
        pub_date: Some("12-26".to_string()),
        published_at: Some(now_ms - index * 3_600_000),
        group_name: Some(group.to_string()),
    };
    let paragraph = "清晨的城市还没有完全醒来，窗外的光沿着屋檐慢慢落下来。案头的书翻到昨夜停下的那一页，纸面带着一点温度，也带着一点安静。\n\n把一天的开头留给阅读，是很多读者一直保持的小习惯。先读一段文章，再听一段电台，或者看几页漫画，节奏不必很快，重要的是让注意力重新回到自己身上。\n\n这份演示内容用于验证订阅双栏、动态分类、列表/网格切换、资源详情与不同内容类型的舞台占位，不代表真实订阅源数据。";
    let main_url = "fixture://subscription-demo/morning";
    store.upsert_subscription_source(
        &SubscriptionSourceDraft {
            source_url: main_url.to_string(),
            name: "晨读电台".to_string(),
            kind: SubscriptionKind::Article,
            group_names: vec![
                "推荐".to_string(),
                "视频".to_string(),
                "漫画".to_string(),
                "播客".to_string(),
            ],
        },
        now_ms,
    )?;
    if let Some(source) = store.find_subscription_source_by_url(main_url)? {
        let drafts = vec![
            draft(
                "tea",
                "清晨的第一杯茶",
                "把阅读放在一天的开头，让纸页与茶香一起慢慢展开。",
                SubscriptionKind::Article,
                "推荐",
                0,
                paragraph,
            ),
            draft(
                "video-typeset",
                "十分钟看懂纸墨排版",
                "用一段短视频的思路拆解标题、正文与留白之间的关系。",
                SubscriptionKind::Video,
                "视频",
                1,
                "视频演示条目：真实媒体播放能力尚未接入，当前仅展示占位与进度。",
            ),
            draft(
                "podcast-night",
                "夜读电台：微风与灯火",
                "睡前二十分钟，听一段关于阅读与生活的轻声讲述。",
                SubscriptionKind::Audio,
                "播客",
                2,
                "音频演示条目：真实音频播放能力尚未接入，当前仅展示封面占位与进度。",
            ),
            draft(
                "comic-cat",
                "窗边的小猫 · 第 6 话",
                "小猫在午后跳上窗台，故事从一束斜照进来的阳光开始。",
                SubscriptionKind::Comic,
                "漫画",
                3,
                "漫画演示条目：真实页图尚未接入，当前仅展示分镜占位与页进度。",
            ),
            draft(
                "winter-notes",
                "冬日读书笔记",
                "记录这个冬天读过的三本旧书，以及书页里留下的批注。",
                SubscriptionKind::Article,
                "推荐",
                4,
                paragraph,
            ),
            draft(
                "city-walk",
                "城市漫步指南",
                "从旧书店出发，沿着河岸走到傍晚亮灯的街角。",
                SubscriptionKind::Article,
                "推荐",
                5,
                paragraph,
            ),
            draft(
                "video-mountain",
                "山间慢行纪录短片",
                "雾气散开之后的山路、溪流与屋檐，构成了周末的片刻。",
                SubscriptionKind::Video,
                "视频",
                6,
                "视频演示条目：真实媒体播放能力尚未接入，当前仅展示占位与进度。",
            ),
            draft(
                "podcast-focus",
                "播客：如何整理一天的思绪",
                "把纷乱的念头写下来，再慢慢分出轻重缓急。",
                SubscriptionKind::Audio,
                "播客",
                7,
                "音频演示条目：真实音频播放能力尚未接入，当前仅展示封面占位与进度。",
            ),
            draft(
                "photo-snow",
                "雪后屋檐摄影集",
                "落雪之后的屋檐与院墙，安静得像一页没有写字的纸。",
                SubscriptionKind::Image,
                "推荐",
                8,
                "图片演示条目：真实图片资源尚未接入，当前仅展示单页占位。",
            ),
        ];
        store.apply_subscription_refresh(&source.id, &drafts, now_ms)?;
        if let Some(read_article) = store
            .list_subscription_articles(&source.id)?
            .into_iter()
            .find(|article| article.article_key == "fixture://subscription-demo/tea")
        {
            store.save_subscription_article_progress(&read_article.id, 0, true, now_ms)?;
        }
    }

    let city_url = "fixture://subscription-demo/city";
    store.upsert_subscription_source(
        &SubscriptionSourceDraft {
            source_url: city_url.to_string(),
            name: "城市漫游".to_string(),
            kind: SubscriptionKind::Article,
            group_names: vec!["城市".to_string(), "阅读".to_string()],
        },
        now_ms,
    )?;
    if let Some(source) = store.find_subscription_source_by_url(city_url)? {
        let drafts = vec![
            draft(
                "bookstore",
                "巷口的老书店",
                "推开木门，旧书的气味与窗边的光一起迎上来。",
                SubscriptionKind::Article,
                "城市",
                0,
                paragraph,
            ),
            draft(
                "weekend-list",
                "周末散步清单",
                "三处适合慢慢走的小路，以及沿途可以停下来的地方。",
                SubscriptionKind::Article,
                "阅读",
                1,
                paragraph,
            ),
            draft(
                "street-light",
                "街角光影",
                "傍晚的街道被路灯分成明暗两半，行人从中间穿过。",
                SubscriptionKind::Image,
                "城市",
                2,
                "图片演示条目：真实图片资源尚未接入，当前仅展示单页占位。",
            ),
        ];
        store.apply_subscription_refresh(&source.id, &drafts, now_ms)?;
    }

    let failed_url = "fixture://subscription-demo/fail";
    store.upsert_subscription_source(
        &SubscriptionSourceDraft {
            source_url: failed_url.to_string(),
            name: "失效订阅".to_string(),
            kind: SubscriptionKind::Article,
            group_names: vec!["旧刊".to_string()],
        },
        now_ms,
    )?;
    if let Some(source) = store.find_subscription_source_by_url(failed_url)? {
        store.record_subscription_refresh_failure(
            &source.id,
            "模拟拉取失败：源站暂时无法连接",
            now_ms,
        )?;
    }
    store.set_setting(SEEDED_KEY, "true", now_ms)?;
    Ok(())
}
