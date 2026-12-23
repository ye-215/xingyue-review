// 集成测试：XY-SPEC-001 v0.5 数据模型/迁移/书源往返/进度
use serde_json::Value;
use xy_domain::*;
use xy_storage::Storage;

#[test]
fn migrate_and_fts_probe() {
    let st = Storage::open_in_memory().unwrap();
    assert_eq!(st.schema_version().unwrap(), 1);
    assert!(st.fts5_available(), "bundled SQLite 应包含 FTS5（XY-SPEC-001 §2.5）");
}

#[test]
fn import_export_preserves_unknown_fields() {
    let st = Storage::open_in_memory().unwrap();
    let json = r#"[
      {"bookSourceUrl":"https://a.example","bookSourceName":"源A","bookSourceGroup":"精品","bookSourceType":0,"enabled":true,"enabledExplore":false,"customOrder":3,"searchUrl":"https://a.example/s?q={{key}}","ruleSearch":{"bookList":"class.list@li"},"jsLib":"var x=1;","unknownFutureField":{"nested":[1,2,3]},"weight":1.5},
      {"bookSourceUrl":"https://b.example","bookSourceName":"源B","enabled":false,"unknownB":"keep"},
      {"bookSourceName":"缺URL"}
    ]"#;
    let sum = st.import_book_sources_json(json).unwrap();
    assert_eq!(sum.added, 2);
    assert_eq!(sum.updated, 0);
    assert_eq!(sum.failed, 1);
    assert!(sum.first_error.as_deref().unwrap_or("").contains("bookSourceUrl"));
    let all = st.list_book_sources(false).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all.iter().find(|s| s.url == "https://a.example").unwrap().name, "源A");
    assert_eq!(st.list_book_sources(true).unwrap().len(), 1);

    // 再导入：url 已存在 -> updated
    let sum2 = st.import_book_sources_json(r#"[{"bookSourceUrl":"https://a.example","bookSourceName":"源A2"}]"#).unwrap();
    assert_eq!(sum2.added, 0);
    assert_eq!(sum2.updated, 1);
    assert_eq!(sum2.failed, 0);
    assert!(sum2.first_error.is_none());
    let a = st.get_book_source("https://a.example").unwrap().unwrap();
    assert_eq!(a.name, "源A2");
    // 被覆盖后未知字段来自新 raw_json（导入语义如此）
    assert!(a.raw_json.contains("源A2"));

    // 重新导入完整对象再导出，未知字段应保留
    st.import_book_sources_json(json).unwrap();
    let out: Value = serde_json::from_str(&st.export_book_sources_json().unwrap()).unwrap();
    let arr = out.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    let back_a = arr.iter().find(|x| x["bookSourceUrl"] == "https://a.example").unwrap();
    assert_eq!(back_a["unknownFutureField"]["nested"][2], 3);
    assert_eq!(back_a["searchUrl"], "https://a.example/s?q={{key}}");
    let back_b = arr.iter().find(|x| x["bookSourceUrl"] == "https://b.example").unwrap();
    assert_eq!(back_b["unknownB"], "keep");
}

#[test]
fn invalid_source_json_returns_parse_error() {
    let st = Storage::open_in_memory().unwrap();
    assert!(matches!(st.import_book_sources_json("not json"), Err(XyError::Parse { .. })));
    assert!(matches!(st.import_book_sources_json(r#"{"foo":1}"#), Err(XyError::Parse { .. })));
}

#[test]
fn books_chapters_cache_and_progress() {
    let st = Storage::open_in_memory().unwrap();
    let book = Book {
        id: None, source_url: "https://a.example".into(), book_url: "https://a.example/book/1".into(),
        name: "测试书".into(), author: "作者".into(), kind: None, intro: None, cover_path: None, toc_url: None,
        latest_chapter_title: None, word_count: None, origin: BookOrigin::Online, local_path: None, local_format: None,
        group_id: None, total_chapters: 0, last_refresh: 1000,
    };
    let id = st.upsert_book(&book).unwrap();
    let id2 = st.upsert_book(&Book { name: "测试书改".into(), ..book.clone() }).unwrap();
    assert_eq!(id, id2);
    assert_eq!(st.list_books().unwrap().len(), 1);
    assert_eq!(st.get_book(id).unwrap().unwrap().name, "测试书改");

    let chapters = vec![
        Chapter { book_id: id, idx: 0, title: "第一章".into(), url: "u0".into(), base_url: None, is_volume: false, is_vip: false, cached: false },
        Chapter { book_id: id, idx: 1, title: "第二章".into(), url: "u1".into(), base_url: Some("https://a.example".into()), is_volume: false, is_vip: true, cached: false },
    ];
    st.replace_chapters(id, &chapters).unwrap();
    let got = st.list_chapters(id).unwrap();
    assert_eq!(got, chapters);
    assert_eq!(st.get_book(id).unwrap().unwrap().total_chapters, 2);

    st.cache_chapter_content(id, 0, "正文内容", 2000).unwrap();
    assert_eq!(st.get_cached_content(id, 0).unwrap().as_deref(), Some("正文内容"));
    assert!(st.list_chapters(id).unwrap()[0].cached);

    let p1 = Progress { book_id: id, anchor: Anchor::new(1, 20), chapter_title: Some("第二章".into()), percent: 0.5, updated_at: 2000, device_id: Some("k40".into()) };
    st.save_progress(&p1).unwrap();
    assert_eq!(st.get_progress(id).unwrap().unwrap(), p1);
    // 旧时间戳不覆盖新进度（后写胜出）
    let stale = Progress { updated_at: 1000, anchor: Anchor::new(0, 1), ..p1.clone() };
    st.save_progress(&stale).unwrap();
    assert_eq!(st.get_progress(id).unwrap().unwrap().anchor, Anchor::new(1, 20));
    let newer = Progress { updated_at: 3000, anchor: Anchor::new(0, 5), ..p1.clone() };
    st.save_progress(&newer).unwrap();
    assert_eq!(st.get_progress(id).unwrap().unwrap().anchor, Anchor::new(0, 5));
}

#[test]
fn replace_rules_and_settings() {
    let st = Storage::open_in_memory().unwrap();
    let r = ReplaceRule { id: None, name: "去广告".into(), group_name: Some("默认".into()), pattern: "广告".into(), replacement: "".into(), is_regex: false, scope: ReplaceScope::Content, enabled: true, sort_order: 1, raw_json: "{}".into() };
    let id = st.upsert_replace_rule(&r).unwrap();
    let mut updated = r.clone(); updated.id = Some(id); updated.enabled = false; updated.scope = ReplaceScope::All;
    st.upsert_replace_rule(&updated).unwrap();
    let all = st.list_replace_rules(false).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].scope, ReplaceScope::All);
    assert!(!all[0].enabled);
    assert!(st.list_replace_rules(true).unwrap().is_empty());

    st.set_setting("theme", "light").unwrap();
    st.set_setting("theme", "dark").unwrap();
    assert_eq!(st.get_setting("theme").unwrap().as_deref(), Some("dark"));
    assert_eq!(st.get_setting("none").unwrap(), None);
}
