mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_app::*;

#[test]
fn book_source_import_update_and_preserve_user_state() {
    use xy_reader_app::BookSourceEdit;

    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "source-device")
            .unwrap();

    let json = r#"[
        {
            "bookSourceName": "源一",
            "bookSourceUrl": "https://a.test",
            "bookSourceGroup": "玄幻, 精品",
            "enabled": true,
            "enabledExplore": false,
            "bookSourceType": 0,
            "bookSourceComment": "初始备注",
            "ruleSearch": {"bookList": "//a"},
            "ruleContent": "//div"
        },
        {
            "bookSourceName": "源二",
            "bookSourceUrl": "https://b.test",
            "bookSourceGroup": "有声",
            "bookSourceType": 1,
            "ruleToc": "//li"
        }
    ]"#;
    let summary = host.sources_mut().import_json(json, 100).unwrap();
    assert_eq!(summary.imported_count, 2);
    assert_eq!(summary.updated_count, 0);
    assert_eq!(summary.failed_count, 0);
    assert_eq!(host.sources().items().len(), 2);

    let first = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.source_url == "https://a.test")
        .unwrap()
        .clone();
    assert_eq!(first.group_names, vec!["玄幻", "精品"]);
    assert!(first.source.is_enabled);
    assert!(!first.source.is_explore_enabled);
    assert_eq!(
        first.source.source_type,
        xy_reader_app::BookSourceType::Text
    );

    let edit = BookSourceEdit {
        source_id: first.source.id.clone(),
        name: "源一改".into(),
        source_url: first.source.source_url.clone(),
        comment: "用户备注".into(),
        is_enabled: false,
        is_explore_enabled: true,
        group_names: vec!["自定义".into()],
    };
    host.sources_mut().update_source(&edit, 200).unwrap();
    let edited = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.id == first.source.id)
        .unwrap()
        .clone();
    assert_eq!(edited.source.name, "源一改");
    assert!(!edited.source.is_enabled);
    assert!(edited.source.is_explore_enabled);
    assert_eq!(edited.group_names, vec!["自定义"]);
    assert!(edited
        .source
        .rule_search_json
        .as_deref()
        .unwrap_or("")
        .contains("bookList"));

    // 同一 URL 再次导入：更新规则名称，但保留用户启停、探索开关与分组关系。
    let json2 = json.replace("\"源一\"", "\"源一导入新\"");
    let summary2 = host.sources_mut().import_json(&json2, 300).unwrap();
    assert_eq!(summary2.imported_count, 0);
    assert_eq!(summary2.updated_count, 2);
    let after = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.id == first.source.id)
        .unwrap()
        .clone();
    assert_eq!(after.source.name, "源一导入新");
    assert!(!after.source.is_enabled);
    assert_eq!(after.group_names, vec!["自定义"]);
    assert_eq!(host.sources().items().len(), 2);

    // 非法 JSON / 无有效规则：失败且不写脏数据。
    assert!(host.sources_mut().import_json("not-json", 400).is_err());
    assert_eq!(host.sources().items().len(), 2);
    let invalid = r#"[{"bookSourceName":"坏源","bookSourceUrl":"https://bad.test"}]"#;
    assert!(host.sources_mut().import_json(invalid, 500).is_err());
    assert_eq!(host.sources().items().len(), 2);

    // 批量混合：合法条目写入，非法条目返回失败，不产生半条记录。
    let mixed = r#"[
        {"bookSourceName":"合法源","bookSourceUrl":"https://ok.test","ruleContent":"//p"},
        {"bookSourceName":"缺地址","bookSourceUrl":"","ruleContent":"//p"}
    ]"#;
    let mixed_summary = host.sources_mut().import_json(mixed, 600).unwrap();
    assert_eq!(mixed_summary.imported_count, 1);
    assert_eq!(mixed_summary.failed_count, 1);
    assert_eq!(host.sources().items().len(), 3);
}

