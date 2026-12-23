//! T19 Android 壳的 UI 无关核心逻辑：书架/本地示例书、书源导入、搜索装配、主题与返回手势状态机。
//!
//! 不依赖 Slint，可在 Linux 主机用 `cargo test --manifest-path apps/android/Cargo.toml` 回归。

#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use xy_domain::{Book, BookSource, CancelToken, Chapter, JsEvaluator, PageFrame};
use xy_js::QuickJsEvaluator;
use xy_local::LocalOpenOptions;
use xy_reader::{
    ChapterSource, LayoutOptions, LocalBookSource, ReaderConfig, ReaderError, ReadingService,
};
pub use xy_reader::{BookSearchHit, ReaderViewModel, RenderTheme};
use xy_source::{SearchBatchOptions, SourceEngine};
use xy_storage::Storage;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEVICE_ID: &str = "android";
pub const SAMPLE_BOOK_FILENAME: &str = "星阅示例书.txt";
pub const DB_FILENAME: &str = "xingyue.db";
pub const THEME_SETTING_KEY: &str = "reader_theme";
pub const BACK_CONFIRM_WINDOW_MS: u64 = 2500;
pub const SHOW_HOME_SETTING_KEY: &str = "ui_show_home";
pub const SHELF_PREFS_SETTING_KEY: &str = "ui_shelf_prefs";
pub const WEB_SERVICE_SETTING_KEY: &str = "ui_web_service";
/// 主页面索引（与 Slint `tab-index` 对应；阅读页不是页签）
/// 顺序固定：书架 / 发现 / 订阅 / 首页（可隐藏）/ 我的
pub const TAB_SHELF: i32 = 0;
pub const TAB_DISCOVER: i32 = 1;
pub const TAB_SUBSCRIBE: i32 = 2;
pub const TAB_HOME: i32 = 3;
pub const TAB_MINE: i32 = 4;
pub const SAMPLE_BOOK_TEXT: &str = include_str!("../assets/sample_book.txt");
/// 与 T17/T18 验证一致的全字库测试字体；单字体限制沿用 xy-text / xy-render。
pub const FONT_DATA: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");

const SAMPLE_SOURCES_JSON: &str = r#"[
  {
    "bookSourceUrl": "https://example.invalid",
    "bookSourceName": "示例书源（格式演示，不可搜索）",
    "enabled": true,
    "searchUrl": "https://example.invalid/search?q={{key}}",
    "ruleSearch": {
      "bookList": "",
      "name": "",
      "author": "",
      "bookUrl": ""
    }
  }
]"#;

pub fn db_path(data_dir: &Path) -> PathBuf {
    data_dir.join(DB_FILENAME)
}

pub fn sample_book_path(data_dir: &Path) -> PathBuf {
    data_dir.join(SAMPLE_BOOK_FILENAME)
}

pub fn now_ms_pub() -> i64 {
    now_ms()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 首次启动写入内置示例书并登记到 SQLite（已存在则重复 upsert，保持同一 book_id）。
pub fn ensure_sample_book(storage: &Storage, data_dir: &Path) -> Result<i64, String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("创建数据目录失败：{e}"))?;
    let path = sample_book_path(data_dir);
    if !path.exists() {
        fs::write(&path, SAMPLE_BOOK_TEXT).map_err(|e| format!("写入示例书失败：{e}"))?;
    }
    let source = LocalBookSource::open(&path, &LocalOpenOptions::default())
        .map_err(|e| format!("打开示例书失败：{e}"))?;
    source
        .register_in_storage(storage, now_ms())
        .map_err(|e| format!("示例书入库失败：{e}"))
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShelfBook {
    pub id: i64,
    pub title: String,
    pub subtitle: String,
    pub progress: String,
    pub local_path: Option<String>,
    /// 未读章节提示：尚无进度且书本有章节时为 1，否则 0（后续接入章节级未读后细化）。
    pub unread: i32,
}

/// 读取书架：书名/来源/章数/进度；按 storage 返回顺序（last_refresh DESC）。
pub fn load_shelf(storage: &Storage) -> Vec<ShelfBook> {
    let mut out = Vec::new();
    let books = match storage.list_books() {
        Ok(b) => b,
        Err(_) => return out,
    };
    for book in books {
        let Some(id) = book.id else { continue };
        let progress = storage.get_progress(id).ok().flatten();
        let origin = match book.origin {
            xy_domain::BookOrigin::Local => "本地",
            xy_domain::BookOrigin::Online => "在线",
        };
        let subtitle = format!("{} · {} 章 · {}", origin, book.total_chapters, book.author);
        let unread = if progress.is_none() && book.total_chapters > 0 {
            1
        } else {
            0
        };
        let progress_text = match progress {
            Some(p) => {
                let title = p
                    .chapter_title
                    .unwrap_or_else(|| format!("第 {} 章", p.anchor.chapter_idx + 1));
                format!(
                    "已读 {:.0}% · {}",
                    (p.percent * 100.0).clamp(0.0, 100.0),
                    title
                )
            }
            None => "未读".to_string(),
        };
        out.push(ShelfBook {
            id,
            title: book.name,
            subtitle,
            progress: progress_text,
            local_path: book.local_path,
            unread,
        });
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportReport {
    pub added: usize,
    pub updated: usize,
    pub failed: usize,
    pub enabled: usize,
    pub total: usize,
    pub message: String,
    pub failures: Vec<String>,
}

/// 导入 Legado 书源 JSON（数组或 `{"bookSource":[...]}`），返回可读摘要。
pub fn import_sources_json(storage: &Storage, json: &str) -> Result<ImportReport, String> {
    let json = json.trim();
    if json.is_empty() {
        return Err("请粘贴书源 JSON（数组、单条书源对象，或 {\"bookSource\":[...]}）".to_string());
    }
    let summary = storage
        .import_book_sources_json(json)
        .map_err(|e| format!("导入失败：{}", friendly_error(&e)))?;
    if summary.added == 0 && summary.updated == 0 && summary.failed > 0 {
        let reason = summary.first_error.clone().unwrap_or_else(|| "格式不符".to_string());
        return Err(format!(
            "导入失败：{} 条书源均无法解析（{}）",
            summary.failed, reason
        ));
    }
    let all = storage
        .list_book_sources(false)
        .map_err(|e| format!("读取书源列表失败：{e}"))?;
    let enabled = all.iter().filter(|s| s.enabled).count();
    let total = all.len();
    let mut message = format!(
        "导入完成：新增 {} / 更新 {} / 失败 {}；当前启用 {} / 共 {} 条书源",
        summary.added, summary.updated, summary.failed, enabled, total
    );
    if let Some(err) = &summary.first_error {
        message.push_str(&format!("；失败原因：{err}"));
    }
    Ok(ImportReport {
        added: summary.added,
        updated: summary.updated,
        failed: summary.failed,
        enabled,
        total,
        message,
        failures: summary.failures.clone(),
    })
}

fn friendly_error(e: &xy_domain::XyError) -> String {
    match e {
        xy_domain::XyError::Parse { message } => message.clone(),
        other => other.to_string(),
    }
}

pub fn sample_source_json() -> &'static str {
    SAMPLE_SOURCES_JSON
}

/// 解析主题名（paper/sepia/dark），未知值回退 paper。
pub fn parse_theme(name: &str) -> RenderTheme {
    match name.trim() {
        "sepia" => RenderTheme::sepia(),
        "dark" => RenderTheme::dark(),
        _ => RenderTheme::paper(),
    }
}

pub fn theme_name(theme: RenderTheme) -> &'static str {
    if theme == RenderTheme::sepia() {
        "sepia"
    } else if theme == RenderTheme::dark() {
        "dark"
    } else {
        "paper"
    }
}

/// 从 `app_settings.reader_theme` 读取主题；无记录或非法值回退 paper。
pub fn load_theme(storage: &Storage) -> (String, RenderTheme) {
    let name = storage
        .get_setting(THEME_SETTING_KEY)
        .ok()
        .flatten()
        .unwrap_or_else(|| "paper".to_string());
    let normalized = match name.as_str() {
        "sepia" | "dark" | "paper" => name.as_str(),
        _ => "paper",
    }
    .to_string();
    (normalized.clone(), parse_theme(&normalized))
}

/// 保存阅读主题到 `app_settings`。
pub fn save_theme(storage: &Storage, name: &str) -> Result<RenderTheme, String> {
    let normalized = match name.trim() {
        "sepia" => "sepia",
        "dark" => "dark",
        "paper" => "paper",
        other => return Err(format!("未知主题：{other}（可选 paper/sepia/dark）")),
    };
    storage
        .set_setting(THEME_SETTING_KEY, normalized)
        .map_err(|e| format!("保存主题失败：{e}"))?;
    Ok(parse_theme(normalized))
}

/// 是否显示首页（第 5 个底栏页签），默认开启。
pub fn load_show_home(storage: &Storage) -> bool {
    match storage.get_setting(SHOW_HOME_SETTING_KEY).ok().flatten() {
        Some(v) => !matches!(v.trim(), "false" | "0" | "off"),
        None => true,
    }
}

/// 书架布局/分组偏好（对应 M2 五项 + 当前分组 + 分组列表），持久化到 app_settings。
#[derive(Clone, Debug, PartialEq)]
pub struct ShelfPrefs {
    pub view: String,
    pub columns: i32,
    pub cover_ratio: String,
    pub sort: String,
    pub show_badges: bool,
    pub group: String,
    pub groups: Vec<String>,
}

impl Default for ShelfPrefs {
    fn default() -> Self {
        Self {
            view: "list".to_string(),
            columns: 3,
            cover_ratio: "3:4".to_string(),
            sort: "最近阅读".to_string(),
            show_badges: true,
            group: "全部".to_string(),
            groups: vec![
                "全部".into(),
                "默认".into(),
                "玄幻".into(),
                "文学".into(),
                "科幻".into(),
            ],
        }
    }
}

impl ShelfPrefs {
    /// 校验并回退非法值，保证 UI 不会进入未定义布局。
    pub fn normalized(mut self) -> Self {
        let d = Self::default();
        if self.view != "list" && self.view != "grid" {
            self.view = d.view;
        }
        if !(2..=4).contains(&self.columns) {
            self.columns = d.columns;
        }
        if !matches!(self.cover_ratio.as_str(), "3:4" | "2:3" | "1:1") {
            self.cover_ratio = d.cover_ratio;
        }
        if !matches!(
            self.sort.as_str(),
            "最近阅读" | "添加时间" | "书名" | "作者" | "更新"
        ) {
            self.sort = d.sort;
        }
        let mut groups = vec!["全部".to_string()];
        for g in self.groups.iter().map(|g| g.trim()) {
            if !g.is_empty() && !groups.iter().any(|x| x == g) {
                groups.push(g.to_string());
            }
        }
        if !groups.iter().any(|g| g == "默认") {
            groups.push("默认".to_string());
        }
        if !groups.iter().any(|g| g == &self.group) {
            self.group = "全部".to_string();
        }
        self.groups = groups;
        self
    }

    /// 新建分组：去空白、判重、限制长度；成功返回 true。
    pub fn add_group(&mut self, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 12 || self.groups.iter().any(|g| g == name) {
            return false;
        }
        self.groups.push(name.to_string());
        true
    }

    /// 删除自定义分组；内置「全部」「默认」不可删，删除当前分组后回退「全部」。
    pub fn remove_group(&mut self, name: &str) -> bool {
        if name == "全部" || name == "默认" || !self.groups.iter().any(|g| g == name) {
            return false;
        }
        self.groups.retain(|g| g != name);
        if self.group == name {
            self.group = "全部".to_string();
        }
        true
    }
}

