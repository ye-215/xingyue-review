mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_store::SubscriptionStore;

#[test]
fn d_path_subscription_add_refresh_read_preserves_user_state_across_restart() {
    use xy_reader_app::{
        FeedArticleDraft, LayoutSpec, SubscriptionKind, SubscriptionSourceDraft,
        SubscriptionSourceWriteOutcome,
    };
    use xy_reader_app::{
        SubscriptionArticlesState, SubscriptionReaderState, SubscriptionSourcesState,
    };

    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "test-device").unwrap();

    let draft = SubscriptionSourceDraft {
        source_url: "fixture://feed/rss.xml".into(),
        name: "示例订阅".into(),
        kind: SubscriptionKind::Article,
        group_names: vec!["资讯".into(), "资讯".into(), " 技术 ".into()],
    };
    assert_eq!(
        host.subscription_mut().add_source(&draft, 1_000).unwrap(),
        SubscriptionSourceWriteOutcome::Created
    );
    let sources = match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items.clone(),
        other => panic!("expected sources, got {other:?}"),
    };
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].group_names, vec!["资讯", "技术"]);
    let source_id = sources[0].id.clone();

    // 同 URL 幂等更新，不产生第二条源。
    let updated = SubscriptionSourceDraft {
        name: "示例订阅改名".into(),
        ..draft.clone()
    };
    assert_eq!(
        host.subscription_mut().add_source(&updated, 1_100).unwrap(),
        SubscriptionSourceWriteOutcome::Updated
    );
    let sources = match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items.clone(),
        other => panic!("expected sources, got {other:?}"),
    };
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].name, "示例订阅改名");

    // 第一次刷新：3 条全部新增。
    let first_refresh = host
        .subscription_mut()
        .refresh_source(&source_id, 2_000)
        .unwrap();
    assert_eq!(first_refresh.fetched_count, 3);
    assert_eq!(first_refresh.inserted_count, 3);
    assert_eq!(first_refresh.updated_count, 0);

    let articles = match host.subscription_mut().load_articles(&source_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected articles, got {other:?}"),
    };
    assert_eq!(articles.len(), 3);
    // 按 published_at 倒序，最新条目在前。
    assert_eq!(articles[0].title, "星阅周刊 · 第 3 篇");
    let first_article = articles
        .iter()
        .find(|article| article.title == "星阅周刊 · 第 1 篇")
        .unwrap()
        .clone();

    // 打开文章并翻到最后一页：保存字符偏移并标记已读。
    let article_id = first_article.id.clone();
    let spec = LayoutSpec::default();
    let view = match host.subscription_mut().open_article(&article_id, &spec) {
        SubscriptionReaderState::ArticleReady(view) => view.clone(),
        other => panic!("expected article ready, got {other:?}"),
    };
    assert!(view.content_text.contains("示例文章正文"));
    assert!(view.layout.page_count() >= 2);
    let mut pages_moved = 0usize;
    while host
        .subscription_mut()
        .next_article_page(2_100 + pages_moved as i64)
    {
        pages_moved += 1;
    }
    assert!(pages_moved >= 1);
    let saved = host
        .store()
        .get_subscription_article(&article_id)
        .unwrap()
        .unwrap();
    assert!(saved.is_read);
    assert!(saved.read_progress > 0);
    let saved_progress = saved.read_progress;

    // 第二次刷新：Upsert 3 条 + 新增第 4 条；已读与进度不被覆盖。
    let second_refresh = host
        .subscription_mut()
        .refresh_source(&source_id, 3_000)
        .unwrap();
    assert_eq!(second_refresh.fetched_count, 4);
    assert_eq!(second_refresh.updated_count, 3);
    assert_eq!(second_refresh.inserted_count, 1);
    let articles = match host.subscription_mut().load_articles(&source_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected articles, got {other:?}"),
    };
    assert_eq!(articles.len(), 4);
    let after_refresh = articles
        .iter()
        .find(|article| article.id == article_id)
        .unwrap();
    assert!(after_refresh.is_read);
    assert_eq!(after_refresh.read_progress, saved_progress);

    // 失败刷新：保留上次有效条目与已读/进度，只写失败状态。
    let fail_source_id = {
        let fail_draft = SubscriptionSourceDraft {
            source_url: "fixture://feed/fail.xml".into(),
            name: "失败源".into(),
            kind: SubscriptionKind::Article,
            group_names: vec![],
        };
        host.subscription_mut()
            .add_source(&fail_draft, 3_100)
            .unwrap();
        match host.subscription().sources_state() {
            SubscriptionSourcesState::Ready(items) => items
                .iter()
                .find(|item| item.source_url == "fixture://feed/fail.xml")
                .unwrap()
                .id
                .clone(),
            other => panic!("expected sources, got {other:?}"),
        }
    };
    let before_fail = host
        .store()
        .apply_subscription_refresh(
            &fail_source_id,
            &[FeedArticleDraft {
                article_key: "fail#1".into(),
                link: "fixture://feed/fail/1".into(),
                sort_key: "0001".into(),
                title: "上次有效条目".into(),
                summary: "失败刷新前已保存".into(),
                content: None,
                content_key: None,
                content_type: SubscriptionKind::Article,
                cover_url: None,
                media_url: None,
                pub_date: None,
                published_at: Some(1),
                group_name: None,
            }],
            3_200,
        )
        .unwrap();
    assert_eq!(before_fail.inserted_count, 1);
    assert!(host
        .subscription_mut()
        .refresh_source(&fail_source_id, 3_300)
        .is_err());
    let kept = match host.subscription_mut().load_articles(&fail_source_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected kept articles, got {other:?}"),
    };
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].title, "上次有效条目");
    let failed_source = host
        .store()
        .get_subscription_source(&fail_source_id)
        .unwrap()
        .unwrap();
    assert_eq!(failed_source.last_update_status.as_deref(), Some("error"));
    assert!(failed_source.last_update_error.is_some());

    // 媒体类订阅：音频条目保存 0–100 进度，已读状态与进度持久化。
    let audio_draft = SubscriptionSourceDraft {
        source_url: "fixture://feed/audio/feed.xml".into(),
        name: "音频订阅".into(),
        kind: SubscriptionKind::Audio,
        group_names: vec![],
    };
    host.subscription_mut()
        .add_source(&audio_draft, 4_000)
        .unwrap();
    let audio_source_id = match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items
            .iter()
            .find(|item| item.source_url == "fixture://feed/audio/feed.xml")
            .unwrap()
            .id
            .clone(),
        other => panic!("expected sources, got {other:?}"),
    };
    let audio_refresh = host
        .subscription_mut()
        .refresh_source(&audio_source_id, 4_100)
        .unwrap();
    assert_eq!(audio_refresh.inserted_count, 2);
    let audio_articles = match host.subscription_mut().load_articles(&audio_source_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected audio articles, got {other:?}"),
    };
    assert_eq!(audio_articles[0].content_type, SubscriptionKind::Audio);
    let audio_id = audio_articles[0].id.clone();
    assert!(matches!(
        host.subscription_mut().open_article(&audio_id, &spec),
        SubscriptionReaderState::MediaReady { article, .. } if article.media_url.is_some()
    ));
    assert!(host
        .subscription_mut()
        .save_media_progress(50, false, 4_200));
    assert!(host
        .subscription_mut()
        .save_media_progress(100, true, 4_300));

    // 漫画类订阅：按页进度保存，最后一次翻页后标记已读。
    let comic_draft = SubscriptionSourceDraft {
        source_url: "fixture://feed/comic/feed.xml".into(),
        name: "漫画订阅".into(),
        kind: SubscriptionKind::Comic,
        group_names: vec![],
    };
    host.subscription_mut()
        .add_source(&comic_draft, 4_400)
        .unwrap();
    let comic_source_id = match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items
            .iter()
            .find(|item| item.source_url == "fixture://feed/comic/feed.xml")
            .unwrap()
            .id
            .clone(),
        other => panic!("expected sources, got {other:?}"),
    };
    host.subscription_mut()
        .refresh_source(&comic_source_id, 4_500)
        .unwrap();
    let comic_articles = match host.subscription_mut().load_articles(&comic_source_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected comic articles, got {other:?}"),
    };
    assert_eq!(comic_articles[0].content_type, SubscriptionKind::Comic);
    assert!(comic_articles[0].cover_url.is_some());
    let comic_id = comic_articles[0].id.clone();
    assert!(matches!(
        host.subscription_mut().open_article(&comic_id, &spec),
        SubscriptionReaderState::MediaReady { article, .. } if article.content_type == SubscriptionKind::Comic
    ));
    assert!(host.subscription_mut().save_media_progress(1, false, 4_600));
    assert!(host.subscription_mut().save_media_progress(4, true, 4_700));

    // 重启：源、条目、已读与进度均保留。
    drop(host);
    let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source, "test-device").unwrap();
    let sources = match host.subscription_mut().load_sources() {
        SubscriptionSourcesState::Ready(items) => items.clone(),
        other => panic!("expected sources, got {other:?}"),
    };
    assert_eq!(sources.len(), 4);
    let reloaded_article = host
        .store()
        .get_subscription_article(&article_id)
        .unwrap()
        .unwrap();
    assert!(reloaded_article.is_read);
    assert_eq!(reloaded_article.read_progress, saved_progress);
    let reloaded_audio = host
        .store()
        .get_subscription_article(&audio_id)
        .unwrap()
        .unwrap();
    assert!(reloaded_audio.is_read);
    assert_eq!(reloaded_audio.read_progress, 100);
    assert!(matches!(
        host.subscription_mut().open_article(&audio_id, &spec),
        SubscriptionReaderState::MediaReady {
            progress: 100,
            is_read: true,
            ..
        }
    ));
}