#[test]
fn book_source_changes_persist_across_disk_restart() {
    use xy_reader_app::BookSourceEdit;

    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader-desktop.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let json = r#"{
        "bookSources": [{
            "bookSourceName": "持久化源",
            "bookSourceUrl": "https://persist.test",
            "bookSourceGroup": "历史, 精选",
            "enabled": true,
            "enabledExplore": false,
            "bookSourceType": 0,
            "bookSourceComment": "初始备注",
            "ruleSearch": {"bookList": "//div[@class='book']"},
            "ruleContent": "//div[@id='content']"
        }]
    }"#;

    {
        let mut host =
            ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "source-disk").unwrap();
        let summary = host.sources_mut().import_json(json, 100).unwrap();
        assert_eq!(summary.imported_count, 1);
        assert_eq!(summary.updated_count, 0);
        assert_eq!(summary.failed_count, 0);

        // 单对象格式与 bookSources 包装均能导入。
        let single = r#"{
            "bookSourceName": "单对象源",
            "bookSourceUrl": "https://single.test",
            "ruleSearch": {"bookList": "//span"},
            "ruleToc": "//li"
        }"#;
        let single_summary = host.sources_mut().import_json(single, 150).unwrap();
        assert_eq!(single_summary.imported_count, 1);
        assert_eq!(single_summary.failed_count, 0);
        assert_eq!(host.sources().items().len(), 2);

        let first = host
            .sources()
            .items()
            .iter()
            .find(|item| item.source.source_url == "https://persist.test")
            .unwrap()
            .clone();
        let edit = BookSourceEdit {
            source_id: first.source.id.clone(),
            name: "持久化源改".into(),
            source_url: first.source.source_url.clone(),
            comment: "用户备注".into(),
            is_enabled: false,
            is_explore_enabled: true,
            group_names: vec!["自定义".into(), "待读".into()],
        };
        host.sources_mut().update_source(&edit, 200).unwrap();

        // 空名称被用例拒绝，不写入也不破坏已保存快照。
        let invalid = BookSourceEdit {
            name: "   ".into(),
            ..edit.clone()
        };
        assert!(host.sources_mut().update_source(&invalid, 250).is_err());
        assert!(host
            .sources()
            .last_error()
            .unwrap_or("")
            .contains("书源名称不能为空"));

        // 再次导入同一 URL：更新规则/名称，保留用户启停、探索开关与分组。
        let updated_json = json.replace("持久化源", "持久化源导入改");
        let summary2 = host.sources_mut().import_json(&updated_json, 300).unwrap();
        assert_eq!(summary2.imported_count, 0);
        assert_eq!(summary2.updated_count, 1);
        assert_eq!(summary2.failed_count, 0);
    }

    // 关闭后以同一数据库重新打开，模拟应用重启。
    let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source, "source-disk").unwrap();
    let state = host.sources_mut().load();
    assert_eq!(state.items.len(), 2);
    assert!(state.error.is_none(), "{:?}", state.error);
    let item = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.source_url == "https://persist.test")
        .unwrap();
    assert_eq!(item.source.name, "持久化源导入改");
    assert_eq!(item.source.source_url, "https://persist.test");
    assert_eq!(item.source.comment, "初始备注");
    assert!(!item.source.is_enabled);
    assert!(item.source.is_explore_enabled);
    let mut groups = item.group_names.clone();
    groups.sort();
    assert_eq!(groups, vec!["待读", "自定义"]);
    assert!(item
        .source
        .rule_search_json
        .as_deref()
        .unwrap_or("")
        .contains("bookList"));
}

#[test]
fn updating_source_reorders_list_but_source_identity_stays_stable() {
    use xy_reader_app::BookSourceEdit;

    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "source-reorder")
            .unwrap();
    let json = r#"[
        {"bookSourceName":"A源","bookSourceUrl":"https://a.test","ruleContent":"//p"},
        {"bookSourceName":"B源","bookSourceUrl":"https://b.test","ruleContent":"//p"}
    ]"#;
    host.sources_mut().import_json(json, 100).unwrap();
    let (a_id, b_id) = {
        let items = host.sources().items();
        let a = items
            .iter()
            .find(|item| item.source.source_url == "https://a.test")
            .unwrap()
            .source
            .id
            .clone();
        let b = items
            .iter()
            .find(|item| item.source.source_url == "https://b.test")
            .unwrap()
            .source
            .id
            .clone();
        (a, b)
    };
    // 同一时间导入时按名称升序：A源在前、B源在后。
    assert_eq!(host.sources().items()[0].source.id, a_id);
    assert_eq!(host.sources().items()[1].source.id, b_id);

    // 更新靠后的 B源推进 updated_at，列表按 updated_at DESC 重排到首位。
    let edit = BookSourceEdit {
        source_id: b_id.clone(),
        name: "B源已更新".into(),
        source_url: "https://b.test".into(),
        comment: String::new(),
        is_enabled: true,
        is_explore_enabled: false,
        group_names: Vec::new(),
    };
    host.sources_mut().update_source(&edit, 200).unwrap();
    let items = host.sources().items();
    assert_eq!(items[0].source.id, b_id);
    assert_eq!(items[0].source.name, "B源已更新");
    assert_eq!(items[1].source.id, a_id);
    // 稳定 source_id 仍唯一定位，不依赖保存前下标。
    assert_eq!(
        items.iter().position(|item| item.source.id == b_id),
        Some(0)
    );
}
