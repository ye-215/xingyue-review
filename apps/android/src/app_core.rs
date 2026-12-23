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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchReport {
    pub items: Vec<SearchItemView>,
    pub succeeded_sources: usize,
    pub failed_sources: usize,
    pub message: String,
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

}
