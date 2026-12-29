mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::{CacheSettings, ReaderSliceHost};
use xy_reader_store::{ReaderSettingsStore, CACHE_SETTINGS_KEY};

#[test]
fn cache_settings_defaults_persist_across_restart_and_reject_invalid() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());

    {
        let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "r-a").unwrap();
        assert_eq!(*host.cache_settings().settings(), CacheSettings::default());
        host.cache_settings_mut().set_auto_enabled(false).unwrap();
        host.cache_settings_mut().set_wifi_only(true).unwrap();
        host.cache_settings_mut().set_prefetch_next(5).unwrap();
        host.cache_settings_mut().set_prefetch_prev(0).unwrap();
        host.cache_settings_mut().set_threshold_percent(85).unwrap();
        host.cache_settings_mut().set_quota_mib(1024).unwrap();
        assert!(host.cache_settings().error().is_none());
        let raw = host
            .store()
            .get_setting(CACHE_SETTINGS_KEY)
            .unwrap()
            .unwrap();
        assert!(raw.contains("\"quota_mib\":1024"));
    }

    let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source, "r-b").unwrap();
    let loaded = host.cache_settings().settings().clone();
    assert_eq!(
        loaded,
        CacheSettings {
            auto_enabled: false,
            wifi_only: true,
            prefetch_next: 5,
            prefetch_prev: 0,
            threshold_percent: 85,
            quota_mib: 1024,
            ..CacheSettings::default()
        }
    );

    // 非法值拒绝写入并保留上次成功值，不静默夹取。
    assert!(host.cache_settings_mut().set_quota_mib(100).is_err());
    assert!(host.cache_settings_mut().set_prefetch_next(6).is_err());
    assert!(host.cache_settings_mut().set_threshold_percent(20).is_err());
    assert!(host.cache_settings_mut().set_quota_mib(-1).is_err());
    assert_eq!(*host.cache_settings().settings(), loaded);
    assert!(host.cache_settings().error().is_some());
}