pub fn load_shelf_prefs(storage: &Storage) -> ShelfPrefs {
    let Some(raw) = storage.get_setting(SHELF_PREFS_SETTING_KEY).ok().flatten() else {
        return ShelfPrefs::default();
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return ShelfPrefs::default();
    };
    let d = ShelfPrefs::default();
    let mut prefs = ShelfPrefs {
        view: v
            .get("view")
            .and_then(|x| x.as_str())
            .unwrap_or(&d.view)
            .to_string(),
        columns: v
            .get("columns")
            .and_then(|x| x.as_i64())
            .unwrap_or(d.columns as i64) as i32,
        cover_ratio: v
            .get("coverRatio")
            .and_then(|x| x.as_str())
            .unwrap_or(&d.cover_ratio)
            .to_string(),
        sort: v
            .get("sort")
            .and_then(|x| x.as_str())
            .unwrap_or(&d.sort)
            .to_string(),
        show_badges: v
            .get("showBadges")
            .and_then(|x| x.as_bool())
            .unwrap_or(d.show_badges),
        group: v
            .get("group")
            .and_then(|x| x.as_str())
            .unwrap_or(&d.group)
            .to_string(),
        groups: v
            .get("groups")
            .and_then(|x| x.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
            .filter(|g| !g.is_empty())
            .unwrap_or(d.groups.clone()),
    };
    prefs = prefs.normalized();
    prefs
}

pub fn save_shelf_prefs(storage: &Storage, prefs: &ShelfPrefs) -> Result<(), String> {
    let p = prefs.clone().normalized();
    let json = serde_json::json!({
        "view": p.view,
        "columns": p.columns,
        "coverRatio": p.cover_ratio,
        "sort": p.sort,
        "showBadges": p.show_badges,
        "group": p.group,
        "groups": p.groups,
    });
    storage
        .set_setting(SHELF_PREFS_SETTING_KEY, &json.to_string())
        .map_err(|e| format!("保存书架设置失败：{e}"))
}

pub fn load_web_service(storage: &Storage) -> bool {
    storage
        .get_setting(WEB_SERVICE_SETTING_KEY)
        .ok()
        .flatten()
        .map(|v| matches!(v.trim(), "true" | "1" | "on"))
        .unwrap_or(false)
}

pub fn save_web_service(storage: &Storage, on: bool) -> Result<(), String> {
    storage
        .set_setting(WEB_SERVICE_SETTING_KEY, if on { "true" } else { "false" })
        .map_err(|e| format!("保存 Web 服务设置失败：{e}"))
}

/// 保存「显示首页」开关；隐藏时由 NavState 负责从 home 回退到书架。
pub fn save_show_home(storage: &Storage, show: bool) -> Result<(), String> {
    storage
        .set_setting(SHOW_HOME_SETTING_KEY, if show { "true" } else { "false" })
        .map_err(|e| format!("保存显示首页设置失败：{e}"))
}

pub fn settings_message(storage: Option<&Storage>, _data_dir: &Path, theme: &str) -> String {
    let mut lines = vec![format!("星阅 Alpha v{}", APP_VERSION)];
    if let Some(st) = storage {
        let books = st.list_books().map(|b| b.len()).unwrap_or(0);
        let (enabled, total) = match st.list_book_sources(false) {
            Ok(list) => (list.iter().filter(|s| s.enabled).count(), list.len()),
            Err(_) => (0, 0),
        };
        lines.push(format!(
            "书架：{} 本 · 书源：启用 {} / 共 {}",
            books, enabled, total
        ));
    } else {
        lines.push("存储尚未就绪".to_string());
    }
    lines.push(format!("当前阅读主题：{}", theme));
    lines.push("阅读进度在切章、切后台、返回书架时自动保存。".to_string());
    lines.join("\n")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceItemView {
    pub url: String,
    pub name: String,
    pub subtitle: String,
    pub enabled: bool,
    pub group: String,
    pub tags: String,
}

/// 书源管理列表：名称、分组/域名、状态标签。
pub fn load_source_items(storage: &Storage) -> Vec<SourceItemView> {
    let list = match storage.list_book_sources(false) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    list.into_iter()
        .map(|s| {
            let group = s
                .group_name
                .as_deref()
                .map(str::trim)
                .filter(|g| !g.is_empty())
                .unwrap_or("未分组");
            let mut tags = vec![if s.enabled { "已启用" } else { "已停用" }.to_string()];
            let has_search_url = s
                .search_url
                .as_deref()
                .map(|u| !u.trim().is_empty())
                .unwrap_or(false);
            let has_search = has_search_url && search_rules_ready(&s.rule_search_json);
            let has_explore = s
                .explore_url
                .as_deref()
                .map(|u| !u.trim().is_empty())
                .unwrap_or(false);
            if !has_search {
                tags.push("无搜索规则".to_string());
            }
            if !has_explore {
                tags.push("无发现规则".to_string());
            }
            if s.url.contains("example.invalid") {
                tags.push("占位源".to_string());
            }
            SourceItemView {
                url: s.url.clone(),
                name: if s.name.trim().is_empty() {
                    s.url.clone()
                } else {
                    s.name
                },
                subtitle: format!("{} · {}", group, s.url),
                enabled: s.enabled,
                group: group.to_string(),
                tags: tags.join(" / "),
            }
            .with_tags(tags)
        })
        .collect()
}

fn search_rules_ready(raw: &str) -> bool {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
        return false;
    };
    ["bookList", "name", "bookUrl"].iter().all(|k| {
        v.get(*k)
            .and_then(|x| x.as_str())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
    })
}

impl SourceItemView {
    fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.subtitle = format!("{} · {}", self.subtitle, tags.join(" / "));
        self
    }
}

pub fn toggle_source_enabled(
    storage: &Storage,
    url: &str,
    enabled: bool,
) -> Result<String, String> {
    let changed = storage
        .set_book_source_enabled(url, enabled)
        .map_err(|e| format!("更新书源状态失败：{e}"))?;
    if changed == 0 {
        return Err("书源不存在或已被删除".to_string());
    }
    let enabled_count = storage
        .list_book_sources(true)
        .map(|v| v.len())
        .unwrap_or(0);
    let total = storage
        .list_book_sources(false)
        .map(|v| v.len())
        .unwrap_or(0);
    Ok(format!(
        "已{}书源；当前启用 {} / 共 {}",
        if enabled { "启用" } else { "停用" },
        enabled_count,
        total
    ))
}

pub fn delete_source(storage: &Storage, url: &str) -> Result<String, String> {
    let changed = storage
        .delete_book_source(url)
        .map_err(|e| format!("删除书源失败：{e}"))?;
    if changed == 0 {
        return Err("书源不存在或已被删除".to_string());
    }
    let (enabled, total) = source_counts(storage);
    Ok(format!("已删除书源；当前启用 {} / 共 {}", enabled, total))
}

pub fn export_sources_json(storage: &Storage) -> Result<String, String> {
    let json = storage
        .export_book_sources_json()
        .map_err(|e| format!("导出书源失败：{e}"))?;
    if json.trim() == "[]" || json.trim().is_empty() {
        return Err("还没有可导出的书源".to_string());
    }
    Ok(json)
}

