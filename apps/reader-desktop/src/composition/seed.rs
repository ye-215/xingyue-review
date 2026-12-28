//! 启动期显式夹具种子（开发/验收开关）：示例源与多书源演示；默认不写入。
use std::sync::Arc;

use xy_reader_app::{BookSourceDraft, BookSourceType, Clock, HostError, HostFixtureOptions};
use xy_reader_store::{ReaderSettingsStore, SourceStore, SqliteReaderStore};

/// 仅在显式开启夹具开关且尚未标记时写入示例源；已有任何书源或已标记删除则不写回。
pub(super) fn seed_sample_source_if_enabled(
    store: &Arc<SqliteReaderStore>,
    clock: &Arc<dyn Clock>,
    fixture_options: HostFixtureOptions,
) -> Result<(), HostError> {
    if !fixture_options.seed_sample_source {
        return Ok(());
    }
    const SEEDED_KEY: &str = "bootstrap.sample_source_seeded";
    if store.get_setting(SEEDED_KEY)?.is_some() {
        return Ok(());
    }
    let now_ms = clock.now_ms();
    if !store.list_book_sources()?.is_empty() {
        store.set_setting(SEEDED_KEY, "true", now_ms)?;
        return Ok(());
    }
    let draft = BookSourceDraft {
        source_url: "fixture://xingyue".into(),
        name: "星阅示例源".into(),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: true,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: now_ms,
        book_url_pattern: String::new(),
        explore_url: "fixture://xingyue".into(),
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
        comment: "开发/测试夹具示例源".into(),
        variable_comment: String::new(),
        group_names: vec!["示例".into()],
    };
    store.upsert_book_source_draft(&draft, now_ms)?;
    store.set_setting(SEEDED_KEY, "true", now_ms)?;
    Ok(())
}

/// Phase 5 显式夹具：仅在 `XINGYUE_DESKTOP_SEED_SOURCES_DEMO=1` 时写入多书源演示数据，
/// 覆盖启用/停用、完整/缺失/部分规则与分组，生产默认不注入。
pub(super) fn seed_source_demo_if_enabled(
    store: &Arc<SqliteReaderStore>,
    clock: &Arc<dyn Clock>,
) -> Result<(), HostError> {
    if std::env::var("XINGYUE_DESKTOP_SEED_SOURCES_DEMO")
        .ok()
        .as_deref()
        != Some("1")
    {
        return Ok(());
    }
    const SEEDED_KEY: &str = "bootstrap.source_demo_seeded";
    if store.get_setting(SEEDED_KEY)?.is_some() {
        return Ok(());
    }
    let now_ms = clock.now_ms();
    if !store.list_book_sources()?.is_empty() {
        store.set_setting(SEEDED_KEY, "true", now_ms)?;
        return Ok(());
    }
    let rule = |url: &str| Some(format!("{{\"url\":\"{url}\"}}"));
    let make = |slug: &str,
                name: &str,
                group: &str,
                enabled: bool,
                explore_enabled: bool,
                search_url: &str,
                explore_url: &str,
                detail_rule: Option<String>,
                toc_rule: Option<String>,
                content_rule: Option<String>,
                comment: &str,
                order: i64| BookSourceDraft {
        source_url: format!("fixture://source-demo/{slug}"),
        name: name.to_string(),
        source_type: BookSourceType::Text,
        is_enabled: enabled,
        is_explore_enabled: explore_enabled,
        manual_order: order,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: now_ms,
        book_url_pattern: String::new(),
        explore_url: explore_url.to_string(),
        search_url: search_url.to_string(),
        rule_search_json: rule("https://example.com/search"),
        rule_explore_json: None,
        rule_book_info_json: detail_rule,
        rule_toc_json: toc_rule,
        rule_content_json: content_rule,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: comment.to_string(),
        variable_comment: String::new(),
        group_names: vec![group.to_string()],
    };
    let detail = || rule("https://example.com/book");
    let toc = || rule("https://example.com/toc");
    let content = || rule("https://example.com/content");
    let drafts = vec![
        make(
            "example",
            "示例书源",
            "默认书源",
            true,
            true,
            "https://example.com/api/search",
            "",
            detail(),
            toc(),
            content(),
            "正常 · 用于界面与离线验证示例",
            0,
        ),
        make(
            "local",
            "本地测试源",
            "默认书源",
            true,
            true,
            "http://127.0.0.1:8080/search",
            "http://127.0.0.1:8080/explore",
            detail(),
            toc(),
            content(),
            "本地调试 · 离线可用",
            1,
        ),
        make(
            "moxiang",
            "墨香书阁",
            "备用书源",
            true,
            true,
            "https://moxiang.example/search",
            "https://moxiang.example/explore",
            detail(),
            toc(),
            None,
            "发现分类需手动校验",
            2,
        ),
        make(
            "old",
            "旧站快照",
            "备用书源",
            false,
            false,
            "https://old.example/search",
            "https://old.example/explore",
            detail(),
            toc(),
            content(),
            "已停用 · 仅保留规则",
            3,
        ),
        make(
            "backup",
            "备用书源",
            "备用书源",
            true,
            false,
            "https://backup.example/search",
            "",
            detail(),
            toc(),
            content(),
            "低频备用源",
            4,
        ),
    ];
    for draft in &drafts {
        store.upsert_book_source_draft(draft, now_ms)?;
    }
    store.set_setting(SEEDED_KEY, "true", now_ms)?;
    Ok(())
}
