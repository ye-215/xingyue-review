mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ExploreStatus;
use xy_reader_app::{
    BookSource, BookSourceDraft, BookSourceEdit, BookSourceType, ExploreSourceEdit, ReadingError,
    SOURCE_PIN_BASE,
};
use xy_reader_app::{HostFixtureOptions, ReaderSliceHost};
use xy_reader_store::{ExploreCacheStore, ReaderSettingsStore, SourceStore};

fn draft(
    name: &str,
    explore_url: &str,
    is_enabled: bool,
    is_explore_enabled: bool,
    groups: &[&str],
) -> BookSourceDraft {
    BookSourceDraft {
        source_url: format!("https://{name}.test"),
        name: name.into(),
        source_type: BookSourceType::Text,
        is_enabled,
        is_explore_enabled,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: 100,
        book_url_pattern: String::new(),
        explore_url: explore_url.into(),
        search_url: String::new(),
        rule_search_json: None,
        rule_explore_json: None,
        rule_book_info_json: None,
        rule_toc_json: None,
        rule_content_json: None,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: "初始备注".into(),
        variable_comment: String::new(),
        group_names: groups.iter().map(|group| group.to_string()).collect(),
    }
}

fn add_source(host: &ReaderSliceHost, draft: BookSourceDraft) -> BookSource {
    host.store().upsert_book_source_draft(&draft, 100).unwrap();
    host.store()
        .list_book_sources()
        .unwrap()
        .into_iter()
        .find(|source| source.name == draft.name)
        .unwrap()
}

fn open_empty(seed: bool) -> (tempfile::TempDir, ReaderSliceHost) {
    let dir = tempdir().unwrap();
    let host = ReaderSliceHost::open_in_memory_with_fixture_options(
        dir.path().join("cache"),
        Arc::new(FixtureSource::new()),
        "explore-device",
        HostFixtureOptions {
            seed_sample_source: seed,
        },
    )
    .unwrap();
    (dir, host)
}

#[test]
fn explore_empty_by_default_and_fixture_seed_is_paging_ready() {
    let (_dir, mut host) = open_empty(false);
    let state = host.explore_mut().load();
    assert!(state.entries.is_empty());
    assert_eq!(state.entries_status, ExploreStatus::Empty);
    assert!(state.error.is_none());

    let (_dir, mut seeded) = open_empty(true);
    let state = seeded.explore_mut().load();
    assert_eq!(state.entries.len(), 1);
    let entry = state.entries[0].clone();
    assert_eq!(entry.name, "星阅示例源");
    assert_eq!(entry.explore_url, "fixture://xingyue");
    assert_eq!(entry.group_names, vec!["示例"]);
    assert!(entry.is_enabled && entry.is_explore_enabled);
    assert_eq!(
        seeded.explore().group_options(),
        vec!["全部".to_string(), "示例".to_string()]
    );

    let state = seeded.explore_mut().select_source(&entry.source_id);
    assert_eq!(
        state.selected_source_id.as_deref(),
        Some(entry.source_id.as_str())
    );
    let categories = state.categories_by_source.get(&entry.source_id).unwrap();
    assert_eq!(categories.len(), 3);
    let category_key = categories[0].category_key.clone();

    let state = seeded
        .explore_mut()
        .select_category(&entry.source_id, &category_key, false);
    let books = state
        .books_by_category
        .get(&format!("{}::{category_key}", entry.source_id))
        .unwrap();
    // WIN-017：发现书单每页 20 本，夹具分类只有 3 本，首屏一次取完。
    assert_eq!(books.items.len(), 3);
    assert!(!books.has_more);
    assert_eq!(books.loaded_page, 1);

    let state = seeded.explore_mut().load_more_books();
    let books = state
        .books_by_category
        .get(&format!("{}::{category_key}", entry.source_id))
        .unwrap();
    assert_eq!(books.items.len(), 3);
    assert!(!books.has_more);
    assert_eq!(books.loaded_page, 1);
    let sources = seeded.store().list_book_sources().unwrap();
    let source = &sources[0];
    let cache_key = format!(
        "explore:categories:{}:{}:{}",
        source.id,
        source.updated_at,
        source.explore_url.trim().len()
    );
    let cached = seeded
        .store()
        .get_explore_cache(&cache_key)
        .unwrap()
        .unwrap();
    assert!(cached.expires_at > cached.created_at);
}