#[test]
fn article_mark_read_and_save_keep_read_progress_non_regressing() {
    use xy_reader_app::{
        LayoutSpec, SubscriptionArticlesState, SubscriptionKind, SubscriptionReaderState,
        SubscriptionSourceDraft, SubscriptionSourcesState,
    };

    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open(
        &dir.path().join("reader.db"),
        &dir.path().join("cache"),
        source,
        "test-device",
    )
    .unwrap();
    let draft = SubscriptionSourceDraft {
        source_url: "fixture://feed/rss.xml".into(),
        name: "示例订阅".into(),
        kind: SubscriptionKind::Article,
        group_names: vec![],
    };
    host.subscription_mut().add_source(&draft, 1_000).unwrap();
    let source_id = match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items[0].id.clone(),
        other => panic!("expected sources, got {other:?}"),
    };
    host.subscription_mut()
        .refresh_source(&source_id, 2_000)
        .unwrap();
    let articles = match host.subscription_mut().load_articles(&source_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected articles, got {other:?}"),
    };
    let spec = LayoutSpec::default();

    // 未读文章翻到末页自动已读，记录末页阅读进度。
    let first_id = articles[0].id.clone();
    let view = match host.subscription_mut().open_article(&first_id, &spec) {
        SubscriptionReaderState::ArticleReady(view) => view.clone(),
        other => panic!("expected article ready, got {other:?}"),
    };
    assert!(view.layout.page_count() >= 2);
    while host.subscription_mut().next_article_page(3_000) {}
    let saved = host
        .store()
        .get_subscription_article(&first_id)
        .unwrap()
        .unwrap();
    assert!(saved.is_read);
    let read_progress = saved.read_progress;
    assert!(read_progress > 0);

    // GAP-073：已读文章回上一页再保存，不得把进度覆盖回更低 offset。
    assert!(host.subscription_mut().prev_article_page(3_100));
    let before = host
        .store()
        .get_subscription_article(&first_id)
        .unwrap()
        .unwrap();
    assert_eq!(before.read_progress, read_progress);
    assert!(host.subscription_mut().save_article_progress_now(3_200));
    let after = host
        .store()
        .get_subscription_article(&first_id)
        .unwrap()
        .unwrap();
    assert!(after.is_read);
    assert_eq!(after.read_progress, read_progress);

    // GAP-013：未读文章通过显式「标记已读」写 is_read=true，并保留当前 offset。
    let second_id = articles[1].id.clone();
    let view = match host.subscription_mut().open_article(&second_id, &spec) {
        SubscriptionReaderState::ArticleReady(view) => view.clone(),
        other => panic!("expected article ready, got {other:?}"),
    };
    let offset = view.offset;
    assert!(!view.article.is_read);
    assert!(host.subscription_mut().mark_article_read_now(3_300));
    let marked = host
        .store()
        .get_subscription_article(&second_id)
        .unwrap()
        .unwrap();
    assert!(marked.is_read);
    assert_eq!(marked.read_progress, offset);
    match host.subscription().reader_state() {
        SubscriptionReaderState::ArticleReady(view) => {
            assert!(view.article.is_read);
            assert_eq!(view.article.read_progress, offset);
        }
        other => panic!("expected article ready, got {other:?}"),
    }
}
