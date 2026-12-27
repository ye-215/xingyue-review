//! `xy-doctor diagnostics`：聚合只读诊断（schema/迁移/缓存/书源/统计快照），不写库。
//! 报告默认只打印到标准输出；仅在显式 `--output` 时由入口写入指定文件。

use std::sync::Arc;

use xy_reader_app::{BookSourceRepository, DiagnosticSnapshot, DiagnosticsPort};
use xy_reader_store::{
    CacheStore, DefaultSourceRepository, DiagnosticService, SourceStore, SqliteReaderStore,
};

use crate::paths::DoctorPaths;

fn uninitialized(paths: &DoctorPaths) -> String {
    format!(
        "diagnostics: uninitialized\n\
         status: uninitialized\n\
         db_path: {}\n\
         db_exists: false\n\
         note: 数据库尚未创建；xy-doctor 只读，不会建库或迁移。",
        paths.db_path().display()
    )
}

fn render_snapshot(snapshot: &DiagnosticSnapshot) -> Vec<String> {
    vec![
        format!("schema_version: {}", snapshot.schema_version),
        format!("books: {}", snapshot.books),
        format!("chapters: {}", snapshot.chapters),
        format!("bookmarks: {}", snapshot.bookmarks),
        format!("book_sources: {}", snapshot.book_sources),
        format!("subscription_sources: {}", snapshot.subscription_sources),
        format!("subscription_articles: {}", snapshot.subscription_articles),
        format!("reading_sessions: {}", snapshot.reading_sessions),
        format!("replace_rules: {}", snapshot.replace_rules),
        format!("txt_toc_rules: {}", snapshot.txt_toc_rules),
        format!("dict_rules: {}", snapshot.dict_rules),
        format!("local_books: {}", snapshot.local_books),
    ]
}

pub fn render(paths: &DoctorPaths) -> Result<String, String> {
    if !paths.db_path().is_file() {
        return Ok(uninitialized(paths));
    }
    let store = Arc::new(
        SqliteReaderStore::open_read_only(paths.db_path())
            .map_err(|error| format!("只读打开数据库失败：{error}"))?,
    );
    let service = DiagnosticService::new(store.clone(), paths.cache_dir().join("diagnostics"));
    let snapshot = service
        .collect_snapshot()
        .map_err(|error| format!("采集诊断快照失败：{error}"))?;
    let applied = store
        .applied_migrations()
        .map_err(|error| format!("读取迁移记录失败：{error}"))?;
    let cache_entries = store
        .list_all_cache_entries()
        .map_err(|error| format!("读取缓存元数据失败：{error}"))?
        .len();
    let source_store: Arc<dyn SourceStore> = store.clone();
    let source_repo = DefaultSourceRepository::new(source_store);
    let sources = source_repo
        .list_sources()
        .map_err(|error| format!("读取书源失败：{error}"))?;
    let enabled_sources = sources.iter().filter(|item| item.source.is_enabled).count();

    let mut lines = vec![
        format!("doctor_version: {}", env!("CARGO_PKG_VERSION")),
        format!("status: ok"),
        format!("os: {}", std::env::consts::OS),
        format!("arch: {}", std::env::consts::ARCH),
        format!("data_dir: {}", paths.data_dir().display()),
        format!("db_path: {}", paths.db_path().display()),
        format!("db_exists: true"),
        format!("migrations_applied: {}", applied.len()),
        format!("cache_entries: {cache_entries}"),
        format!("book_sources_enabled: {enabled_sources}"),
    ];
    lines.extend(render_snapshot(&snapshot));
    lines.push("read_only: true（未写入业务数据库）".into());
    Ok(lines.join("\n"))
}