#[test]
fn fixture_seed_is_written_once_across_restarts() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("slice.sqlite");
    let cache = dir.path().join("cache");
    let options = HostFixtureOptions {
        seed_sample_source: true,
    };
    {
        let mut host = ReaderSliceHost::open_with_viewport_and_fixture_options(
            &db,
            &cache,
            Arc::new(FixtureSource::new()),
            "explore-device",
            1280.0,
            800.0,
            options,
        )
        .unwrap();
        assert_eq!(host.explore_mut().load().entries.len(), 1);
    }
    {
        let mut host = ReaderSliceHost::open_with_viewport_and_fixture_options(
            &db,
            &cache,
            Arc::new(FixtureSource::new()),
            "explore-device",
            1280.0,
            800.0,
            options,
        )
        .unwrap();
        let state = host.explore_mut().load();
        assert_eq!(state.entries.len(), 1);
        assert_eq!(state.entries[0].name, "星阅示例源");
    }
}

#[test]
fn fixture_seed_marker_prevents_reseed_when_source_list_is_empty() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("slice.sqlite");
    let cache = dir.path().join("cache");
    {
        let host = ReaderSliceHost::open_with_viewport_and_fixture_options(
            &db,
            &cache,
            Arc::new(FixtureSource::new()),
            "explore-device",
            1280.0,
            800.0,
            HostFixtureOptions::default(),
        )
        .unwrap();
        // 模拟用户删除示例源后的库状态：无书源但一次性 seed 标记仍在。
        host.store()
            .set_setting("bootstrap.sample_source_seeded", "true", 1)
            .unwrap();
    }
    let mut host = ReaderSliceHost::open_with_viewport_and_fixture_options(
        &db,
        &cache,
        Arc::new(FixtureSource::new()),
        "explore-device",
        1280.0,
        800.0,
        HostFixtureOptions {
            seed_sample_source: true,
        },
    )
    .unwrap();
    let state = host.explore_mut().load();
    assert!(state.entries.is_empty());
    assert_eq!(state.entries_status, ExploreStatus::Empty);
}

#[test]
fn explore_lists_only_enabled_sources_filters_groups_and_pins() {
    let (_dir, mut host) = open_empty(false);
    let alpha = add_source(&host, draft("甲源", "fixture://a", true, true, &["玄幻"]));
    let beta = add_source(&host, draft("乙源", "fixture://b", true, true, &["都市"]));
    let _plain = add_source(
        &host,
        draft("非发现", "fixture://c", true, false, &["玄幻"]),
    );
    let _disabled = add_source(
        &host,
        draft("禁用源", "fixture://d", false, true, &["玄幻"]),
    );

    let state = host.explore_mut().load();
    let ids: Vec<&str> = state
        .entries
        .iter()
        .map(|entry| entry.source_id.as_str())
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&alpha.id.as_str()));
    assert!(ids.contains(&beta.id.as_str()));
    assert_eq!(
        host.explore().group_options(),
        vec!["全部".to_string(), "玄幻".to_string(), "都市".to_string()]
    );

    let state = host.explore_mut().set_group_filter(Some("玄幻".into()));
    assert_eq!(state.entries.len(), 2);
    assert_eq!(host.explore().visible_entries().len(), 1);
    assert_eq!(host.explore().visible_entries()[0].source_id, alpha.id);
    host.explore_mut().set_group_filter(None);

    let before = host.store().get_book_source(&beta.id).unwrap().unwrap();
    host.explore_mut().set_pinned(&beta.id, true).unwrap();
    let state = host.explore().state();
    assert_eq!(state.entries[0].source_id, beta.id);
    assert!(state.entries[0].is_pinned);
    let after = host.store().get_book_source(&beta.id).unwrap().unwrap();
    assert_eq!(after.manual_order, SOURCE_PIN_BASE - 1);
    assert_eq!(after.updated_at, before.updated_at);

    host.explore_mut().set_pinned(&beta.id, false).unwrap();
    let after_unpin = host.store().get_book_source(&beta.id).unwrap().unwrap();
    assert_eq!(after_unpin.manual_order, 0);
    assert_eq!(after_unpin.updated_at, before.updated_at);
    assert!(!host.explore().state().entries[0].is_pinned);

    let error = host.explore_mut().set_pinned("missing", true).unwrap_err();
    assert!(matches!(error, ReadingError::InvalidInput(_)));
    assert!(host.explore().state().error.is_some());
}

