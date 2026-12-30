mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_store::SubscriptionStore;

#[test]
fn subscription_refresh_backfills_default_source_name_from_feed_title_without_overwriting_custom_name(
) {
    use xy_reader_app::{SubscriptionKind, SubscriptionSourceDraft, SubscriptionSourcesState};

    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source, "test-device").unwrap();

    let default_name_draft = SubscriptionSourceDraft {
        source_url: "fixture://feed/default-name.xml".into(),
        name: "   ".into(),
        kind: SubscriptionKind::Article,
        group_names: vec![],
    };
    host.subscription_mut()
        .add_source(&default_name_draft, 1_000)
        .unwrap();
    let custom_name_draft = SubscriptionSourceDraft {
        source_url: "fixture://feed/custom-name.xml".into(),
        name: "我的自定义订阅".into(),
        kind: SubscriptionKind::Article,
        group_names: vec![],
    };
    host.subscription_mut()
        .add_source(&custom_name_draft, 1_100)
        .unwrap();
    let sources = match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items.clone(),
        other => panic!("expected sources, got {other:?}"),
    };
    let default_source = sources
        .iter()
        .find(|item| item.source_url == "fixture://feed/default-name.xml")
        .unwrap();
    assert_eq!(default_source.name, "fixture://feed/default-name.xml");
    let default_id = default_source.id.clone();
    let custom_id = sources
        .iter()
        .find(|item| item.source_url == "fixture://feed/custom-name.xml")
        .unwrap()
        .id
        .clone();

    host.subscription_mut()
        .refresh_source(&default_id, 2_000)
        .unwrap();
    host.subscription_mut()
        .refresh_source(&custom_id, 2_100)
        .unwrap();
    let default_after = host
        .store()
        .get_subscription_source(&default_id)
        .unwrap()
        .unwrap();
    assert_eq!(default_after.name, "星阅夹具订阅");
    let custom_after = host
        .store()
        .get_subscription_source(&custom_id)
        .unwrap()
        .unwrap();
    assert_eq!(custom_after.name, "我的自定义订阅");
}
