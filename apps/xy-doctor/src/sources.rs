//! `xy-doctor sources`：只读书源清单（不输出 URL，避免泄露可能的查询串/令牌）。

use std::sync::Arc;

use xy_reader_app::BookSourceRepository;
use xy_reader_store::{DefaultSourceRepository, SourceStore, SqliteReaderStore};

use crate::paths::DoctorPaths;

fn uninitialized(paths: &DoctorPaths) -> String {
    format!(
        "sources: uninitialized\n\
         db_path: {}\n\
         db_exists: false\n\
         note: 数据库尚未创建；xy-doctor 只读，不会创建数据库。",
        paths.db_path().display()
    )
}

pub fn render(paths: &DoctorPaths) -> Result<String, String> {
    if !paths.db_path().is_file() {
        return Ok(uninitialized(paths));
    }
    let store: Arc<dyn SourceStore> = Arc::new(
        SqliteReaderStore::open_read_only(paths.db_path())
            .map_err(|error| format!("只读打开数据库失败：{error}"))?,
    );
    let repo = DefaultSourceRepository::new(store);
    let items = repo
        .list_sources()
        .map_err(|error| format!("读取书源失败：{error}"))?;
    let enabled = items.iter().filter(|item| item.source.is_enabled).count();
    let explore = items
        .iter()
        .filter(|item| item.source.is_explore_enabled)
        .count();
    let mut by_type: Vec<(&str, usize)> = Vec::new();
    for item in &items {
        let kind = item.source.source_type.as_str();
        match by_type.iter_mut().find(|(name, _)| *name == kind) {
            Some((_, count)) => *count += 1,
            None => by_type.push((kind, 1)),
        }
    }
    let mut lines = vec![
        format!("db_path: {}", paths.db_path().display()),
        format!("db_exists: true"),
        format!("total: {}", items.len()),
        format!("enabled: {enabled}"),
        format!("disabled: {}", items.len() - enabled),
        format!("explore_enabled: {explore}"),
    ];
    if by_type.is_empty() {
        lines.push("by_type: none".into());
    } else {
        let summary = by_type
            .iter()
            .map(|(name, count)| format!("{name}={count}"))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("by_type: {summary}"));
    }
    if items.is_empty() {
        lines.push("items: none".into());
    } else {
        lines.push("items:".into());
        for item in items {
            let source = &item.source;
            lines.push(format!(
                "  - id={} name={} type={} enabled={} explore={} groups={}",
                source.id,
                source.name,
                source.source_type.as_str(),
                source.is_enabled,
                source.is_explore_enabled,
                item.group_names.len()
            ));
        }
    }
    lines.push("note: 不输出书源 URL 与规则正文（诊断脱敏口径）".into());
    Ok(lines.join("\n"))
}