#[test]
fn update_explore_source_keeps_url_and_enabled_and_reloads_entries() {
    let (_dir, mut host) = open_empty(false);
    let source = add_source(&host, draft("旧名", "fixture://a", true, true, &["旧组"]));
    host.explore_mut().load();
    let before = host.store().get_book_source(&source.id).unwrap().unwrap();

    let edit = ExploreSourceEdit {
        source_id: source.id.clone(),
        name: "新名".into(),
        comment: "新备注".into(),
        group_names: vec!["新组".into()],
        is_explore_enabled: true,
    };
    host.explore_mut().update_source(&edit, 500).unwrap();
    let after = host.store().get_book_source(&source.id).unwrap().unwrap();
    assert_eq!(after.name, "新名");
    assert_eq!(after.comment, "新备注");
    assert_eq!(after.source_url, before.source_url);
    assert_eq!(after.is_enabled, before.is_enabled);
    assert!(after.is_explore_enabled);
    assert_eq!(
        host.explore().state().entries[0].group_names,
        vec!["新组".to_string()]
    );
    assert_eq!(
        host.store()
            .list_book_source_group_names(&source.id)
            .unwrap(),
        vec!["新组".to_string()]
    );

    let disable = ExploreSourceEdit {
        is_explore_enabled: false,
        ..edit.clone()
    };
    host.explore_mut().update_source(&disable, 600).unwrap();
    assert!(host.explore().state().entries.is_empty());
    let after_disable = host.store().get_book_source(&source.id).unwrap().unwrap();
    assert_eq!(after_disable.source_url, before.source_url);
    assert_eq!(after_disable.is_enabled, before.is_enabled);
    assert!(!after_disable.is_explore_enabled);

    let missing = ExploreSourceEdit {
        source_id: "missing".into(),
        ..edit
    };
    assert!(matches!(
        host.explore_mut().update_source(&missing, 700),
        Err(ReadingError::InvalidInput(_))
    ));
}

#[test]
fn explore_error_paths_preserve_existing_data() {
    let (_dir, mut host) = open_empty(false);
    let bad = add_source(&host, draft("空入口", "", true, true, &["测试"]));
    let http = add_source(
        &host,
        draft("网络源", "https://example.test", true, true, &["测试"]),
    );
    let good = add_source(&host, draft("夹具源", "fixture://x", true, true, &["测试"]));
    host.explore_mut().load();

    // WIN-017：没有 exploreUrl 的源不再进入发现列表。
    let state = host.explore_mut().load();
    assert_eq!(state.entries.len(), 2);
    assert!(state.entries.iter().all(|entry| entry.source_id != bad.id));
    assert!(host
        .explore_mut()
        .select_source(&bad.id)
        .categories_status_by_source
        .get(&bad.id)
        .is_none());

    let state = host.explore_mut().select_source(&http.id);
    let error = state.error.clone().unwrap();
    assert!(error.contains("尚未接入"), "{error}");

    let state = host.explore_mut().select_source(&good.id);
    assert_eq!(
        state.categories_status_by_source.get(&good.id),
        Some(&ExploreStatus::Ready)
    );
    let state = host
        .explore_mut()
        .select_category(&good.id, "missing", false);
    assert_eq!(state.books_status, ExploreStatus::Error);
    assert!(state.error.as_deref().unwrap().contains("分类不存在"));

    let state = host.explore_mut().select_category(&good.id, "hot", false);
    assert_eq!(host.explore().selected_books().unwrap().items.len(), 3);
    let _ = state;

    // 源被禁用后刷新书单失败：保留已有书单，标记 stale 与错误。
    let edit = BookSourceEdit {
        source_id: good.id.clone(),
        name: good.name.clone(),
        source_url: good.source_url.clone(),
        comment: good.comment.clone(),
        is_enabled: false,
        is_explore_enabled: true,
        group_names: vec!["测试".into()],
    };
    host.store().update_book_source(&edit, 800).unwrap();
    let state = host.explore_mut().refresh_books();
    assert_eq!(
        host.explore()
            .selected_books()
            .map(|books| books.items.len()),
        Some(3)
    );
    assert!(state.stale);
    assert_eq!(state.books_status, ExploreStatus::Ready);
    assert!(state.error.as_deref().unwrap().contains("未启用"));

    let state = host.explore_mut().refresh_source(&good.id);
    assert_eq!(
        state.categories_by_source.get(&good.id).map(Vec::len),
        Some(3)
    );
    assert!(state.stale);
    assert_eq!(
        state.categories_status_by_source.get(&good.id),
        Some(&ExploreStatus::Ready)
    );
}