pub fn source_counts(storage: &Storage) -> (usize, usize) {
    match storage.list_book_sources(false) {
        Ok(list) => (list.iter().filter(|s| s.enabled).count(), list.len()),
        Err(_) => (0, 0),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchItemView {
    pub title: String,
    pub subtitle: String,
    pub book_url: String,
    pub source_url: String,
    pub source_name: String,
    pub intro: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchReport {
    pub items: Vec<SearchItemView>,
    pub succeeded_sources: usize,
    pub failed_sources: usize,
    pub message: String,
    pub failed_source_urls: Vec<String>,
    pub succeeded_source_urls: Vec<String>,
}

/// 执行多源搜索（在后台线程调用；UI 线程只更新 ViewModel）。
pub fn perform_search(sources: &[BookSource], query: &str) -> Result<SearchReport, String> {
    let key = query.trim();
    if key.is_empty() {
        return Err("请输入搜索关键词".to_string());
    }
    if sources.is_empty() {
        return Err("尚未导入启用的书源，请先在设置页导入".to_string());
    }
    let js: Option<std::sync::Arc<dyn JsEvaluator>> =
        Some(std::sync::Arc::new(QuickJsEvaluator::new()));
    let engine = SourceEngine::permissive(js).map_err(|e| format!("初始化网络客户端失败：{e}"))?;
    let options = SearchBatchOptions {
        max_concurrency: 2,
        ..Default::default()
    };
    let outcome = engine
        .search_batch(sources, key, 1, &options, CancelToken::new())
        .map_err(|e| format!("搜索失败：{}", friendly_error(&e)))?;
    let source_names: HashMap<String, String> = sources
        .iter()
        .map(|s| (s.url.clone(), s.name.clone()))
        .collect();
    let failed_source_urls: Vec<String> = outcome
        .sources
        .iter()
        .filter(|s| !s.ok)
        .map(|s| s.source_url.clone())
        .collect();
    let succeeded_source_urls: Vec<String> = outcome
        .sources
        .iter()
        .filter(|s| s.ok)
        .map(|s| s.source_url.clone())
        .collect();
    let items: Vec<SearchItemView> = outcome
        .items
        .into_iter()
        .map(|item| {
            let source_name = source_names
                .get(&item.source_key)
                .cloned()
                .unwrap_or_else(|| item.source_key.clone());
            let author = if item.author.trim().is_empty() {
                "未知作者"
            } else {
                item.author.trim()
            };
            SearchItemView {
                title: item.name,
                subtitle: format!("{} · {}", author, source_name),
                book_url: item.book_url,
                source_url: item.source_key,
                source_name,
                intro: item.intro.unwrap_or_default(),
            }
        })
        .collect();
    let message = if items.is_empty() {
        format!(
            "「{}」未找到结果（成功 {} 源 / 失败 {} 源）",
            key, outcome.succeeded_sources, outcome.failed_sources
        )
    } else {
        format!(
            "「{}」共 {} 条结果（成功 {} 源 / 失败 {} 源，耗时 {} ms）",
            key,
            items.len(),
            outcome.succeeded_sources,
            outcome.failed_sources,
            outcome.elapsed_ms
        )
    };
    Ok(SearchReport {
        items,
        succeeded_sources: outcome.succeeded_sources,
        failed_sources: outcome.failed_sources,
        message,
        failed_source_urls,
        succeeded_source_urls,
    })
}

// ── T25 在线书源服务层：Search → Detail → Toc → Content → 阅读/加入书架 ─────────

/// 打开中的在线书：详情 + 目录 + 源规则。用于详情页展示、加入书架与后台启动阅读会话。
#[derive(Clone, Debug)]
pub struct OpenedBook {
    pub book: Book,
    pub source: BookSource,
    pub chapters: Vec<Chapter>,
    pub chapter_options: Vec<Value>,
}

impl OpenedBook {
    pub fn chapter_count(&self) -> usize {
        self.chapters.len()
    }

    pub fn summary_line(&self) -> String {
        let kind = self.book.kind.clone().unwrap_or_else(|| "未分类".to_string());
        format!("{} · 共 {} 章 · {}", kind, self.chapters.len(), self.book.author)
    }
}

fn online_engine() -> Result<SourceEngine, String> {
    let js: Option<std::sync::Arc<dyn JsEvaluator>> =
        Some(std::sync::Arc::new(QuickJsEvaluator::new()));
    SourceEngine::permissive(js).map_err(|e| format!("初始化网络客户端失败：{}", friendly_error(&e)))
}

fn find_source(storage: &Storage, source_url: &str) -> Result<BookSource, String> {
    storage
        .list_book_sources(false)
        .map_err(|e| format!("读取书源失败：{e}"))?
        .into_iter()
        .find(|s| s.url == source_url)
        .ok_or_else(|| format!("未找到书源：{source_url}"))
}

/// 后台线程执行：抓取详情 + 目录，返回可直接用于详情页/进入阅读的数据。
pub fn prepare_online_book(
    storage: &Storage,
    source_url: &str,
    book_url: &str,
    cancel: CancelToken,
) -> Result<OpenedBook, String> {
    let source = find_source(storage, source_url)?;
    let engine = online_engine()?;
    let detail = engine
        .detail(&source, book_url, cancel.child())
        .map_err(|e| format!("加载详情失败：{}", friendly_error(&e)))?;
    let mut book = detail.book;
    let toc = engine
        .toc(&source, &book.book_url, Some(&detail.toc_url), cancel.child())
        .map_err(|e| format!("加载目录失败：{}", friendly_error(&e)))?;
    book.total_chapters = toc.chapters.len() as i64;
    if book.latest_chapter_title.is_none() {
        book.latest_chapter_title = toc.chapters.last().map(|c| c.title.clone());
    }
    book.last_refresh = now_ms();
    let mut options = toc.chapter_options;
    options.resize(toc.chapters.len(), Value::Null);
    Ok(OpenedBook {
        book,
        source,
        chapters: toc.chapters,
        chapter_options: options,
    })
}

/// 将详情 + 目录写入书架；重复加入同一本书会更新已有行而不是产生重复书。
pub fn persist_opened_book(storage: &Storage, opened: &mut OpenedBook) -> Result<i64, String> {
    opened.book.last_refresh = now_ms();
    opened.book.total_chapters = opened.chapters.len() as i64;
    let book_id = storage
        .upsert_book(&opened.book)
        .map_err(|e| format!("加入书架失败：{e}"))?;
    opened.book.id = Some(book_id);
    let chapters: Vec<Chapter> = opened
        .chapters
        .iter()
        .enumerate()
        .map(|(i, c)| Chapter {
            book_id,
            idx: i,
            title: c.title.clone(),
            url: c.url.clone(),
            base_url: c.base_url.clone(),
            is_volume: c.is_volume,
            is_vip: c.is_vip,
            cached: c.cached,
        })
        .collect();
    storage
        .replace_chapters(book_id, &chapters)
        .map_err(|e| format!("保存目录失败：{e}"))?;
    opened.chapters = chapters;
    Ok(book_id)
}

/// 从书架打开在线书：优先复用已存目录；目录缺失时重新拉取。
pub fn load_opened_from_shelf(
    storage: &Storage,
    book_id: i64,
    cancel: CancelToken,
) -> Result<OpenedBook, String> {
    let book = storage
        .get_book(book_id)
        .map_err(|e| format!("读取书籍失败：{e}"))?
        .ok_or_else(|| "书籍不存在或已从书架移除".to_string())?;
    let source = find_source(storage, &book.source_url)?;
    let mut chapters = storage
        .list_chapters(book_id)
        .map_err(|e| format!("读取目录失败：{e}"))?;
    if chapters.is_empty() {
        let engine = online_engine()?;
        let toc = engine
            .toc(&source, &book.book_url, book.toc_url.as_deref(), cancel)
            .map_err(|e| format!("加载目录失败：{}", friendly_error(&e)))?;
        let mut prepared = OpenedBook {
            book,
            source,
            chapters: toc.chapters,
            chapter_options: toc.chapter_options,
        };
        persist_opened_book(storage, &mut prepared)?;
        return Ok(prepared);
    }
    chapters.sort_by_key(|c| c.idx);
    let options = vec![Value::Null; chapters.len()];
    Ok(OpenedBook {
        book,
        source,
        chapters,
        chapter_options: options,
    })
}

/// 在线书章节来源：正文优先命中内存/磁盘缓存；每次抓取后写回缓存。
struct OnlineChapterSource {
    engine: SourceEngine,
    source: BookSource,
    book_url: String,
    book_id: i64,
    db_path: PathBuf,
    chapters: Vec<Chapter>,
    options: Vec<Value>,
    memory: Mutex<HashMap<usize, String>>,
}

impl ChapterSource for OnlineChapterSource {
    fn chapter_count(&self) -> usize {
        self.chapters.len()
    }

    fn chapter_title(&self, chapter_idx: usize) -> Option<String> {
        self.chapters.get(chapter_idx).map(|c| c.title.clone())
    }

    fn chapter_text(&self, chapter_idx: usize) -> Result<String, ReaderError> {
        if let Ok(cache) = self.memory.lock() {
            if let Some(text) = cache.get(&chapter_idx) {
                return Ok(text.clone());
            }
        }
        if self.book_id > 0 {
            if let Ok(storage) = Storage::open(&self.db_path) {
                if let Ok(Some(text)) = storage.get_cached_content(self.book_id, chapter_idx) {
                    if let Ok(mut cache) = self.memory.lock() {
                        cache.insert(chapter_idx, text.clone());
                    }
                    return Ok(text);
                }
            }
        }
        let chapter = self
            .chapters
            .get(chapter_idx)
            .ok_or(ReaderError::ChapterOutOfRange {
                idx: chapter_idx,
                count: self.chapters.len(),
            })?;
        let opt = self.options.get(chapter_idx);
        let outcome = self
            .engine
            .content(
                &self.source,
                &self.book_url,
                &chapter.url,
                &chapter.title,
                opt,
                CancelToken::new(),
            )
            .map_err(|e| ReaderError::Online(friendly_error(&e)))?;
        if outcome.content.trim().is_empty() {
            return Err(ReaderError::Online("正文为空".to_string()));
        }
        if let Ok(mut cache) = self.memory.lock() {
            cache.insert(chapter_idx, outcome.content.clone());
        }
        if self.book_id > 0 {
            if let Ok(storage) = Storage::open(&self.db_path) {
                let _ = storage.cache_chapter_content(
                    self.book_id,
                    chapter_idx,
                    &outcome.content,
                    now_ms(),
                );
            }
        }
        Ok(outcome.content)
    }
}

// ── 返回手势状态机（沿用 S1 规则）─────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackAction {
    /// 关闭浮层/工具栏，仍停留当前页
    CloseOverlay,
    /// 首次在阅读页按返回：拦截并提示，不退出
    InterceptAndHint,
    /// 回到书架（不退出 App）
    GoShelf,
    /// 书架再按返回：允许退出
    Exit,
}

#[derive(Clone, Debug)]
pub struct NavState {
    /// 主页面索引（0 书架 / 1 发现 / 2 订阅 / 3 首页 / 4 我的）
    pub tab: i32,
    /// 阅读页是独立全屏页面，不占底栏页签
    pub reader_open: bool,
    pub overlay_open: bool,
    pub show_home: bool,
    pub last_back_at: Option<Instant>,
}

impl Default for NavState {
    fn default() -> Self {
        Self {
            tab: TAB_SHELF,
            reader_open: false,
            overlay_open: false,
            show_home: true,
            last_back_at: None,
        }
    }
}

impl NavState {
    /// 返回手势规则：
    /// 1) 浮层打开 → 只关浮层；
    /// 2) 阅读页 → 首次拦截提示，2.5 秒内再按回书架（不退出 App）；
    /// 3) 其它页签 → 回书架；
    /// 4) 书架 → 不拦截（退出）。
    pub fn on_back(&mut self, now: Instant) -> BackAction {
        if self.overlay_open {
            self.overlay_open = false;
            return BackAction::CloseOverlay;
        }
        if self.reader_open {
            let within_window = self
                .last_back_at
                .map(|t| {
                    now.duration_since(t)
                        <= std::time::Duration::from_millis(BACK_CONFIRM_WINDOW_MS)
                })
                .unwrap_or(false);
            if within_window {
                self.reader_open = false;
                self.tab = TAB_SHELF;
                self.last_back_at = None;
                return BackAction::GoShelf;
            }
            self.last_back_at = Some(now);
            return BackAction::InterceptAndHint;
        }
        if self.tab != TAB_SHELF {
            self.tab = TAB_SHELF;
            self.last_back_at = None;
            return BackAction::GoShelf;
        }
        BackAction::Exit
    }

    /// 切换主页面；隐藏首页时强制 home 回退到书架（非法值同样回退）。
    pub fn set_tab(&mut self, tab: i32) {
        let mut target = if (TAB_SHELF..=TAB_MINE).contains(&tab) {
            tab
        } else {
            TAB_SHELF
        };
        if target == TAB_HOME && !self.show_home {
            target = TAB_SHELF;
        }
        if target != self.tab {
            self.tab = target;
            self.last_back_at = None;
        } else {
            self.tab = target;
        }
    }

    /// 更新「显示首页」；关闭时若正停留在首页则回退书架。
    pub fn set_show_home(&mut self, show: bool) {
        self.show_home = show;
        if !show && self.tab == TAB_HOME {
            self.tab = TAB_SHELF;
            self.last_back_at = None;
        }
    }
}

// ── 阅读会话（ReadingService 包装，供 UI 层逐页取图）────────────────────

pub struct ReaderSession {
    service: ReadingService,
}

impl ReaderSession {
    /// 打开本地书并恢复上次进度；`book.local_path` 必须指向可读 TXT。
    pub fn open(db_path: &Path, book: &Book, theme: RenderTheme) -> Result<Self, String> {
        let book_id = book.id.ok_or_else(|| "书籍缺少 id".to_string())?;
        let local_path = book
            .local_path
            .as_deref()
            .ok_or_else(|| "当前仅支持本地 TXT 书（缺少 local_path）".to_string())?;
        let source = LocalBookSource::open(local_path, &LocalOpenOptions::default())
            .map_err(|e| format!("打开本地书失败：{e}"))?;
        let store = Storage::open(db_path).map_err(|e| format!("打开进度数据库失败：{e}"))?;
        let config = ReaderConfig::new(book_id, &book.name)
            .with_device_id(DEVICE_ID)
            .with_theme(theme)
            .with_layout(LayoutOptions::default());
        let mut service = ReadingService::new(FONT_DATA, Box::new(source), config, Box::new(store))
            .map_err(|e| format!("初始化阅读服务失败：{e}"))?;
        service
            .open_resumed()
            .map_err(|e| format!("恢复阅读进度失败：{e}"))?;
        Ok(Self { service })
    }

    /// 打开在线书：先持久化书籍与目录（保证进度/正文缓存有 book_id），再装配在线章节源。
    pub fn open_online(
        db_path: &Path,
        mut opened: OpenedBook,
        theme: RenderTheme,
    ) -> Result<Self, String> {
        let store = Storage::open(db_path).map_err(|e| format!("打开进度数据库失败：{e}"))?;
        let book_id = match opened.book.id {
            Some(id) => id,
            None => persist_opened_book(&store, &mut opened)?,
        };
        let source = OnlineChapterSource {
            engine: online_engine()?,
            source: opened.source.clone(),
            book_url: opened.book.book_url.clone(),
            book_id,
            db_path: db_path.to_path_buf(),
            chapters: opened.chapters.clone(),
            options: opened.chapter_options.clone(),
            memory: Mutex::new(HashMap::new()),
        };
        let config = ReaderConfig::new(book_id, &opened.book.name)
            .with_device_id(DEVICE_ID)
            .with_theme(theme)
            .with_layout(LayoutOptions::default());
        let mut service = ReadingService::new(FONT_DATA, Box::new(source), config, Box::new(store))
            .map_err(|e| format!("初始化阅读服务失败：{e}"))?;
        service
            .open_resumed()
            .map_err(|e| format!("打开在线章节失败：{e}"))?;
        Ok(Self { service })
    }

    pub fn view_model(&self) -> Option<ReaderViewModel> {
        self.service.view_model()
    }

    /// 渲染当前页为 RGBA8 页图（命中缓存时不重复光栅）。
    pub fn render_current(&mut self) -> Result<PageFrame, String> {
        let vm = self
            .service
            .view_model()
            .ok_or_else(|| "当前没有打开的章节".to_string())?;
        let rendered = self
            .service
            .render_page(vm.page)
            .map_err(|e| format!("渲染第 {} 页失败：{e}", vm.page + 1))?;
        Ok(rendered.frame)
    }

    pub fn next_page(&mut self) -> Result<bool, String> {
        match self
            .service
            .next_page()
            .map_err(|e| format!("翻页失败：{e}"))?
        {
            Some(_) => Ok(true),
            None => self.next_chapter(),
        }
    }

    pub fn prev_page(&mut self) -> Result<bool, String> {
        match self
            .service
            .prev_page()
            .map_err(|e| format!("翻页失败：{e}"))?
        {
            Some(_) => Ok(true),
            None => self.prev_chapter(),
        }
    }

    pub fn next_chapter(&mut self) -> Result<bool, String> {
        let Some(vm) = self.service.view_model() else {
            return Ok(false);
        };
        if vm.chapter_idx + 1 >= vm.chapter_count {
            return Ok(false);
        }
        self.service
            .open_chapter(vm.chapter_idx + 1, 0)
            .map_err(|e| format!("打开下一章失败：{e}"))?;
        Ok(true)
    }

    pub fn prev_chapter(&mut self) -> Result<bool, String> {
        let Some(vm) = self.service.view_model() else {
            return Ok(false);
        };
        if vm.chapter_idx == 0 {
            return Ok(false);
        }
        self.service
            .open_chapter(vm.chapter_idx - 1, usize::MAX)
            .map_err(|e| format!("打开上一章失败：{e}"))?;
        Ok(true)
    }

    pub fn set_theme(&mut self, theme: RenderTheme) {
        self.service.set_theme(theme);
    }

    /// 应用排版参数并即时重排；保持当前章节与字符偏移。
    pub fn apply_layout(&mut self, options: LayoutOptions) -> Result<(), String> {
        self.service
            .set_layout_options(options)
            .map(|_| ())
            .map_err(|e| format!("应用排版失败：{e}"))
    }

    /// 跳到指定章节的字符偏移（目录、书签、书内搜索结果共用）。
    pub fn open_at(&mut self, chapter_idx: usize, char_offset: usize) -> Result<bool, String> {
        let Some(vm) = self.service.view_model() else {
            return Ok(false);
        };
        if chapter_idx >= vm.chapter_count {
            return Ok(false);
        }
        self.service
            .open_chapter(chapter_idx, char_offset)
            .map_err(|e| format!("打开章节失败：{e}"))?;
        Ok(true)
    }

    /// 书内搜索（最多扫描 max_chapters 章，避免在线书一次触发太多网络请求）。
    pub fn search_book(
        &self,
        query: &str,
        max_chapters: usize,
        max_results: usize,
    ) -> Result<Vec<BookSearchHit>, String> {
        self.service
            .search_book(query, max_chapters, max_results)
            .map_err(|e| format!("书内搜索失败：{e}"))
    }

    pub fn tick_progress(&mut self) {
        let _ = self.service.tick_progress();
    }

    pub fn flush_progress(&mut self) {
        let _ = self.service.flush_progress();
    }

    pub fn shutdown(self) {
        let _ = self.service.shutdown();
    }
}


// ── T30/T31：发现 v2 与书源管理 v2 服务层 ─────────────────────────────────

pub const SEARCH_FAILURES_KEY: &str = "source_search_failures";
pub const EXPLORE_FAILURES_KEY: &str = "source_explore_failures";
pub const SOURCE_SORT_KEY: &str = "source_sort_mode";
pub const DISCOVER_FILTER_KEY: &str = "discover_filter";

pub const DISCOVER_FILTERS: [(&str, &str); 8] = [
    ("all", "全部"),
    ("login", "登录书源 🔒"),
    ("explore-empty", "发现规则为空"),
    ("explore-fail", "发现失效"),
    ("fast", "快速书源 ⚡"),
    ("video", "视频"),
    ("search-empty", "搜索链接规则为空"),
    ("search-fail", "搜索失效"),
];

pub const SOURCE_FILTERS: [(&str, &str); 6] = [
    ("all", "全部"),
    ("enabled", "已启用"),
    ("disabled", "已停用"),
    ("search", "搜索可用"),
    ("explore", "发现可用"),
    ("bad", "异常"),
];

pub const SOURCE_SORTS: [(&str, &str); 5] = [
    ("manual", "手动排序"),
    ("smart", "智能排序"),
    ("name", "名称"),
    ("url", "地址"),
    ("updated", "更新时间"),
];

fn load_url_set(storage: &Storage, key: &str) -> std::collections::HashSet<String> {
    storage
        .get_setting(key)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .map(|v| v.into_iter().collect())
        .unwrap_or_default()
}

pub fn load_failure_sets(
    storage: &Storage,
) -> (std::collections::HashSet<String>, std::collections::HashSet<String>) {
    (
        load_url_set(storage, SEARCH_FAILURES_KEY),
        load_url_set(storage, EXPLORE_FAILURES_KEY),
    )
}

pub fn save_failure_set(storage: &Storage, key: &str, set: &std::collections::HashSet<String>) {
    let mut v: Vec<String> = set.iter().cloned().collect();
    v.sort();
    let _ = storage.set_setting(key, &serde_json::to_string(&v).unwrap_or_else(|_| "[]".into()));
}

pub fn load_source_sort(storage: &Storage) -> String {
    storage
        .get_setting(SOURCE_SORT_KEY)
        .ok()
        .flatten()
        .filter(|v| SOURCE_SORTS.iter().any(|(k, _)| k == v))
        .unwrap_or_else(|| "manual".to_string())
}

pub fn save_source_sort(storage: &Storage, mode: &str) -> Result<(), String> {
    if !SOURCE_SORTS.iter().any(|(k, _)| *k == mode) {
        return Err("不支持的排序方式".to_string());
    }
    storage
        .set_setting(SOURCE_SORT_KEY, mode)
        .map_err(|e| format!("保存排序方式失败：{e}"))
}

pub fn load_discover_filter(storage: &Storage) -> String {
    storage
        .get_setting(DISCOVER_FILTER_KEY)
        .ok()
        .flatten()
        .filter(|v| DISCOVER_FILTERS.iter().any(|(k, _)| k == v))
        .unwrap_or_else(|| "all".to_string())
}

pub fn save_discover_filter(storage: &Storage, filter: &str) -> Result<(), String> {
    if !DISCOVER_FILTERS.iter().any(|(k, _)| *k == filter) {
        return Err("不支持的筛选条件".to_string());
    }
    storage
        .set_setting(DISCOVER_FILTER_KEY, filter)
        .map_err(|e| format!("保存发现筛选失败：{e}"))
}

pub fn discover_filter_label(filter: &str) -> &'static str {
    DISCOVER_FILTERS
        .iter()
        .find(|(k, _)| *k == filter)
        .map(|(_, label)| *label)
        .unwrap_or("全部")
}

#[derive(Clone, Debug, Default)]
struct SourceFlags {
    login: bool,
    has_search: bool,
    has_explore: bool,
    search_failed: bool,
    explore_failed: bool,
    fast: bool,
    video: bool,
    placeholder: bool,
}

fn source_has_search(s: &BookSource) -> bool {
    s.search_url.as_deref().map(|u| !u.trim().is_empty()).unwrap_or(false)
        && search_rules_ready(&s.rule_search_json)
}

fn source_explore_dynamic(s: &BookSource) -> bool {
    let raw = s.explore_url.as_deref().unwrap_or("").trim();
    raw.starts_with("@js:") || (raw.starts_with("<js>") && raw.ends_with("</js>"))
}

fn source_has_explore(s: &BookSource) -> bool {
    let raw = s.explore_url.as_deref().unwrap_or("").trim();
    if raw.is_empty() {
        return false;
    }
    source_explore_dynamic(s) || !xy_source::parse_explore_entries(raw).is_empty()
}

fn source_flags(
    s: &BookSource,
    search_failed: &std::collections::HashSet<String>,
    explore_failed: &std::collections::HashSet<String>,
) -> SourceFlags {
    let hay = format!(
        "{} {} {} {}",
        s.name,
        s.group_name.clone().unwrap_or_default(),
        s.comment.clone().unwrap_or_default(),
        s.url
    );
    SourceFlags {
        login: s.login_url.as_deref().map(|v| !v.trim().is_empty()).unwrap_or(false)
            || s.login_ui.as_deref().map(|v| !v.trim().is_empty()).unwrap_or(false)
            || s.enabled_cookie_jar,
        has_search: source_has_search(s),
        has_explore: source_has_explore(s),
        search_failed: search_failed.contains(&s.url),
        explore_failed: explore_failed.contains(&s.url),
        fast: hay.contains("快速书源") || hay.contains("⚡"),
        video: s.source_type != 0 || hay.to_lowercase().contains("视频") || hay.to_lowercase().contains("video"),
        placeholder: s.url.contains("example.invalid"),
    }
}

fn source_badges(s: &BookSource, f: &SourceFlags) -> Vec<String> {
    let mut tags = vec![if s.enabled { "已启用" } else { "已停用" }.to_string()];
    if f.login {
        tags.push("登录".to_string());
    }
    if f.fast {
        tags.push("快速".to_string());
    }
    if f.video {
        tags.push("视频".to_string());
    }
    if !f.has_search {
        tags.push("无搜索规则".to_string());
    }
    if !f.has_explore {
        tags.push("无发现规则".to_string());
    }
    if f.search_failed {
        tags.push("搜索失效".to_string());
    }
    if f.explore_failed {
        tags.push("发现失效".to_string());
    }
    if f.placeholder {
        tags.push("占位源".to_string());
    }
    tags
}

fn ensure_trailing_tags(subtitle: &str, tags: &[String]) -> String {
    let base = subtitle
        .split(" · ")
        .filter(|part| !tags.iter().any(|t| t == part))
        .collect::<Vec<_>>()
        .join(" · ");
    format!("{} · {}", base, tags.join(" / "))
}

/// 书源管理 v2：按筛选条件与排序返回列表。
pub fn load_source_items_filtered(
    storage: &Storage,
    filter: &str,
    sort_mode: &str,
    search_failed: &std::collections::HashSet<String>,
    explore_failed: &std::collections::HashSet<String>,
) -> Vec<SourceItemView> {
    let mut list = match storage.list_book_sources(false) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    match sort_mode {
        "name" => list.sort_by(|a, b| a.name.cmp(&b.name)),
        "url" => list.sort_by(|a, b| a.url.cmp(&b.url)),
        "updated" => list.sort_by(|a, b| b.last_update_time.cmp(&a.last_update_time)),
        "smart" => list.sort_by(|a, b| {
            let aa = source_flags(a, search_failed, explore_failed);
            let bb = source_flags(b, search_failed, explore_failed);
            let score = |enabled: bool, ok: bool| (if ok { 0 } else { 2 }) + if enabled { 0 } else { 1 };
            score(a.enabled, aa.has_search && !aa.search_failed)
                .cmp(&score(b.enabled, bb.has_search && !bb.search_failed))
                .then_with(|| a.name.cmp(&b.name))
        }),
        _ => {}
    }
    list.into_iter()
        .filter_map(|s| {
            let f = source_flags(&s, search_failed, explore_failed);
            let keep = match filter {
                "enabled" => s.enabled,
                "disabled" => !s.enabled,
                "search" => f.has_search && !f.search_failed,
                "explore" => f.has_explore && !f.explore_failed,
                "bad" => !f.has_search || f.placeholder,
                _ => true,
            };
            if !keep {
                return None;
            }
            let group = s
                .group_name
                .as_deref()
                .map(str::trim)
                .filter(|g| !g.is_empty())
                .unwrap_or("未分组")
                .to_string();
            let tags = source_badges(&s, &f);
            // 列表卡片只展示分组与状态标签，完整地址留在书源详情
            let subtitle = format!("{} · {}", group, tags.join(" / "));
            Some(SourceItemView {
                url: s.url.clone(),
                name: if s.name.trim().is_empty() { s.url.clone() } else { s.name.clone() },
                subtitle,
                enabled: s.enabled,
                group,
                tags: tags.join(" / "),
            })
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExploreCategoryView {
    pub idx: i64,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExploreSourceView {
    pub url: String,
    pub name: String,
    pub subtitle: String,
    pub badges: String,
    pub enabled: bool,
    pub failed: bool,
    pub categories: Vec<ExploreCategoryView>,
}

/// 发现页来源列表：默认只列有发现配置的书源；空规则筛选单独列出无配置源。
pub fn load_explore_sources(
    storage: &Storage,
    filter: &str,
    search_failed: &std::collections::HashSet<String>,
    explore_failed: &std::collections::HashSet<String>,
) -> Vec<ExploreSourceView> {
    let list = match storage.list_book_sources(false) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for s in list {
        let f = source_flags(&s, search_failed, explore_failed);
        if filter != "explore-empty" && !f.has_explore {
            continue;
        }
        let keep = match filter {
            "login" => f.login,
            "explore-empty" => !f.has_explore,
            "explore-fail" => f.explore_failed,
            "fast" => f.fast,
            "video" => f.video,
            "search-empty" => !f.has_search,
            "search-fail" => f.search_failed,
            _ => true,
        };
        if !keep {
            continue;
        }
        let raw = s.explore_url.as_deref().unwrap_or("");
        let categories: Vec<ExploreCategoryView> = if source_explore_dynamic(&s) {
            vec![ExploreCategoryView { idx: 0, title: "发现列表".to_string() }]
        } else {
            xy_source::parse_explore_entries(raw)
                .into_iter()
                .enumerate()
                .map(|(i, e)| ExploreCategoryView {
                    idx: i as i64,
                    title: if e.title.trim().is_empty() {
                        format!("分类 {}", i + 1)
                    } else {
                        e.title.trim().to_string()
                    },
                })
                .collect()
        };
        let group = s
            .group_name
            .as_deref()
            .map(str::trim)
            .filter(|g| !g.is_empty())
            .unwrap_or("未分组");
        let cat_text = if categories.is_empty() {
            "0 个分类".to_string()
        } else {
            format!("{} 个分类", categories.len())
        };
        let mut badges = Vec::new();
        badges.push(if s.enabled { "已启用".to_string() } else { "已停用".to_string() });
        if f.explore_failed {
            badges.push("发现失效".to_string());
        }
        if f.login {
            badges.push("登录".to_string());
        }
        if f.fast {
            badges.push("快速".to_string());
        }
        if f.video {
            badges.push("视频".to_string());
        }
        out.push(ExploreSourceView {
            url: s.url.clone(),
            name: if s.name.trim().is_empty() { s.url.clone() } else { s.name.clone() },
            subtitle: format!("{} · {} · {}", group, cat_text, if s.enabled { "已启用" } else { "已停用" }),
            badges: badges.join(" / "),
            enabled: s.enabled,
            failed: f.explore_failed,
            categories,
        });
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExploreReport {
    pub items: Vec<SearchItemView>,
    pub message: String,
    pub has_more: bool,
}

/// 后台线程执行：抓取某书源某发现分类的第 page 页（1 起）。
pub fn fetch_explore_page(
    storage: &Storage,
    source_url: &str,
    entry_index: i64,
    page: i64,
    cancel: CancelToken,
) -> Result<ExploreReport, String> {
    let source = find_source(storage, source_url)?;
    if !source_has_explore(&source) {
        return Err("该书源没有可用的发现规则".to_string());
    }
    let engine = online_engine()?;
    let outcome = engine
        .explore(&source, page.max(1), entry_index.max(0) as usize, cancel)
        .map_err(|e| format!("加载发现列表失败：{}", friendly_error(&e)))?;
    let source_name = if source.name.trim().is_empty() { source.url.clone() } else { source.name.clone() };
    let items: Vec<SearchItemView> = outcome
        .items
        .into_iter()
        .map(|item| {
            let author = if item.author.trim().is_empty() { "未知作者".to_string() } else { item.author.trim().to_string() };
            let extra = item
                .latest_chapter_title
                .filter(|v| !v.trim().is_empty())
                .or(item.kind)
                .unwrap_or_default();
            SearchItemView {
                title: item.name,
                subtitle: if extra.is_empty() {
                    format!("{} · {}", author, source_name)
                } else {
                    format!("{} · {}", author, extra)
                },
                book_url: item.book_url,
                source_url: source.url.clone(),
                source_name: source_name.clone(),
                intro: item.intro.unwrap_or_default(),
            }
        })
        .collect();
    let count = items.len();
    let has_more = count >= 12 && page < 3;
    let message = if count == 0 {
        "本页没有书籍".to_string()
    } else {
        format!("第 {} 页 · 共 {} 本", page.max(1), count)
    };
    Ok(ExploreReport { items, message, has_more })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceDetailView {
    pub url: String,
    pub name: String,
    pub group: String,
    pub enabled: bool,
    pub summary: String,
    pub badges: String,
    pub search_url: String,
    pub explore_url: String,
    pub raw_json: String,
}

pub fn load_source_detail(
    storage: &Storage,
    url: &str,
    search_failed: &std::collections::HashSet<String>,
    explore_failed: &std::collections::HashSet<String>,
) -> Result<SourceDetailView, String> {
    let s = storage
        .get_book_source(url)
        .map_err(|e| format!("读取书源失败：{e}"))?
        .ok_or_else(|| "书源不存在或已被删除".to_string())?;
    let f = source_flags(&s, search_failed, explore_failed);
    let tags = source_badges(&s, &f);
    let group = s
        .group_name
        .as_deref()
        .map(str::trim)
        .filter(|g| !g.is_empty())
        .unwrap_or("未分组")
        .to_string();
    let cat_count = if source_explore_dynamic(&s) {
        1
    } else {
        xy_source::parse_explore_entries(s.explore_url.as_deref().unwrap_or("")).len()
    };
    let summary = format!(
        "域名：{}\n分组：{}\n状态：{}\n搜索规则：{}\n发现规则：{}",
        s.url,
        group,
        if s.enabled { "已启用" } else { "已停用" },
        if f.has_search {
            if f.search_failed { "规则可用（最近搜索失败）" } else { "可用" }
        } else {
            "未配置或缺少必要字段"
        },
        if f.has_explore {
            if f.explore_failed {
                format!("{} 个分类（最近加载失败）", cat_count)
            } else {
                format!("{} 个分类", cat_count)
            }
        } else {
            "未配置".to_string()
        }
    );
    Ok(SourceDetailView {
        url: s.url.clone(),
        name: if s.name.trim().is_empty() { s.url.clone() } else { s.name.clone() },
        group,
        enabled: s.enabled,
        summary,
        badges: tags.join(" / "),
        search_url: s.search_url.clone().unwrap_or_default(),
        explore_url: s.explore_url.clone().unwrap_or_default(),
        raw_json: if s.raw_json.trim().is_empty() {
            storage
                .export_book_sources_json()
                .ok()
                .and_then(|j| serde_json::from_str::<Value>(&j).ok())
                .and_then(|v| v.as_array().and_then(|a| {
                    a.iter().find(|x| x.get("bookSourceUrl").and_then(|u| u.as_str()) == Some(url)).cloned()
                }))
                .and_then(|v| serde_json::to_string_pretty(&v).ok())
                .unwrap_or_else(|| "{}".to_string())
        } else {
            serde_json::from_str::<Value>(&s.raw_json)
                .ok()
                .and_then(|v| serde_json::to_string_pretty(&v).ok())
                .unwrap_or_else(|| s.raw_json.clone())
        },
    })
}

/// 校验高级编辑中的单条书源 JSON，返回解析后的书源（不写库）。
pub fn parse_source_json_for_edit(json: &str) -> Result<BookSource, String> {
    let text = json.trim().trim_start_matches('\u{feff}');
    if text.is_empty() {
        return Err("JSON 不能为空".to_string());
    }
    let v: Value = serde_json::from_str(text).map_err(|e| format!("JSON 语法错误：{e}"))?;
    if !v.is_object() {
        return Err("需要单条书源 JSON 对象（以 { 开头）".to_string());
    }
    xy_storage::parse_legado_source(&v).map_err(|e| format!("规则校验失败：{}", friendly_error(&e)))
}

/// 保存 S24 高级编辑的 JSON；url 改变时删除旧 url 记录，避免残留两条。
pub fn save_source_json(storage: &Storage, original_url: &str, json: &str) -> Result<String, String> {
    let src = parse_source_json_for_edit(json)?;
    if !original_url.trim().is_empty()
        && original_url != src.url
        && storage
            .get_book_source(&src.url)
            .map_err(|e| format!("检查书源地址失败：{e}"))?
            .is_some()
    {
        return Err(format!("目标地址已存在其他书源：{}", src.url));
    }
    storage
        .upsert_book_source(&src)
        .map_err(|e| format!("保存书源失败：{e}"))?;
    if !original_url.trim().is_empty() && original_url != src.url {
        let _ = storage.delete_book_source(original_url);
    }
    let (enabled, total) = source_counts(storage);
    Ok(format!(
        "已保存书源「{}」；当前启用 {} / 共 {}",
        if src.name.trim().is_empty() { &src.url } else { &src.name },
        enabled,
        total
    ))
}

pub fn set_sources_enabled_batch(
    storage: &Storage,
    urls: &[String],
    enabled: bool,
) -> Result<String, String> {
    if urls.is_empty() {
        return Err("当前筛选结果为空，没有可操作的书源".to_string());
    }
    let mut changed = 0usize;
    for url in urls {
        changed += storage
            .set_book_source_enabled(url, enabled)
            .map_err(|e| format!("批量更新书源失败：{e}"))?;
    }
    let (enabled_count, total) = source_counts(storage);
    Ok(format!(
        "已批量{} {} 条书源；当前启用 {} / 共 {}",
        if enabled { "启用" } else { "停用" },
        changed,
        enabled_count,
        total
    ))
}

pub fn clean_invalid_sources(
    storage: &Storage,
    search_failed: &std::collections::HashSet<String>,
    explore_failed: &std::collections::HashSet<String>,
) -> Result<String, String> {
    let list = storage
        .list_book_sources(false)
        .map_err(|e| format!("读取书源失败：{e}"))?;
    let targets: Vec<String> = list
        .into_iter()
        .filter(|s| {
            search_failed.contains(&s.url)
                && explore_failed.contains(&s.url)
                && !s.url.contains("example.invalid")
        })
        .map(|s| s.url)
        .collect();
    if targets.is_empty() {
        return Ok("没有同时搜索失效且发现失效的书源".to_string());
    }
    let mut removed = 0usize;
    for url in &targets {
        removed += storage
            .delete_book_source(url)
            .map_err(|e| format!("清理书源失败：{e}"))?;
    }
    let (enabled, total) = source_counts(storage);
    Ok(format!(
        "已清理 {} 条搜索与发现均失效的书源；当前启用 {} / 共 {}",
        removed, enabled, total
    ))
}

pub fn rename_source_group(storage: &Storage, old: &str, new: &str) -> Result<String, String> {
    let old = old.trim();
    if old.is_empty() {
        return Err("请输入要重命名的原分组名".to_string());
    }
    let new = new.trim();
    let list = storage
        .list_book_sources(false)
        .map_err(|e| format!("读取书源失败：{e}"))?;
    let mut changed = 0usize;
    for mut s in list {
        let g = s.group_name.as_deref().unwrap_or("").trim();
        if g == old {
            s.group_name = if new.is_empty() { None } else { Some(new.to_string()) };
            storage
                .upsert_book_source(&s)
                .map_err(|e| format!("更新分组失败：{e}"))?;
            changed += 1;
        }
    }
    if changed == 0 {
        return Err(format!("未找到分组「{}」中的书源", old));
    }
    Ok(format!(
        "已将 {} 条书源从「{}」改到「{}」",
        changed,
        old,
        if new.is_empty() { "未分组" } else { new }
    ))
}

pub fn source_urls_for_filter(
    storage: &Storage,
    filter: &str,
    search_failed: &std::collections::HashSet<String>,
    explore_failed: &std::collections::HashSet<String>,
) -> Vec<String> {
    load_source_items_filtered(storage, filter, "manual", search_failed, explore_failed)
        .into_iter()
        .map(|s| s.url)
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceTestOutcome {
    pub ok: bool,
    pub message: String,
    pub book_url: Option<String>,
    pub chapter_url: Option<String>,
}

fn first_book_from_search(
    engine: &SourceEngine,
    source: &BookSource,
    keyword: &str,
) -> Result<(String, String, String), String> {
    let out = engine
        .search_with_fallback(source, keyword, &[], 1, CancelToken::new())
        .map_err(|e| format!("搜索失败：{}", friendly_error(&e)))?;
    let first = out
        .items
        .into_iter()
        .next()
        .ok_or_else(|| "搜索未返回任何书籍".to_string())?;
    Ok((first.book_url, first.name, first.author))
}

/// 逐阶段测试：search / explore / detail / toc / content。
/// `book_url`、`chapter_url` 可复用上一次成功结果；缺失时自动先搜索/发现再继续。
pub fn test_source_stage(
    storage: &Storage,
    source_url: &str,
    stage: &str,
    keyword: &str,
    book_url: Option<&str>,
    chapter_url: Option<&str>,
) -> Result<SourceTestOutcome, String> {
    let source = find_source(storage, source_url)?;
    let engine = online_engine()?;
    let key = if keyword.trim().is_empty() { "我" } else { keyword.trim() };
    match stage {
        "search" => {
            let out = engine
                .search_with_fallback(&source, key, &[], 1, CancelToken::new())
                .map_err(|e| format!("搜索失败：{}", friendly_error(&e)))?;
            let first = out.items.first();
            Ok(SourceTestOutcome {
                ok: true,
                message: format!("搜索成功：关键词「{}」，返回 {} 条", key, out.items.len()),
                book_url: first.map(|b| b.book_url.clone()),
                chapter_url: None,
            })
        }
        "explore" => {
            if !source_has_explore(&source) {
                return Ok(SourceTestOutcome {
                    ok: false,
                    message: "发现失败：书源未配置 exploreUrl 或无可解析分类".to_string(),
                    book_url: None,
                    chapter_url: None,
                });
            }
            match engine.explore(&source, 1, 0, CancelToken::new()) {
                Ok(out) => Ok(SourceTestOutcome {
                    ok: true,
                    message: format!("发现成功：首分类返回 {} 条", out.items.len()),
                    book_url: out.items.first().map(|b| b.book_url.clone()),
                    chapter_url: None,
                }),
                Err(e) => Ok(SourceTestOutcome {
                    ok: false,
                    message: format!("发现失败：{}", friendly_error(&e)),
                    book_url: None,
                    chapter_url: None,
                }),
            }
        }
        "detail" => {
            let (target, name, author) = match book_url.filter(|v| !v.trim().is_empty()) {
                Some(u) => (u.to_string(), String::new(), String::new()),
                None => first_book_from_search(&engine, &source, key).map_err(|e| {
                    format!("需要先成功搜索或发现获取书籍后才能测试详情：{e}")
                })?,
            };
            match engine.detail(&source, &target, CancelToken::new()) {
                Ok(out) => Ok(SourceTestOutcome {
                    ok: true,
                    message: format!(
                        "详情成功：{} / {}",
                        if out.book.name.is_empty() { name.as_str() } else { out.book.name.as_str() },
                        if out.book.author.is_empty() { author.as_str() } else { out.book.author.as_str() }
                    ),
                    book_url: Some(out.book.book_url.clone()),
                    chapter_url: None,
                }),
                Err(e) => Ok(SourceTestOutcome {
                    ok: false,
                    message: format!("详情失败：{}", friendly_error(&e)),
                    book_url: Some(target),
                    chapter_url: None,
                }),
            }
        }
        "toc" => {
            let (target, _name, _author) = match book_url.filter(|v| !v.trim().is_empty()) {
                Some(u) => (u.to_string(), String::new(), String::new()),
                None => first_book_from_search(&engine, &source, key)
                    .map_err(|e| format!("需要先成功搜索/发现获取书籍后才能测试目录：{e}"))?,
            };
            let detail = engine
                .detail(&source, &target, CancelToken::new())
                .map_err(|e| format!("加载详情失败（目录测试前）：{}", friendly_error(&e)))?;
            match engine.toc(&source, &detail.book.book_url, Some(&detail.toc_url), CancelToken::new()) {
                Ok(out) => Ok(SourceTestOutcome {
                    ok: true,
                    message: format!("目录成功：共 {} 章", out.chapters.len()),
                    book_url: Some(detail.book.book_url.clone()),
                    chapter_url: out.chapters.first().map(|c| c.url.clone()),
                }),
                Err(e) => Ok(SourceTestOutcome {
                    ok: false,
                    message: format!("目录失败：{}", friendly_error(&e)),
                    book_url: Some(detail.book.book_url.clone()),
                    chapter_url: None,
                }),
            }
        }
        "content" => {
            let (target, _name, _author) = match book_url.filter(|v| !v.trim().is_empty()) {
                Some(u) => (u.to_string(), String::new(), String::new()),
                None => first_book_from_search(&engine, &source, key)
                    .map_err(|e| format!("需要先成功搜索/发现获取书籍后才能测试正文：{e}"))?,
            };
            let detail = engine
                .detail(&source, &target, CancelToken::new())
                .map_err(|e| format!("加载详情失败（正文测试前）：{}", friendly_error(&e)))?;
            let toc = engine
                .toc(&source, &detail.book.book_url, Some(&detail.toc_url), CancelToken::new())
                .map_err(|e| format!("加载目录失败（正文测试前）：{}", friendly_error(&e)))?;
            let ch = toc
                .chapters
                .first()
                .ok_or_else(|| "目录为空，无法测试正文".to_string())?;
            let ch_url = chapter_url
                .filter(|v| !v.trim().is_empty())
                .map(|v| v.to_string())
                .unwrap_or_else(|| ch.url.clone());
            let opts = toc.chapter_options.first();
            match engine.content(&source, &detail.book.book_url, &ch_url, &ch.title, opts, CancelToken::new()) {
                Ok(out) => Ok(SourceTestOutcome {
                    ok: true,
                    message: format!("正文成功：《{}》{} 字", out.title, out.content.chars().count()),
                    book_url: Some(detail.book.book_url.clone()),
                    chapter_url: Some(ch_url),
                }),
                Err(e) => Ok(SourceTestOutcome {
                    ok: false,
                    message: format!("正文失败：{}", friendly_error(&e)),
                    book_url: Some(detail.book.book_url.clone()),
                    chapter_url: Some(ch_url),
                }),
            }
        }
        other => Err(format!("未知测试阶段：{other}")),
    }
}

/// 网络导入：抓取 URL 文本并解析导入 Legado JSON。
pub fn import_sources_from_network(storage: &Storage, url: &str) -> Result<ImportReport, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("请输入书源 JSON 的网络地址".to_string());
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("请输入以 http:// 或 https:// 开头的地址".to_string());
    }
    let client = xy_net::HttpClient::permissive().map_err(|e| format!("初始化网络客户端失败：{e}"))?;
    let resp = client
        .fetch(&xy_net::HttpRequest::get(url).timeout_secs(20))
        .map_err(|e| format!("下载书源失败：{e}"))?;
    if !resp.is_success() {
        return Err(format!("下载书源失败：HTTP {}", resp.status));
    }
    import_sources_json(storage, &resp.text)
}


// ── 订阅服务（T32）────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeedRefreshSummary {
    pub feed_id: i64,
    pub title: String,
    pub added: usize,
    pub updated: usize,
    pub not_modified: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpmlImportReport {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub added: usize,
    pub errors: Vec<String>,
    pub titles: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeedRefreshBatch {
    pub ok: usize,
    pub failed: usize,
    pub added: usize,
    pub errors: Vec<String>,
}

pub fn normalize_feed_url(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("请输入 RSS / Atom 订阅地址".to_string());
    }
    let lower = s.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("订阅地址需以 http:// 或 https:// 开头".to_string());
    }
    Ok(s.to_string())
}

fn feed_status_for_error(e: &str) -> &'static str {
    if e.contains("解析") || e.contains("订阅") || e.contains("XML") || e.contains("根节点") {
        "parse_error"
    } else {
        "network_error"
    }
}

/// 抓取/刷新单个订阅并写入 SQLite；已有订阅保留原分组与文章已读/收藏。
pub fn fetch_feed_into(
    storage: &Storage,
    raw_url: &str,
    group: &str,
    keep_existing_group: bool,
    at: i64,
) -> Result<FeedRefreshSummary, String> {
    let url = normalize_feed_url(raw_url)?;
    let existing = storage
        .list_subscriptions()
        .map_err(|e| format!("读取订阅失败：{e}"))?
        .into_iter()
        .find(|s| s.url == url);
    let existing_id = existing.as_ref().map(|s| s.feed_id);
    let meta = match existing_id {
        Some(id) => storage.feed_fetch_meta(id).map_err(|e| format!("读取订阅状态失败：{e}"))?,
        None => None,
    };
    let mut req = xy_net::HttpRequest::get(url.clone()).timeout_secs(20);
    if let Some(m) = &meta {
        if !m.etag.trim().is_empty() {
            req = req.header("If-None-Match", m.etag.clone());
        }
        if !m.last_modified.trim().is_empty() {
            req = req.header("If-Modified-Since", m.last_modified.clone());
        }
    }
    let resp = match xy_net::fetch(&req) {
        Ok(r) => r,
        Err(e) => {
            let msg = format!("网络请求失败：{e}");
            if let Some(id) = existing_id {
                let _ = storage.record_feed_failure(id, "network_error", &msg, at);
            }
            return Err(msg);
        }
    };
    if resp.status == 304 {
        if let Some(id) = existing_id {
            let _ = storage.record_feed_failure(id, "ok", "", at);
            return Ok(FeedRefreshSummary {
                feed_id: id,
                title: existing.map(|s| s.title).unwrap_or_default(),
                added: 0,
                updated: 0,
                not_modified: true,
            });
        }
    }
    if !(200..300).contains(&resp.status) {
        let msg = format!("HTTP {}", resp.status);
        if let Some(id) = existing_id {
            let _ = storage.record_feed_failure(id, &format!("http_{}", resp.status), &msg, at);
        }
        return Err(format!("订阅返回 {msg}"));
    }
    let parsed = match xy_net::parse_feed(&resp.text) {
        Ok(p) => p,
        Err(e) => {
            let msg = e.to_string();
            if let Some(id) = existing_id {
                let _ = storage.record_feed_failure(id, "parse_error", &msg, at);
            }
            return Err(format!("订阅解析失败：{msg}"));
        }
    };
    let header = |name: &str| {
        resp.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
    };
    let etag = header("etag");
    let last_modified = header("last-modified");
    let articles: Vec<xy_storage::NewFeedArticle> = parsed
        .articles
        .iter()
        .map(|a| xy_storage::NewFeedArticle {
            guid: a.guid.clone(),
            url: a.url.clone(),
            title: a.title.clone(),
            author: a.author.clone(),
            published_at: a.published_at,
            summary: a.summary.clone(),
            content_html: a.content_html.clone(),
            content_text: a.content_text.clone(),
        })
        .collect();
    let res = storage
        .upsert_feed(
            &url,
            &parsed.title,
            &parsed.site_url,
            &parsed.description,
            group,
            &articles,
            at,
            etag.as_deref(),
            last_modified.as_deref(),
            keep_existing_group || existing_id.is_some(),
        )
        .map_err(|e| format!("保存订阅失败：{e}"))?;
    let title = storage
        .list_subscriptions()
        .ok()
        .and_then(|v| v.into_iter().find(|s| s.feed_id == res.feed_id).map(|s| s.title))
        .unwrap_or_else(|| url.clone());
    Ok(FeedRefreshSummary { feed_id: res.feed_id, title, added: res.added, updated: res.updated, not_modified: false })
}

/// 从 OPML XML 导入全部订阅；单个失败不影响其他条目，返回失败明细。
pub fn import_opml_into(storage: &Storage, xml: &str, at: i64) -> Result<OpmlImportReport, String> {
    let outlines = xy_net::parse_opml(xml).map_err(|e| format!("OPML 解析失败：{e}"))?;
    let mut report = OpmlImportReport { total: outlines.len(), ..Default::default() };
    for o in outlines {
        match fetch_feed_into(storage, &o.url, &o.group, false, at) {
            Ok(s) => {
                report.succeeded += 1;
                report.added += s.added;
                report.titles.push(s.title);
            }
            Err(e) => {
                report.failed += 1;
                report.errors.push(format!("{}：{}", o.title, e));
            }
        }
    }
    Ok(report)
}

/// 刷新全部已启用订阅；单个失败记录状态并继续。
pub fn refresh_all_feeds(storage: &Storage, at: i64) -> FeedRefreshBatch {
    let mut batch = FeedRefreshBatch::default();
    let list = match storage.list_subscriptions() {
        Ok(v) => v,
        Err(e) => {
            batch.failed = 1;
            batch.errors.push(format!("读取订阅失败：{e}"));
            return batch;
        }
    };
    for s in list.into_iter().filter(|s| s.enabled) {
        match fetch_feed_into(storage, &s.url, &s.group_name, true, at) {
            Ok(r) => {
                batch.ok += 1;
                batch.added += r.added;
            }
            Err(e) => {
                batch.failed += 1;
                batch.errors.push(format!("{}：{}", s.title, e));
            }
        }
    }
    batch
}

pub fn export_subscriptions_opml(storage: &Storage) -> Result<String, String> {
    let list = storage.list_subscriptions().map_err(|e| format!("读取订阅失败：{e}"))?;
    if list.is_empty() {
        return Err("还没有订阅源可导出".to_string());
    }
    let feeds: Vec<(String, String, String)> = list
        .into_iter()
        .map(|s| (s.title, s.url, s.group_name))
        .collect();
    Ok(xy_net::build_opml(&feeds))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn sample_book_registers_and_reads_with_reader_service() {
        let tmp = tempfile::tempdir().unwrap();
        let db = db_path(tmp.path());
        let storage = Storage::open(&db).unwrap();
        let id = ensure_sample_book(&storage, tmp.path()).unwrap();
        let book = storage.get_book(id).unwrap().unwrap();
        assert_eq!(book.name, "星阅示例书");
        assert_eq!(book.origin, xy_domain::BookOrigin::Local);
        assert_eq!(book.total_chapters, 3, "示例书应分为 3 章");
        assert!(book.local_path.is_some());

        let mut session = ReaderSession::open(&db, &book, RenderTheme::paper()).unwrap();
        let vm0 = session.view_model().unwrap();
        assert_eq!(vm0.book_id, id);
        assert_eq!(vm0.chapter_idx, 0);
        assert_eq!(vm0.chapter_count, 3);
        let frame = session.render_current().unwrap();
        assert_eq!((frame.width, frame.height), (1080, 2400));
        assert_eq!(frame.rgba.len(), 1080 * 2400 * 4);

        // 至少可以翻到下一页（示例书每章内容足够分页）
        assert!(session.next_page().unwrap(), "示例书第一章应可翻到下一页");
        let vm1 = session.view_model().unwrap();
        assert_ne!((vm1.chapter_idx, vm1.page), (vm0.chapter_idx, vm0.page));
        session.flush_progress();
        let saved = session.view_model().unwrap();
        session.shutdown();

        // 重新打开：open_resumed 恢复到上次页首锚点
        let resumed = ReaderSession::open(&db, &book, RenderTheme::paper()).unwrap();
        let vm_r = resumed.view_model().unwrap();
        assert_eq!(vm_r.anchor, saved.anchor);
        assert_eq!(vm_r.chapter_idx, vm1.chapter_idx);
        resumed.shutdown();
    }

    #[test]
    fn shelf_books_show_progress_after_reading() {
        let tmp = tempfile::tempdir().unwrap();
        let db = db_path(tmp.path());
        let storage = Storage::open(&db).unwrap();
        let id = ensure_sample_book(&storage, tmp.path()).unwrap();
        let before = load_shelf(&storage);
        assert_eq!(before.len(), 1);
        assert_eq!(before[0].id, id);
        assert_eq!(before[0].progress, "未读");

        let book = storage.get_book(id).unwrap().unwrap();
        let mut session = ReaderSession::open(&db, &book, RenderTheme::paper()).unwrap();
        assert!(session.next_page().unwrap());
        session.flush_progress();
        session.shutdown();

        let after = load_shelf(&storage);
        assert!(
            after[0].progress.starts_with("已读 "),
            "实际：{}",
            after[0].progress
        );
        assert!(after[0].subtitle.contains("本地 · 3 章"));
    }

    #[test]
    fn source_import_accepts_single_legado_object_and_reports_reason() {
        let storage = Storage::open_in_memory().unwrap();
        // 截图中的真实单源形态：单条对象 + emoji + null 字段
        let single = r#"{
            "bookSourceName": "⚡📂淘小说书城",
            "bookSourceGroup": "通常书源📂,快速书源⚡",
            "bookSourceUrl": "http://betam.taoyuewenhua.com",
            "bookSourceType": 0,
            "bookUrlPattern": null,
            "customOrder": 164,
            "enabled": true,
            "enabledExplore": true,
            "searchUrl": "/search?q={{key}}",
            "ruleSearch": {"bookList": ".book", "name": "h3@text", "author": ".author@text", "bookUrl": "a@href"}
        }"#;
        let report = import_sources_json(&storage, single).unwrap();
        assert_eq!(report.added, 1);
        assert_eq!(report.total, 1);
        assert_eq!(report.enabled, 1);
        let sources = storage.list_book_sources(true).unwrap();
        assert_eq!(sources[0].name, "⚡📂淘小说书城");
        assert_eq!(sources[0].book_url_pattern, None);

        // {"bookSource": {...}} 单对象包装同样支持
        let wrapped = r#"{"bookSource":{"bookSourceUrl":"https://wrapped.example","bookSourceName":"包装源"}}"#;
        let report2 = import_sources_json(&storage, wrapped).unwrap();
        assert_eq!((report2.added, report2.total), (1, 2));

        // 带 BOM 的文本可导入
        let with_bom = format!("\u{feff}{}", r#"{"bookSourceUrl":"https://bom.example","bookSourceName":"BOM 源"}"#);
        let report3 = import_sources_json(&storage, &with_bom).unwrap();
        assert_eq!(report3.added, 1);

        // 无法解析时给出具体失败原因，而不是只报“导入失败”
        let err = import_sources_json(&storage, r#"{"bookSourceName":"缺地址"}"#).unwrap_err();
        assert!(err.contains("导入失败"), "实际：{err}");
        assert!(err.contains("bookSourceUrl"), "应说明缺少字段，实际：{err}");
    }

    #[test]
    fn source_import_handles_demo_json_and_errors() {
        let storage = Storage::open_in_memory().unwrap();
        assert!(import_sources_json(&storage, "   ").is_err());
        assert!(import_sources_json(&storage, "{not-json").is_err());
        let report = import_sources_json(&storage, sample_source_json()).unwrap();
        assert_eq!((report.added, report.updated, report.failed), (1, 0, 0));
        assert_eq!((report.enabled, report.total), (1, 1));
        assert!(report.message.contains("新增 1"));
        // 再导入同一条：更新而非新增
        let again = import_sources_json(&storage, sample_source_json()).unwrap();
        assert_eq!((again.added, again.updated, again.failed), (0, 1, 0));
        let sources = storage.list_book_sources(true).unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].name, "示例书源（格式演示，不可搜索）");
    }

    #[test]
    fn source_management_toggle_delete_and_export() {
        let storage = Storage::open_in_memory().unwrap();
        import_sources_json(&storage, sample_source_json()).unwrap();
        let items = load_source_items(&storage);
        assert_eq!(items.len(), 1);
        assert!(items[0].enabled);
        assert!(
            items[0].subtitle.contains("占位源"),
            "{}",
            items[0].subtitle
        );
        assert!(
            items[0].subtitle.contains("无搜索规则"),
            "{}",
            items[0].subtitle
        );

        let msg = toggle_source_enabled(&storage, &items[0].url, false).unwrap();
        assert!(msg.contains("启用 0 / 共 1"), "{msg}");
        assert!(!load_source_items(&storage)[0].enabled);
        assert_eq!(source_counts(&storage), (0, 1));

        let exported = export_sources_json(&storage).unwrap();
        assert!(exported.contains("example.invalid"), "{exported}");
        assert!(exported.contains("格式演示"), "{exported}");

        let msg = delete_source(&storage, &items[0].url).unwrap();
        assert!(msg.contains("共 0"), "{msg}");
        assert!(load_source_items(&storage).is_empty());
        assert!(delete_source(&storage, &items[0].url).is_err());
        assert!(export_sources_json(&storage).is_err());
    }

    #[test]
    fn reading_to_last_page_reaches_full_progress() {
        let tmp = tempfile::tempdir().unwrap();
        let db = db_path(tmp.path());
        let storage = Storage::open(&db).unwrap();
        let id = ensure_sample_book(&storage, tmp.path()).unwrap();
        let book = storage.get_book(id).unwrap().unwrap();
        let mut session = ReaderSession::open(&db, &book, RenderTheme::paper()).unwrap();
        for _ in 0..200 {
            let vm = session.view_model().unwrap();
            if !vm.can_next_page && !vm.can_next_chapter {
                break;
            }
            if !session.next_page().unwrap() {
                if !session.next_chapter().unwrap() {
                    break;
                }
            }
        }
        let vm = session.view_model().unwrap();
        assert_eq!(vm.chapter_idx + 1, vm.chapter_count);
        assert!(!vm.can_next_page);
        assert!(
            vm.percent >= 0.999,
            "末页进度应到 100%，实际 {}",
            vm.percent
        );
        session.flush_progress();
        session.shutdown();
    }

    #[test]
    fn search_requires_query_and_sources_before_network() {
        assert_eq!(perform_search(&[], "  ").unwrap_err(), "请输入搜索关键词");
        assert_eq!(
            perform_search(&[], "星").unwrap_err(),
            "尚未导入启用的书源，请先在设置页导入"
        );
    }

    #[test]
    fn theme_setting_persists_and_validates() {
        let storage = Storage::open_in_memory().unwrap();
        let (name, theme) = load_theme(&storage);
        assert_eq!(name, "paper");
        assert_eq!(theme, RenderTheme::paper());

        let sepia = save_theme(&storage, "sepia").unwrap();
        assert_eq!(sepia, RenderTheme::sepia());
        let (name2, theme2) = load_theme(&storage);
        assert_eq!(name2, "sepia");
        assert_eq!(theme2, RenderTheme::sepia());
        assert!(save_theme(&storage, "blue").is_err());
    }

    #[test]
    fn back_gesture_follows_s1_rules() {
        let t0 = Instant::now();
        let mut nav = NavState {
            reader_open: true,
            ..Default::default()
        };
        nav.overlay_open = true;
        assert_eq!(nav.on_back(t0), BackAction::CloseOverlay);
        assert!(!nav.overlay_open);
        assert!(nav.reader_open);

        assert_eq!(
            nav.on_back(t0 + Duration::from_millis(100)),
            BackAction::InterceptAndHint
        );
        assert!(nav.reader_open, "首次返回应停留在阅读页");
        // 2.5 秒内再次返回 → 回书架，不退出
        assert_eq!(
            nav.on_back(t0 + Duration::from_millis(2000)),
            BackAction::GoShelf
        );
        assert!(!nav.reader_open);
        assert_eq!(nav.tab, TAB_SHELF);
        // 书架返回 → 允许退出
        assert_eq!(
            nav.on_back(t0 + Duration::from_millis(2100)),
            BackAction::Exit
        );

        // 超时后重新拦截
        let t1 = t0 + Duration::from_millis(3000);
        nav.reader_open = true;
        assert_eq!(nav.on_back(t1), BackAction::InterceptAndHint);
        assert_eq!(
            nav.on_back(t1 + Duration::from_millis(3000)),
            BackAction::InterceptAndHint
        );
        assert!(nav.reader_open);

        // 其它页签返回 → 回书架
        nav.reader_open = false;
        nav.set_tab(TAB_DISCOVER);
        assert_eq!(
            nav.on_back(t1 + Duration::from_millis(4000)),
            BackAction::GoShelf
        );
        assert_eq!(nav.tab, TAB_SHELF);
    }

    #[test]
    fn home_toggle_and_hidden_fallback() {
        let mut nav = NavState::default();
        assert!(nav.show_home);
        nav.set_tab(TAB_HOME);
        assert_eq!(nav.tab, TAB_HOME, "首页为第 4 页签");

        // 关闭首页：当前在首页则回退书架；之后 set_tab(home) 也被强制回退
        nav.set_show_home(false);
        assert_eq!(nav.tab, TAB_SHELF);
        nav.set_tab(TAB_HOME);
        assert_eq!(nav.tab, TAB_SHELF);
        // 其余 4 项仍可切换
        nav.set_tab(TAB_SUBSCRIBE);
        assert_eq!(nav.tab, TAB_SUBSCRIBE);
        nav.set_tab(99);
        assert_eq!(nav.tab, TAB_SHELF, "非法页签回退书架");

        // 重新打开后可进入首页
        nav.set_show_home(true);
        nav.set_tab(TAB_HOME);
        assert_eq!(nav.tab, TAB_HOME);

        // 持久化：默认显示；写入 false 后读取为 false
        let storage = Storage::open_in_memory().unwrap();
        assert!(load_show_home(&storage));
        save_show_home(&storage, false).unwrap();
        assert!(!load_show_home(&storage));
        save_show_home(&storage, true).unwrap();
        assert!(load_show_home(&storage));
    }

    #[test]
    fn settings_message_reports_counts_and_theme() {
        let tmp = tempfile::tempdir().unwrap();
        let storage = Storage::open(db_path(tmp.path())).unwrap();
        ensure_sample_book(&storage, tmp.path()).unwrap();
        import_sources_json(&storage, sample_source_json()).unwrap();
        let msg = settings_message(Some(&storage), tmp.path(), "dark");
        assert!(msg.contains("书架：1 本"), "{msg}");
        assert!(msg.contains("书源：启用 1 / 共 1"), "{msg}");
        assert!(msg.contains("当前阅读主题：dark"), "{msg}");
    }
    #[test]
    fn shelf_prefs_roundtrip_and_normalize() {
        let storage = Storage::open_in_memory().unwrap();
        assert_eq!(load_shelf_prefs(&storage), ShelfPrefs::default());
        let mut prefs = ShelfPrefs {
            view: "grid".into(),
            columns: 4,
            cover_ratio: "2:3".into(),
            sort: "书名".into(),
            show_badges: false,
            group: "玄幻".into(),
            ..ShelfPrefs::default()
        };
        assert!(prefs.add_group("历史"));
        assert!(!prefs.add_group("历史"), "重名分组应被拒绝");
        assert!(!prefs.add_group("  "), "空白分组应被拒绝");
        assert!(!prefs.remove_group("全部"));
        assert!(!prefs.remove_group("默认"));
        save_shelf_prefs(&storage, &prefs).unwrap();
        let loaded = load_shelf_prefs(&storage);
        assert_eq!(loaded.view, "grid");
        assert_eq!(loaded.columns, 4);
        assert_eq!(loaded.group, "玄幻");
        assert!(loaded.groups.contains(&"历史".to_string()));
        assert!(!loaded.show_badges);

        // 非法值回退默认，不产生未定义布局
        storage
            .set_setting(SHELF_PREFS_SETTING_KEY, r#"{"view":"masonry","columns":9,"coverRatio":"16:9","sort":"乱序","group":"不存在"}"#)
            .unwrap();
        let fixed = load_shelf_prefs(&storage);
        assert_eq!(fixed.view, "list");
        assert_eq!(fixed.columns, 3);
        assert_eq!(fixed.cover_ratio, "3:4");
        assert_eq!(fixed.sort, "最近阅读");
        assert_eq!(fixed.group, "全部");

        // 删除当前分组回退全部；Web 服务默认关闭并持久化
        let mut p = loaded;
        assert!(p.remove_group("玄幻"));
        assert_eq!(p.group, "全部");
        assert!(!load_web_service(&storage));
        save_web_service(&storage, true).unwrap();
        assert!(load_web_service(&storage));
        save_web_service(&storage, false).unwrap();
        assert!(!load_web_service(&storage));
    }
    #[test]
    fn t25_online_fixture_search_detail_toc_content_cache_and_failure() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::OnceLock;
        use std::thread;

        fn base() -> &'static str {
            static BASE: OnceLock<String> = OnceLock::new();
            BASE.get_or_init(|| {
                let listener = TcpListener::bind("127.0.0.1:0").unwrap();
                let addr = listener.local_addr().unwrap();
                thread::spawn(move || {
                    for stream in listener.incoming() {
                        let Ok(mut s) = stream else { break };
                        let mut buf = [0u8; 4096];
                        let n = s.read(&mut buf).unwrap_or(0);
                        let req = String::from_utf8_lossy(&buf[..n]);
                        let target = req.lines().next().unwrap_or("").split_whitespace().nth(1).unwrap_or("");
                        let path = target.split('?').next().unwrap_or("");
                        let body = match path {
                            "/search" => "<div class=\"book\"><h3>剑来</h3><span class=\"author\">烽火</span><a href=\"/book/1\">详情</a></div>".to_string(),
                            "/book/1" => "<h1>剑来</h1><span class=\"author\">烽火</span><div class=\"intro\">简介文字</div><a class=\"toc\" href=\"/toc/1\">目录</a>".to_string(),
                            "/toc/1" => "<div class=\"chapter\"><a href=\"/ch/1\">第一章 惊蛰</a></div><div class=\"chapter\"><a href=\"/ch/2\">第二章 开门</a></div>".to_string(),
                            "/ch/1" => "<div class=\"content\">第一章正文内容，足够长用于通过正文阈值校验并完成排版阅读测试，这里继续补充一些文字，再增加一段内容以保证超过五十个字符。</div>".to_string(),
                            "/ch/2" => "<div class=\"content\">第二章正文内容，足够长用于翻页与切章测试，继续补充文字以确保超过五十个字符的正文阈值要求，并且能够正常完成分页排版。</div>".to_string(),
                            _ => { let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); continue; }
                        };
                        let head = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                        let _ = s.write_all(head.as_bytes());
                        let _ = s.write_all(body.as_bytes());
                    }
                });
                format!("http://{addr}")
            })
        }

        let tmp = tempfile::tempdir().unwrap();
        let db = db_path(tmp.path());
        let storage = Storage::open(&db).unwrap();
        let base_url = base().to_string();
        let source_json = format!(
            r#"[{{"bookSourceUrl":"{base_url}","bookSourceName":"本地夹具","enabled":true,"searchUrl":"/search?q={{{{key}}}}","ruleSearch":{{"bookList":".book","name":"h3@text","author":".author@text","bookUrl":"a@href"}},"ruleBookInfo":{{"name":"h1@text","author":".author@text","intro":".intro@text","tocUrl":"a.toc@href"}},"ruleToc":{{"chapterList":".chapter","chapterName":"a@text","chapterUrl":"a@href"}},"ruleContent":{{"content":".content@text"}}}}]"#
        );
        let report = import_sources_json(&storage, &source_json).unwrap();
        assert_eq!(report.added, 1, "导入夹具书源失败：{:?}", report.message);
        let sources = storage.list_book_sources(true).unwrap();
        let search = perform_search(&sources, "剑来").unwrap();
        assert_eq!(search.items.len(), 1, "{}", search.message);
        let hit = &search.items[0];
        assert_eq!(hit.title, "剑来");
        assert_eq!(hit.source_url, base_url);

        let mut opened = prepare_online_book(&storage, &hit.source_url, &hit.book_url, CancelToken::new()).unwrap();
        assert_eq!(opened.book.name, "剑来");
        assert_eq!(opened.chapter_count(), 2);
        let book_id = persist_opened_book(&storage, &mut opened).unwrap();
        let book_id_again = persist_opened_book(&storage, &mut opened).unwrap();
        assert_eq!(book_id_again, book_id, "重复加入同一本书应更新原记录");
        assert_eq!(storage.list_books().unwrap().len(), 1, "重复加入不应产生重复书");
        assert_eq!(storage.list_chapters(book_id).unwrap().len(), 2);
        let reloaded = load_opened_from_shelf(&storage, book_id, CancelToken::new()).unwrap();
        assert_eq!(reloaded.chapter_count(), 2);

        let mut session = ReaderSession::open_online(&db, reloaded, RenderTheme::paper()).unwrap();
        let vm = session.view_model().unwrap();
        assert_eq!(vm.chapter_count, 2);
        assert_eq!(vm.chapter_idx, 0);
        assert!(session.next_chapter().unwrap(), "应能从第 1 章切到第 2 章");
        session.flush_progress();
        session.shutdown();
        assert!(storage.get_cached_content(book_id, 0).unwrap().is_some(), "正文应写入缓存");
        assert!(storage.get_cached_content(book_id, 1).unwrap().is_some());

        let bad = prepare_online_book(&storage, &base_url, &format!("{base_url}/book/missing"), CancelToken::new());
        let err = bad.unwrap_err();
        assert!(err.contains("加载详情失败"), "失败源应暴露阶段：{err}");
    }

    #[test]
    fn t30_discover_filters_categories_and_explore_page() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { break };
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let target = req.lines().next().unwrap_or("").split_whitespace().nth(1).unwrap_or("");
                let path = target.split('?').next().unwrap_or("");
                let body = match path {
                    "/explore/1" => r#"<div class="book"><h3>雪山飞狐</h3><span class="author">金庸</span><span class="intro">两行简介内容</span><a href="/book/1">读</a></div><div class="book"><h3>飞狐外传</h3><span class="author">金庸</span><a href="/book/2">读</a></div>"#.to_string(),
                    "/explore/2" => r#"<div class="book"><h3>连城诀</h3><span class="author">金庸</span><a href="/book/3">读</a></div>"#.to_string(),
                    _ => { let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); continue; }
                };
                let head = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(body.as_bytes());
            }
        });
        let base_url = format!("http://{addr}");
        let tmp = tempfile::tempdir().unwrap();
        let storage = Storage::open(&db_path(tmp.path())).unwrap();
        let json = format!(r#"[
          {{"bookSourceUrl":"{base_url}","bookSourceName":"武侠源⚡","bookSourceGroup":"快速书源⚡,武侠","enabled":true,"exploreUrl":"[{{\"title\":\"武侠\",\"url\":\"/explore/{{{{page}}}}\"}},{{\"title\":\"仙侠\",\"url\":\"/explore/{{{{page}}}}\"}}]","ruleExplore":{{"bookList":".book","name":"h3@text","author":".author@text","intro":".intro@text","bookUrl":"a@href"}},"ruleSearch":{{"bookList":".book","name":"h3@text","bookUrl":"a@href"}},"searchUrl":"/search?q={{{{key}}}}"}},
          {{"bookSourceUrl":"https://no-explore.example","bookSourceName":"无发现源","enabled":false,"searchUrl":"/s?q={{{{key}}}}","ruleSearch":{{"bookList":".b","name":"h3","bookUrl":"a@href"}}}},
          {{"bookSourceUrl":"https://login.example","bookSourceName":"登录源","enabled":true,"loginUrl":"https://login.example/login","exploreUrl":"[{{\"title\":\"分类A\",\"url\":\"/a\"}}]"}},
          {{"bookSourceUrl":"https://video.example","bookSourceName":"视频源","sourceType":2,"enabled":true,"exploreUrl":"[{{\"title\":\"视频A\",\"url\":\"/v\"}}]"}}
        ]"#);
        let report = import_sources_json(&storage, &json).unwrap();
        assert_eq!(report.added, 4, "{}", report.message);

        let empty = std::collections::HashSet::new();
        let all = load_explore_sources(&storage, "all", &empty, &empty);
        assert_eq!(all.len(), 3, "全部只列出有发现配置的源");
        let first = all.iter().find(|s| s.url == base_url).unwrap();
        assert_eq!(first.categories.len(), 2);
        assert_eq!(first.categories[0].title, "武侠");
        assert_eq!(first.categories[1].idx, 1);
        assert!(first.subtitle.contains("2 个分类"));

        assert_eq!(load_explore_sources(&storage, "fast", &empty, &empty).len(), 1);
        assert_eq!(load_explore_sources(&storage, "login", &empty, &empty).len(), 1);
        assert_eq!(load_explore_sources(&storage, "video", &empty, &empty).len(), 1);
        let no_explore = load_explore_sources(&storage, "explore-empty", &empty, &empty);
        assert_eq!(no_explore.len(), 1);
        assert_eq!(no_explore[0].name, "无发现源");
        assert_eq!(load_explore_sources(&storage, "search-empty", &empty, &empty).len(), 2, "登录源与视频源未配搜索规则");

        let mut failed = std::collections::HashSet::new();
        failed.insert(base_url.clone());
        assert_eq!(load_explore_sources(&storage, "explore-fail", &empty, &failed).len(), 1);
        assert_eq!(load_explore_sources(&storage, "explore-fail", &failed, &failed).len(), 1, "search-fail 与 explore-fail 独立");

        let page1 = fetch_explore_page(&storage, &base_url, 0, 1, CancelToken::new()).unwrap();
        assert_eq!(page1.items.len(), 2);
        assert_eq!(page1.items[0].title, "雪山飞狐");
        assert_eq!(page1.items[0].intro, "两行简介内容");
        assert_eq!(page1.items[0].source_name, "武侠源⚡");
        let page2 = fetch_explore_page(&storage, &base_url, 0, 2, CancelToken::new()).unwrap();
        assert_eq!(page2.items[0].title, "连城诀");

        let err = fetch_explore_page(&storage, "https://no-explore.example", 0, 1, CancelToken::new()).unwrap_err();
        assert!(err.contains("发现规则"), "应给出可读错误：{err}");
    }

    #[test]
    fn t31_source_manager_filters_detail_json_batch_and_stage_test() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { break };
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let target = req.lines().next().unwrap_or("").split_whitespace().nth(1).unwrap_or("");
                let path = target.split('?').next().unwrap_or("");
                let body = match path {
                    "/search" => "<div class=\"book\"><h3>剑来</h3><span class=\"author\">烽火</span><a href=\"/book/1\">详情</a></div>".to_string(),
                    "/book/1" => "<h1>剑来</h1><span class=\"author\">烽火</span><div class=\"intro\">简介文字</div><a class=\"toc\" href=\"/toc/1\">目录</a>".to_string(),
                    "/toc/1" => "<div class=\"chapter\"><a href=\"/ch/1\">第一章 惊蛰</a></div>".to_string(),
                    "/ch/1" => "<div class=\"content\">第一章正文内容，足够长用于通过正文阈值校验并完成排版阅读测试，这里继续补充一些文字，再增加一段内容以保证超过五十个字符。</div>".to_string(),
                    _ => { let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); continue; }
                };
                let head = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(body.as_bytes());
            }
        });
        let base_url = format!("http://{addr}");
        let tmp = tempfile::tempdir().unwrap();
        let storage = Storage::open(&db_path(tmp.path())).unwrap();
        let json = format!(r#"[
          {{"bookSourceUrl":"{base_url}","bookSourceName":"夹具源","bookSourceGroup":"精品","enabled":true,"searchUrl":"/search?q={{{{key}}}}","ruleSearch":{{"bookList":".book","name":"h3@text","author":".author@text","bookUrl":"a@href"}},"ruleBookInfo":{{"name":"h1@text","author":".author@text","intro":".intro@text","tocUrl":"a.toc@href"}},"ruleToc":{{"chapterList":".chapter","chapterName":"a@text","chapterUrl":"a@href"}},"ruleContent":{{"content":".content@text"}}}},
          {{"bookSourceUrl":"https://empty-rules.example","bookSourceName":"缺规则源","bookSourceGroup":"待整理","enabled":false}},
          {{"bookSourceUrl":"https://example.invalid/bookSource","bookSourceName":"占位源","enabled":false,"searchUrl":"/s?q={{{{key}}}}","ruleSearch":{{"bookList":".b","name":"h3","bookUrl":"a@href"}}}},
          {{"bookSourceUrl":"https://disabled.example","bookSourceName":"停用源","enabled":false,"searchUrl":"/s?q={{{{key}}}}","ruleSearch":{{"bookList":".b","name":"h3","bookUrl":"a@href"}}}}
        ]"#);
        let report = import_sources_json(&storage, &json).unwrap();
        assert_eq!(report.added, 4);

        let empty = std::collections::HashSet::new();
        assert_eq!(load_source_items_filtered(&storage, "all", "manual", &empty, &empty).len(), 4);
        assert_eq!(load_source_items_filtered(&storage, "enabled", "manual", &empty, &empty).len(), 1);
        assert_eq!(load_source_items_filtered(&storage, "disabled", "manual", &empty, &empty).len(), 3);
        assert_eq!(load_source_items_filtered(&storage, "search", "manual", &empty, &empty).len(), 3);
        assert_eq!(load_source_items_filtered(&storage, "explore", "manual", &empty, &empty).len(), 0);
        let bad = load_source_items_filtered(&storage, "bad", "manual", &empty, &empty);
        assert_eq!(bad.len(), 2, "缺规则源与占位源应归入异常");
        let by_name = load_source_items_filtered(&storage, "all", "name", &empty, &empty);
        let names: Vec<&str> = by_name.iter().map(|s| s.name.as_str()).collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted);

        // 详情 + 高级 JSON 校验/保存
        let detail = load_source_detail(&storage, &base_url, &empty, &empty).unwrap();
        assert!(detail.summary.contains("分组：精品"));
        assert!(detail.summary.contains("搜索规则：可用"));
        assert!(detail.raw_json.contains("夹具源"));
        let mut edited: Value = serde_json::from_str(&detail.raw_json).unwrap();
        edited["bookSourceName"] = Value::String("夹具源改名".to_string());
        let edited_text = serde_json::to_string_pretty(&edited).unwrap();
        let msg = save_source_json(&storage, &base_url, &edited_text).unwrap();
        assert!(msg.contains("夹具源改名"));
        assert_eq!(storage.get_book_source(&base_url).unwrap().unwrap().name, "夹具源改名");
        assert!(parse_source_json_for_edit("{bad").unwrap_err().contains("JSON 语法"));
        assert!(parse_source_json_for_edit(r#"{"bookSourceName":"缺地址"}"#).unwrap_err().contains("bookSourceUrl"));
        assert!(save_source_json(&storage, &base_url, r#"{"bookSourceUrl":"https://empty-rules.example","bookSourceName":"撞地址"}"#).unwrap_err().contains("已存在"));

        // 批量启停与分组重命名
        let urls = source_urls_for_filter(&storage, "disabled", &empty, &empty);
        let msg = set_sources_enabled_batch(&storage, &urls, true).unwrap();
        assert!(msg.contains("批量启用"), "{msg}");
        assert_eq!(source_counts(&storage).0, 4);
        let msg = rename_source_group(&storage, "待整理", "归档").unwrap();
        assert!(msg.contains("1 条"), "{msg}");
        assert_eq!(
            storage.get_book_source("https://empty-rules.example").unwrap().unwrap().group_name.as_deref(),
            Some("归档")
        );

        // 清理：仅同时搜索失效与发现失效的源被删
        let mut sf = std::collections::HashSet::new();
        let mut ef = std::collections::HashSet::new();
        sf.insert("https://disabled.example".to_string());
        ef.insert("https://disabled.example".to_string());
        sf.insert("https://empty-rules.example".to_string());
        let msg = clean_invalid_sources(&storage, &sf, &ef).unwrap();
        assert!(msg.contains("1 条"), "{msg}");
        assert!(storage.get_book_source("https://disabled.example").unwrap().is_none());
        assert!(storage.get_book_source("https://empty-rules.example").unwrap().is_some());

        // 逐阶段测试：搜索→详情→目录→正文
        let search = test_source_stage(&storage, &base_url, "search", "剑来", None, None).unwrap();
        assert!(search.ok, "{}", search.message);
        assert_eq!(search.book_url.as_deref(), Some(format!("{base_url}/book/1").as_str()));
        let detail_t = test_source_stage(&storage, &base_url, "detail", "剑来", search.book_url.as_deref(), None).unwrap();
        assert!(detail_t.ok, "{}", detail_t.message);
        let toc = test_source_stage(&storage, &base_url, "toc", "剑来", search.book_url.as_deref(), None).unwrap();
        assert!(toc.ok, "{}", toc.message);
        assert!(toc.chapter_url.is_some());
        let content = test_source_stage(&storage, &base_url, "content", "剑来", search.book_url.as_deref(), toc.chapter_url.as_deref()).unwrap();
        assert!(content.ok, "{}", content.message);
        assert!(content.message.contains("正文成功"));
    }

    #[test]
    fn t29_layout_search_bookmark_and_remove_shelf_flow() {
        let tmp = tempfile::tempdir().unwrap();
        let db = db_path(tmp.path());
        let storage = Storage::open(&db).unwrap();
        let id = ensure_sample_book(&storage, tmp.path()).unwrap();
        let book = storage.get_book(id).unwrap().unwrap();
        let mut session = ReaderSession::open(&db, &book, RenderTheme::paper()).unwrap();
        let before = session.view_model().unwrap();
        let frame_before = session.render_current().unwrap();

        // 字号/行距/段距/缩进即时重排：保持章节与偏移，页数/页图发生变化
        let mut opts = LayoutOptions::default();
        opts.font_size_px = 58.0;
        opts.line_height = 1.95;
        opts.paragraph_spacing_em = 1.2;
        opts.first_line_indent_em = 0.0;
        session.apply_layout(opts).unwrap();
        let after = session.view_model().unwrap();
        assert_eq!(after.chapter_idx, before.chapter_idx);
        assert_eq!(after.anchor.char_offset, before.anchor.char_offset);
        let frame_after = session.render_current().unwrap();
        assert_ne!(frame_before.rgba, frame_after.rgba, "字号/行距变化后页图应重绘");

        // 书内搜索命中并能跳转
        let hits = session.search_book("沈砚", 12, 10).unwrap();
        assert!(!hits.is_empty(), "示例书应能搜到主角名");
        assert!(hits[0].snippet.contains("沈砚"));
        assert!(session.open_at(hits[0].chapter_idx, hits[0].char_offset).unwrap());
        let vm = session.view_model().unwrap();
        assert_eq!(vm.chapter_idx, hits[0].chapter_idx);

        // 书签持久化、列出、删除
        let ts = 1_700_000_000_000;
        let bookmark = xy_domain::Bookmark::new(id, &vm.anchor, "测试页", ts);
        storage.save_bookmark(&bookmark).unwrap();
        let list = storage.list_bookmarks(id).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].excerpt, "测试页");
        storage.delete_bookmark(&bookmark.id).unwrap();
        assert!(storage.list_bookmarks(id).unwrap().is_empty());
        session.flush_progress();
        session.shutdown();

        // 从书架移除：书籍/章节/缓存/进度/书签级联清理
        storage.save_bookmark(&bookmark).unwrap();
        storage.cache_chapter_content(id, 0, "缓存", ts).unwrap();
        storage.delete_book(id).unwrap();
        assert!(storage.get_book(id).unwrap().is_none());
        assert!(storage.list_chapters(id).unwrap().is_empty());
        assert!(storage.list_bookmarks(id).unwrap().is_empty());
        assert!(storage.get_cached_content(id, 0).unwrap().is_none());
        assert!(storage.list_books().unwrap().is_empty());
    }


    #[test]
    fn t32_feed_fetch_opml_conditional_refresh_and_failures() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let storage = Storage::open_in_memory().unwrap();
        let rss_v1 = r#"<?xml version="1.0"?><rss version="2.0"><channel><title>本地测试订阅</title><link>https://feed.local</link><description>desc</description><item><title>第一篇</title><link>https://feed.local/1</link><guid>g1</guid><pubDate>Tue, 22 Dec 2026 08:00:00 +0800</pubDate><description>摘要一</description></item><item><title>第二篇</title><link>https://feed.local/2</link><guid>g2</guid><pubDate>2026-12-21 09:00:00</pubDate><description>摘要二</description></item></channel></rss>"#;
        let rss_v2 = r#"<?xml version="1.0"?><rss version="2.0"><channel><title>本地测试订阅</title><item><title>第一篇</title><guid>g1</guid><description>摘要一</description></item><item><title>第三篇</title><guid>g3</guid></item></channel></rss>"#;
        let hits = Arc::new(AtomicUsize::new(0));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let hits_srv = hits.clone();
        let server = std::thread::spawn(move || {
            for _ in 0..7 {
                let Ok((mut stream, _)) = listener.accept() else { break };
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let req_low = req.to_ascii_lowercase();
                let count = hits_srv.fetch_add(1, Ordering::SeqCst);
                let (status, extra, body): (&str, &str, String) = if req.contains("missing") {
                    ("404 Not Found", "", "no".into())
                } else if req.contains("badxml") {
                    ("200 OK", "Content-Type: application/rss+xml\r\n", "<html>not feed</html>".into())
                } else if req_low.contains("if-none-match") && count == 1 {
                    ("304 Not Modified", "ETag: \"v1\"\r\n", String::new())
                } else if count == 2 {
                    ("200 OK", "ETag: \"v2\"\r\nContent-Type: application/rss+xml\r\n", rss_v2.to_string())
                } else {
                    ("200 OK", "ETag: \"v1\"\r\nContent-Type: application/rss+xml\r\n", rss_v1.to_string())
                };
                let resp = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n{body}", body.as_bytes().len());
                let _ = stream.write_all(resp.as_bytes());
            }
        });
        let url = format!("http://{addr}/feed");
        let first = fetch_feed_into(&storage, &url, "技术", false, 1000).unwrap();
        assert_eq!((first.added, first.updated), (2, 0));
        assert_eq!(first.title, "本地测试订阅");
        let list = storage.list_subscriptions().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].group_name, "技术");
        let arts = storage.list_feed_articles(first.feed_id, "all").unwrap();
        storage.set_article_read(arts[0].id, true, 1001).unwrap();
        // 第二次带 If-None-Match 返回 304：不更新文章、保持原分组
        let second = fetch_feed_into(&storage, &url, "新分组", false, 2000).unwrap();
        assert!(second.not_modified);
        assert_eq!((second.added, second.updated), (0, 0));
        assert_eq!(storage.list_subscriptions().unwrap()[0].group_name, "技术");
        // 第三次服务端返回 v2：只新增 g3、更新 g1，保留已读
        let third = fetch_feed_into(&storage, &url, "技术", true, 3000).unwrap();
        assert_eq!((third.added, third.updated), (1, 1));
        let arts = storage.list_feed_articles(first.feed_id, "all").unwrap();
        assert_eq!(arts.len(), 3);
        assert!(arts.iter().find(|a| a.guid == "g1").unwrap().read);
        // 404 / 非订阅 XML 归因并写回状态
        let err = fetch_feed_into(&storage, &format!("http://{addr}/missing"), "", false, 4000).unwrap_err();
        assert!(err.contains("404"), "{err}");
        let err2 = fetch_feed_into(&storage, &format!("http://{addr}/badxml"), "", false, 4001).unwrap_err();
        assert!(err2.contains("订阅解析失败"), "{err2}");
        // OPML 导入 + 导出往返 + 单条失败不拖累
        let opml = format!(r#"<?xml version="1.0"?><opml version="2.0"><body><outline text="分组A"><outline text="本地" xmlUrl="{url}"/><outline text="坏源" xmlUrl="http://{addr}/missing"/></outline></body></opml>"#);
        let rep = import_opml_into(&storage, &opml, 5000).unwrap();
        assert_eq!((rep.total, rep.succeeded, rep.failed), (2, 1, 1));
        assert!(rep.errors[0].contains("坏源"));
        let _ = server.join();
        assert_eq!(hits.load(Ordering::SeqCst), 7);
        let exported = export_subscriptions_opml(&storage).unwrap();
        let outlines = xy_net::parse_opml(&exported).unwrap();
        assert_eq!(outlines.len(), 1);
        assert_eq!(outlines[0].group, "技术");
        assert!(export_subscriptions_opml(&Storage::open_in_memory().unwrap()).is_err());
        assert!(normalize_feed_url("  ").is_err());
        assert!(normalize_feed_url("ftp://x").is_err());
    }

}
