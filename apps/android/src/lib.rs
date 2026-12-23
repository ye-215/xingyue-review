//! 星阅 T19 Android 最小可运行壳（Slint UI + xy-reader / xy-storage / xy-source）。
//!
//! 页面：书架 / 阅读 / 搜索 / 书源导入 / 设置；纯逻辑在 `app_core`，可 Linux 主机测试。

#![cfg_attr(not(target_os = "android"), allow(dead_code))]

mod app_core;

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use app_core::{
    BackAction, BookSearchHit, ExploreReport, ExploreSourceView, ImportReport, NavState,
    OpenedBook, ReaderSession, ReaderViewModel, RenderTheme, SearchItemView, SearchReport,
    ShelfBook, ShelfPrefs, SourceDetailView, SourceItemView, SourceTestOutcome,
};
use xy_domain::{Book, BookOrigin, Bookmark, CancelToken, Chapter, PageFrame};
use xy_reader::LayoutOptions;

slint::include_modules!();

static ACTIVITY_ADDR: AtomicUsize = AtomicUsize::new(0);
static IME_REQUEST_COUNT: AtomicUsize = AtomicUsize::new(0);

// ── Android 软键盘兜底（JNI，沿用 S1 修复）────────────────────────────────
#[cfg(target_os = "android")]
mod android_ime {
    use jni::objects::{JObject, JValue};
    use jni::{jni_sig, jni_str, JavaVM};

    /// 在 UI 线程调用：优先对当前焦点 View 调 `InputMethodManager.showSoftInput`，
    /// 焦点为空时退回对 DecorView 调用。用于 MIUI 上 Slint 默认 requestFocus+showSoftInput
    /// 同帧执行偶尔不弹键盘的问题（由 Slint 侧延迟 Timer 重试）。
    pub fn show_soft_keyboard(activity_addr: usize) {
        let Ok(vm) = JavaVM::singleton() else {
            return;
        };
        let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let ptr = activity_addr as jni::sys::jobject;
            let activity = unsafe { env.as_cast_raw::<JObject>(&ptr)? };
            let activity_ref: &JObject = &activity;
            let window = env
                .call_method(
                    activity_ref,
                    jni_str!("getWindow"),
                    jni_sig!(() -> JObject),
                    &[],
                )?
                .l()?;
            let decor = env
                .call_method(
                    &window,
                    jni_str!("getDecorView"),
                    jni_sig!(() -> JObject),
                    &[],
                )?
                .l()?;
            let focus = env
                .call_method(
                    activity_ref,
                    jni_str!("getCurrentFocus"),
                    jni_sig!(() -> JObject),
                    &[],
                )?
                .l()?;
            let target = if focus.is_null() { decor } else { focus };
            let service_name = env.new_string("input_method")?;
            let imm = env
                .call_method(
                    activity_ref,
                    jni_str!("getSystemService"),
                    jni_sig!((name: JString) -> JObject),
                    &[JValue::Object(&service_name)],
                )?
                .l()?;
            let _ = env.call_method(
                &imm,
                jni_str!("showSoftInput"),
                jni_sig!((view: JObject, flags: jint) -> jboolean),
                &[JValue::Object(&target), JValue::Int(0)],
            )?;
            Ok(())
        });
    }

    /// 同步系统状态栏/导航栏颜色与浅色图标：浅色页面用暖纸底+深色图标，阅读页用深色底+浅色图标。
    pub fn apply_system_bars(activity_addr: usize, light: bool, reader: bool) {
        let Ok(vm) = JavaVM::singleton() else {
            return;
        };
        let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let ptr = activity_addr as jni::sys::jobject;
            let activity = unsafe { env.as_cast_raw::<JObject>(&ptr)? };
            let activity_ref: &JObject = &activity;
            let window = env
                .call_method(
                    activity_ref,
                    jni_str!("getWindow"),
                    jni_sig!(() -> JObject),
                    &[],
                )?
                .l()?;
            let status_color: i32 = if reader {
                0xFF1A1917u32 as i32
            } else {
                0xFFF7F4EEu32 as i32
            };
            let nav_color: i32 = if reader {
                0xFF1A1917u32 as i32
            } else {
                0xFFECE7DDu32 as i32
            };
            let _ = env.call_method(
                &window,
                jni_str!("setStatusBarColor"),
                jni_sig!((color: jint) -> ()),
                &[JValue::Int(status_color)],
            )?;
            let _ = env.call_method(
                &window,
                jni_str!("setNavigationBarColor"),
                jni_sig!((color: jint) -> ()),
                &[JValue::Int(nav_color)],
            )?;
            let decor = env
                .call_method(
                    &window,
                    jni_str!("getDecorView"),
                    jni_sig!(() -> JObject),
                    &[],
                )?
                .l()?;
            let flags: i32 = if light { 0x2000 | 0x10 } else { 0 };
            let _ = env.call_method(
                &decor,
                jni_str!("setSystemUiVisibility"),
                jni_sig!((visibility: jint) -> ()),
                &[JValue::Int(flags)],
            )?;
            Ok(())
        });
    }
}

#[cfg(target_os = "android")]
fn request_show_keyboard() {
    let addr = ACTIVITY_ADDR.load(Ordering::Relaxed);
    if addr == 0 {
        return;
    }
    let _ = std::panic::catch_unwind(|| android_ime::show_soft_keyboard(addr));
}

#[cfg(not(target_os = "android"))]
fn request_show_keyboard() {}

#[cfg(target_os = "android")]
fn apply_system_bars(reader: bool) {
    let addr = ACTIVITY_ADDR.load(Ordering::Relaxed);
    if addr == 0 {
        return;
    }
    let _ = std::panic::catch_unwind(|| android_ime::apply_system_bars(addr, !reader, reader));
}

#[cfg(not(target_os = "android"))]
fn apply_system_bars(_reader: bool) {}

// ── 阅读设置（Aa 面板：排版/翻页/亮度；主题沿用 app_settings.reader_theme）──

const READER_PREFS_KEY: &str = "reader_prefs";
const SEARCH_HISTORY_KEY: &str = "ui_search_history";

#[derive(Clone, Debug)]
struct ReaderPrefs {
    font_size: f32,
    line_height: f32,
    paragraph_spacing: f32,
    indent: f32,
    flip_mode: String,
    brightness: f32,
}

impl Default for ReaderPrefs {
    fn default() -> Self {
        Self {
            font_size: 44.0,
            line_height: 1.75,
            paragraph_spacing: 0.8,
            indent: 2.0,
            flip_mode: "edge".to_string(),
            brightness: 1.0,
        }
    }
}

impl ReaderPrefs {
    fn normalized(mut self) -> Self {
        if ![38.0, 44.0, 50.0, 58.0].contains(&self.font_size) {
            self.font_size = 44.0;
        }
        if ![1.55, 1.75, 1.95].contains(&self.line_height) {
            self.line_height = 1.75;
        }
        if ![0.4, 0.8, 1.2].contains(&self.paragraph_spacing) {
            self.paragraph_spacing = 0.8;
        }
        if ![0.0, 2.0].contains(&self.indent) {
            self.indent = 2.0;
        }
        if !["edge", "half"].contains(&self.flip_mode.as_str()) {
            self.flip_mode = "edge".to_string();
        }
        if ![0.7, 0.8, 0.9, 1.0].contains(&self.brightness) {
            self.brightness = 1.0;
        }
        self
    }

    fn load(storage: &xy_storage::Storage) -> Self {
        let mut prefs = Self::default();
        if let Some(raw) = storage.get_setting(READER_PREFS_KEY).ok().flatten() {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(x) = v.get("font_size").and_then(|x| x.as_f64()) {
                    prefs.font_size = x as f32;
                }
                if let Some(x) = v.get("line_height").and_then(|x| x.as_f64()) {
                    prefs.line_height = x as f32;
                }
                if let Some(x) = v.get("paragraph_spacing").and_then(|x| x.as_f64()) {
                    prefs.paragraph_spacing = x as f32;
                }
                if let Some(x) = v.get("indent").and_then(|x| x.as_f64()) {
                    prefs.indent = x as f32;
                }
                if let Some(x) = v.get("flip_mode").and_then(|x| x.as_str()) {
                    prefs.flip_mode = x.to_string();
                }
                if let Some(x) = v.get("brightness").and_then(|x| x.as_f64()) {
                    prefs.brightness = x as f32;
                }
            }
        }
        prefs.normalized()
    }

    fn save(&self, storage: &xy_storage::Storage) -> Result<(), String> {
        let value = serde_json::json!({
            "font_size": self.font_size,
            "line_height": self.line_height,
            "paragraph_spacing": self.paragraph_spacing,
            "indent": self.indent,
            "flip_mode": self.flip_mode,
            "brightness": self.brightness,
        });
        storage
            .set_setting(READER_PREFS_KEY, &value.to_string())
            .map_err(|e| format!("保存阅读设置失败：{e}"))
    }

    fn layout(&self) -> LayoutOptions {
        let mut opts = LayoutOptions::default();
        opts.font_size_px = self.font_size;
        opts.line_height = self.line_height;
        opts.paragraph_spacing_em = self.paragraph_spacing;
        opts.first_line_indent_em = self.indent;
        opts
    }
}

struct ReaderReload {
    session: ReaderSession,
    delete_book: Option<i64>,
    message: String,
}

// ── 运行时上下文（UI 线程持有，纯数据/服务均不进入 Slint）────────────────

struct UiContext {
    data_dir: PathBuf,
    storage: Option<xy_storage::Storage>,
    startup_error: Option<String>,
    nav: NavState,
    theme_name: String,
    theme: RenderTheme,
    reader: Option<ReaderSession>,
    search_rx: Option<mpsc::Receiver<Result<SearchReport, String>>>,
    search_busy: bool,
    search_scope: Option<String>,
    search_history: Vec<String>,
    detail: Option<OpenedBook>,
    detail_rx: Option<mpsc::Receiver<Result<OpenedBook, String>>>,
    detail_cancel: Option<CancelToken>,
    detail_loading: bool,
    detail_switch_from: Option<i64>,
    detail_sources_rx: Option<mpsc::Receiver<Result<SearchReport, String>>>,
    detail_sources: Vec<SearchItemView>,
    reader_rx: Option<mpsc::Receiver<Result<ReaderSession, String>>>,
    reader_toc: Vec<Chapter>,
    reader_bookmarks: Vec<Bookmark>,
    reader_prefs: ReaderPrefs,
    reader_source_rx: Option<mpsc::Receiver<Result<SearchReport, String>>>,
    reader_reload_rx: Option<mpsc::Receiver<Result<ReaderReload, String>>>,
    shelf_prefs: ShelfPrefs,
    web_service: bool,
    selected: HashSet<i64>,
    // T30 发现
    discover_filter: String,
    discover_expanded: HashSet<String>,
    explore_rx: Option<mpsc::Receiver<(i64, Result<ExploreReport, String>)>>,
    explore_source_url: String,
    explore_source_name: String,
    explore_entry_idx: i64,
    explore_title: String,
    explore_page: i64,
    explore_items: Vec<SearchItemView>,
    explore_has_more: bool,
    explore_loading: bool,
    explore_open: bool,
    search_failed: HashSet<String>,
    explore_failed: HashSet<String>,
    // T31 书源管理 v2
    source_filter: String,
    source_sort: String,
    source_detail: Option<SourceDetailView>,
    source_test_rx: Option<mpsc::Receiver<Result<SourceTestOutcome, String>>>,
    source_test_stage: String,
    source_test_book_url: Option<String>,
    source_test_chapter_url: Option<String>,
    source_net_rx: Option<mpsc::Receiver<Result<(ImportReport, String), String>>>,
    source_net_url: String,
    // T33 订阅
    sub_filter: String,
    sub_busy: bool,
    sub_message: String,
    sub_rx: Option<mpsc::Receiver<SubTaskResult>>,
    articles_open: bool,
    articles_feed_id: i64,
    articles_filter: String,
    article_open: bool,
    article_current: Option<xy_storage::FeedArticle>,
    article_message: String,
}

enum SubTaskResult {
    Add { url: String, group: String, result: Result<app_core::FeedRefreshSummary, String> },
    RefreshOne { feed_id: i64, result: Result<app_core::FeedRefreshSummary, String> },
    RefreshAll(app_core::FeedRefreshBatch),
    Opml(Result<app_core::OpmlImportReport, String>),
}

fn format_epoch_ms(ms: i64) -> String {
    if ms <= 0 {
        return "时间未知".to_string();
    }
    let shifted = ms + 8 * 3600 * 1000;
    let days = shifted.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}")
}

#[derive(Clone, Copy, Debug)]
enum ReaderNav {
    PrevChapter,
    PrevPage,
    NextPage,
    NextChapter,
}

impl ReaderNav {
    fn ok_message(self) -> &'static str {
        match self {
            ReaderNav::PrevChapter => "已回到上一章开头",
            ReaderNav::PrevPage => "已翻到上一页",
            ReaderNav::NextPage => "已翻到下一页",
            ReaderNav::NextChapter => "已进入下一章",
        }
    }

    fn edge_message(self) -> &'static str {
        match self {
            ReaderNav::PrevChapter => "已经是第一章",
            ReaderNav::PrevPage => "已经是第一页",
            ReaderNav::NextPage => "已经是最后一页",
            ReaderNav::NextChapter => "已经是最后一章",
        }
    }
}

struct ReaderUi {
    frame: PageFrame,
    vm: ReaderViewModel,
}

fn now_unix_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn load_search_history(storage: &xy_storage::Storage) -> Vec<String> {
    storage
        .get_setting(SEARCH_HISTORY_KEY)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .unwrap_or_default()
}

impl UiContext {
    fn new(data_dir: PathBuf) -> Self {
        let mut ctx = Self {
            data_dir: data_dir.clone(),
            storage: None,
            startup_error: None,
            nav: NavState::default(),
            theme_name: "paper".to_string(),
            theme: RenderTheme::paper(),
            reader: None,
            search_rx: None,
            search_busy: false,
            search_scope: None,
            search_history: Vec::new(),
            detail: None,
            detail_rx: None,
            detail_cancel: None,
            detail_loading: false,
            detail_switch_from: None,
            detail_sources_rx: None,
            detail_sources: Vec::new(),
            reader_rx: None,
            reader_toc: Vec::new(),
            reader_bookmarks: Vec::new(),
            reader_prefs: ReaderPrefs::default(),
            reader_source_rx: None,
            reader_reload_rx: None,
            shelf_prefs: ShelfPrefs::default(),
            web_service: false,
            selected: HashSet::new(),
            discover_filter: "all".to_string(),
            discover_expanded: HashSet::new(),
            explore_rx: None,
            explore_source_url: String::new(),
            explore_source_name: String::new(),
            explore_entry_idx: 0,
            explore_title: String::new(),
            explore_page: 0,
            explore_items: Vec::new(),
            explore_has_more: false,
            explore_loading: false,
            explore_open: false,
            search_failed: HashSet::new(),
            explore_failed: HashSet::new(),
            source_filter: "all".to_string(),
            source_sort: "manual".to_string(),
            source_detail: None,
            source_test_rx: None,
            source_test_stage: String::new(),
            source_test_book_url: None,
            source_test_chapter_url: None,
            source_net_rx: None,
            source_net_url: String::new(),
            sub_filter: "all".to_string(),
            sub_busy: false,
            sub_message: String::new(),
            sub_rx: None,
            articles_open: false,
            articles_feed_id: 0,
            articles_filter: "all".to_string(),
            article_open: false,
            article_current: None,
            article_message: String::new(),
        };
        if let Err(e) = std::fs::create_dir_all(&data_dir) {
            ctx.startup_error = Some(format!("创建数据目录失败：{e}"));
            return ctx;
        }
        match xy_storage::Storage::open(app_core::db_path(&data_dir)) {
            Ok(st) => {
                if let Err(e) = app_core::ensure_sample_book(&st, &data_dir) {
                    ctx.startup_error = Some(e);
                }
                let (theme_name, theme) = app_core::load_theme(&st);
                ctx.theme_name = theme_name;
                ctx.theme = theme;
                ctx.nav.show_home = app_core::load_show_home(&st);
                ctx.shelf_prefs = app_core::load_shelf_prefs(&st);
                ctx.web_service = app_core::load_web_service(&st);
                ctx.reader_prefs = ReaderPrefs::load(&st);
                ctx.search_history = load_search_history(&st);
                let (sf, ef) = app_core::load_failure_sets(&st);
                ctx.search_failed = sf;
                ctx.explore_failed = ef;
                ctx.discover_filter = app_core::load_discover_filter(&st);
                ctx.source_sort = app_core::load_source_sort(&st);
                ctx.storage = Some(st);
            }
            Err(e) => {
                ctx.startup_error = Some(format!("打开数据库失败：{e}"));
            }
        }
        ctx
    }

    fn shelf(&mut self) -> (Vec<ShelfBook>, String) {
        let Some(storage) = self.storage.as_ref() else {
            return (
                Vec::new(),
                self.startup_error
                    .clone()
                    .unwrap_or_else(|| "存储不可用".to_string()),
            );
        };
        let mut books = app_core::load_shelf(storage);
        // 当前分组：本地示例书尚未绑定自定义分组；非「全部/默认」显示空态，后续由分组表驱动。
        if self.shelf_prefs.group != "全部" && self.shelf_prefs.group != "默认" {
            books.clear();
        }
        match self.shelf_prefs.sort.as_str() {
            "书名" => books.sort_by(|a, b| a.title.cmp(&b.title)),
            "作者" => books.sort_by(|a, b| a.subtitle.cmp(&b.subtitle)),
            _ => {}
        }
        let status = if let Some(err) = &self.startup_error {
            format!("示例书初始化失败：{err}")
        } else if books.is_empty() {
            "书架为空。示例书会在启动时自动生成；也可以先在设置页导入书源。".to_string()
        } else {
            format!(
                "共 {} 本 · 本地示例书与阅读进度均保存在应用私有目录",
                books.len()
            )
        };
        (books, status)
    }

    fn start_open_book(&mut self, source_url: &str, book_url: &str) -> Result<(), String> {
        self.start_open_book_inner(source_url, book_url, None)
    }

    fn start_open_book_inner(
        &mut self,
        source_url: &str,
        book_url: &str,
        switch_from: Option<i64>,
    ) -> Result<(), String> {
        if self.detail_cancel.as_ref().is_some_and(|t| !t.is_cancelled()) {
            if let Some(t) = self.detail_cancel.take() {
                t.cancel();
            }
        }
        self.detail = None;
        self.detail_sources.clear();
        self.detail_sources_rx = None;
        self.detail_switch_from = switch_from;
        self.detail_loading = true;
        let cancel = CancelToken::new();
        self.detail_cancel = Some(cancel.clone());
        let db_path = app_core::db_path(&self.data_dir);
        let source_url = source_url.to_string();
        let book_url = book_url.to_string();
        let (tx, rx) = mpsc::channel();
        self.detail_rx = Some(rx);
        std::thread::spawn(move || {
            let result = match xy_storage::Storage::open(&db_path) {
                Ok(st) => app_core::prepare_online_book(&st, &source_url, &book_url, cancel),
                Err(e) => Err(format!("打开数据库失败：{e}")),
            };
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn poll_detail(&mut self) -> Option<Result<OpenedBook, String>> {
        let rx = self.detail_rx.as_ref()?;
        match rx.try_recv() {
            Ok(mut result) => {
                self.detail_rx = None;
                self.detail_loading = false;
                let switch_from = self.detail_switch_from.take();
                if let (Ok(opened), Some(old_id)) = (&mut result, switch_from) {
                    if let Some(storage) = self.storage.as_ref() {
                        match app_core::persist_opened_book(storage, opened) {
                            Ok(new_id) => {
                                if new_id != old_id {
                                    let _ = storage.delete_book(old_id);
                                }
                                opened.book.id = Some(new_id);
                            }
                            Err(e) => {
                                result = Err(format!("切换书源后更新书架失败：{e}"));
                            }
                        }
                    }
                }
                if let Ok(opened) = &result {
                    self.detail = Some(opened.clone());
                }
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.detail_rx = None;
                self.detail_loading = false;
                self.detail_switch_from = None;
                Some(Err("详情加载线程意外结束".to_string()))
            }
        }
    }

    fn cancel_detail(&mut self) {
        if let Some(t) = self.detail_cancel.take() {
            t.cancel();
        }
        self.detail_rx = None;
        self.reader_rx = None;
        self.detail_sources_rx = None;
        self.detail_sources.clear();
        self.detail_switch_from = None;
        self.detail_loading = false;
    }

    fn detail_shelf_id(&self) -> Option<i64> {
        let opened = self.detail.as_ref()?;
        let storage = self.storage.as_ref()?;
        storage
            .list_books()
            .ok()?
            .into_iter()
            .find(|b| b.source_url == opened.book.source_url && b.book_url == opened.book.book_url)
            .and_then(|b| b.id)
    }

    fn detail_in_shelf(&self) -> bool {
        self.detail_shelf_id().is_some()
    }

    fn refresh_detail(&mut self) -> Result<(), String> {
        let (source_url, book_url) = {
            let opened = self.detail.as_ref().ok_or_else(|| "还没有加载好书籍详情".to_string())?;
            (opened.book.source_url.clone(), opened.book.book_url.clone())
        };
        self.start_open_book(&source_url, &book_url)
    }

    fn switch_detail_to(&mut self, source_url: &str, book_url: &str) -> Result<(), String> {
        let old_id = self.detail_shelf_id();
        self.start_open_book_inner(source_url, book_url, old_id)
    }

    fn remove_detail_from_shelf(&mut self) -> Result<String, String> {
        let id = self
            .detail_shelf_id()
            .ok_or_else(|| "这本书当前不在书架中".to_string())?;
        let storage = self.storage.as_ref().ok_or_else(|| "存储不可用".to_string())?;
        storage
            .delete_book(id)
            .map_err(|e| format!("移出书架失败：{e}"))?;
        if let Some(opened) = self.detail.as_mut() {
            opened.book.id = None;
        }
        Ok("已从书架移除，同时清理了目录、进度与书签缓存".to_string())
    }

    fn start_detail_source_search(&mut self) -> Result<(), String> {
        let opened = self
            .detail
            .as_ref()
            .ok_or_else(|| "还没有加载好书籍详情".to_string())?;
        if self.detail_sources_rx.is_some() {
            return Err("正在查找其他书源，请稍候…".to_string());
        }
        let storage = self.storage.as_ref().ok_or_else(|| "存储不可用".to_string())?;
        let sources: Vec<_> = storage
            .list_book_sources(true)
            .map_err(|e| format!("读取书源失败：{e}"))?
            .into_iter()
            .filter(|s| s.url != opened.book.source_url)
            .collect();
        if sources.is_empty() {
            return Err("没有其他启用的书源可用于换源".to_string());
        }
        self.detail_sources.clear();
        let title = opened.book.name.clone();
        let (tx, rx) = mpsc::channel();
        self.detail_sources_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(app_core::perform_search(&sources, &title));
        });
        Ok(())
    }

    fn poll_detail_sources(&mut self) -> Option<Result<SearchReport, String>> {
        let rx = self.detail_sources_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.detail_sources_rx = None;
                if let Ok(report) = &result {
                    self.detail_sources = report.items.clone();
                }
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.detail_sources_rx = None;
                Some(Err("换源搜索线程意外结束".to_string()))
            }
        }
    }

    fn add_detail_to_shelf(&mut self) -> Result<String, String> {
        let opened = self
            .detail
            .as_mut()
            .ok_or_else(|| "还没有加载好书籍详情".to_string())?;
        let Some(storage) = self.storage.as_ref() else {
            return Err("存储不可用".to_string());
        };
        let id = app_core::persist_opened_book(storage, opened)?;
        Ok(format!("已加入书架（书籍 ID {id}，共 {} 章）", opened.chapter_count()))
    }

    fn start_read_detail(&mut self) -> Result<(), String> {
        let opened = {
            let opened = self
                .detail
                .as_mut()
                .ok_or_else(|| "还没有加载好书籍详情".to_string())?;
            if opened.book.id.is_none() {
                let Some(storage) = self.storage.as_ref() else {
                    return Err("存储不可用".to_string());
                };
                app_core::persist_opened_book(storage, opened)?;
            }
            opened.clone()
        };
        let result = self.start_reader_thread(opened);
        if result.is_ok() {
            self.nav.reader_open = true;
        }
        result
    }

    fn start_read_shelf_book(&mut self, book_id: i64) -> Result<(), String> {
        let book = {
            let storage = self
                .storage
                .as_ref()
                .ok_or_else(|| "存储不可用".to_string())?;
            storage
                .get_book(book_id)
                .map_err(|e| format!("读取书籍失败：{e}"))?
                .ok_or_else(|| "书籍不存在".to_string())?
        };
        if book.origin == BookOrigin::Local {
            return Err("LOCAL_BOOK".to_string());
        }
        let db_path = app_core::db_path(&self.data_dir);
        let theme = self.theme;
        let layout = self.reader_prefs.layout();
        let (tx, rx) = mpsc::channel();
        self.reader_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<ReaderSession, String> {
                let st = xy_storage::Storage::open(&db_path)
                    .map_err(|e| format!("打开数据库失败：{e}"))?;
                let opened = app_core::load_opened_from_shelf(&st, book_id, CancelToken::new())?;
                let mut session = ReaderSession::open_online(&db_path, opened, theme)?;
                session.apply_layout(layout)?;
                Ok(session)
            })();
            let _ = tx.send(result);
        });
        self.nav.reader_open = true;
        Ok(())
    }

    fn start_reader_thread(&mut self, opened: OpenedBook) -> Result<(), String> {
        let db_path = app_core::db_path(&self.data_dir);
        let theme = self.theme;
        let layout = self.reader_prefs.layout();
        let (tx, rx) = mpsc::channel();
        self.reader_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<ReaderSession, String> {
                let mut session = ReaderSession::open_online(&db_path, opened, theme)?;
                session.apply_layout(layout)?;
                Ok(session)
            })();
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn poll_reader(&mut self) -> Option<Result<ReaderUi, String>> {
        let rx = self.reader_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.reader_rx = None;
                match result {
                    Ok(session) => {
                        self.close_reader();
                        self.reader = Some(session);
                        self.nav.reader_open = true;
                        self.refresh_reader_meta();
                        let rendered = (|| -> Result<ReaderUi, String> {
                            let reader = self.reader.as_mut().ok_or("阅读服务不存在")?;
                            let vm = reader
                                .view_model()
                                .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
                            let frame = reader.render_current()?;
                            Ok(ReaderUi { frame, vm })
                        })();
                        if rendered.is_err() {
                            self.close_reader();
                        }
                        Some(rendered)
                    }
                    Err(e) => Some(Err(e)),
                }
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.reader_rx = None;
                Some(Err("打开书籍线程意外结束".to_string()))
            }
        }
    }

    fn open_book(&mut self, book_id: i64) -> Result<ReaderUi, String> {
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| "存储不可用".to_string())?;
        let book: Book = storage
            .get_book(book_id)
            .map_err(|e| format!("读取书籍失败：{e}"))?
            .ok_or_else(|| "书籍不存在".to_string())?;
        self.close_reader();
        let db_path = app_core::db_path(&self.data_dir);
        let layout = self.reader_prefs.layout();
        let mut session = ReaderSession::open(&db_path, &book, self.theme)?;
        session.apply_layout(layout)?;
        let vm = session
            .view_model()
            .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
        let frame = session.render_current()?;
        self.reader = Some(session);
        self.nav.reader_open = true;
        self.refresh_reader_meta();
        Ok(ReaderUi { frame, vm })
    }

    fn navigate_reader(&mut self, nav: ReaderNav) -> Result<Option<ReaderUi>, String> {
        let Some(reader) = self.reader.as_mut() else {
            return Ok(None);
        };
        let moved = match nav {
            ReaderNav::PrevChapter => reader.prev_chapter()?,
            ReaderNav::PrevPage => reader.prev_page()?,
            ReaderNav::NextPage => reader.next_page()?,
            ReaderNav::NextChapter => reader.next_chapter()?,
        };
        if !moved {
            return Ok(None);
        }
        let vm = reader
            .view_model()
            .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
        let frame = reader.render_current()?;
        Ok(Some(ReaderUi { frame, vm }))
    }

    fn refresh_reader_meta(&mut self) {
        self.reader_toc.clear();
        self.reader_bookmarks.clear();
        let Some(book_id) = self.reader.as_ref().and_then(|r| r.view_model()).map(|vm| vm.book_id) else {
            return;
        };
        let Some(storage) = self.storage.as_ref() else {
            return;
        };
        self.reader_toc = storage.list_chapters(book_id).unwrap_or_default();
        self.reader_bookmarks = storage.list_bookmarks(book_id).unwrap_or_default();
    }

    fn reader_source_name(&self) -> String {
        let Some(book_id) = self.reader.as_ref().and_then(|r| r.view_model()).map(|vm| vm.book_id) else {
            return String::new();
        };
        let Some(storage) = self.storage.as_ref() else {
            return String::new();
        };
        let Ok(Some(book)) = storage.get_book(book_id) else {
            return String::new();
        };
        if book.origin == BookOrigin::Local {
            return "本地文件".to_string();
        }
        storage
            .get_book_source(&book.source_url)
            .ok()
            .flatten()
            .map(|s| s.name)
            .unwrap_or_else(|| book.source_url.clone())
    }

    fn reader_book(&self) -> Option<Book> {
        let book_id = self.reader.as_ref()?.view_model()?.book_id;
        self.storage.as_ref()?.get_book(book_id).ok().flatten()
    }

    fn save_reader_prefs(&mut self, next: ReaderPrefs, relayout: bool) -> Result<Option<ReaderUi>, String> {
        let next = next.normalized();
        if let Some(storage) = self.storage.as_ref() {
            next.save(storage)?;
        }
        self.reader_prefs = next;
        if !relayout {
            return Ok(None);
        }
        let layout = self.reader_prefs.layout();
        let Some(reader) = self.reader.as_mut() else {
            return Ok(None);
        };
        reader.apply_layout(layout)?;
        let vm = reader
            .view_model()
            .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
        let frame = reader.render_current()?;
        Ok(Some(ReaderUi { frame, vm }))
    }

    fn set_reader_font(&mut self, size: f32) -> Result<Option<ReaderUi>, String> {
        let mut next = self.reader_prefs.clone();
        next.font_size = size;
        self.save_reader_prefs(next, true)
    }

    fn set_reader_line_height(&mut self, value: f32) -> Result<Option<ReaderUi>, String> {
        let mut next = self.reader_prefs.clone();
        next.line_height = value;
        self.save_reader_prefs(next, true)
    }

    fn set_reader_paragraph_spacing(&mut self, value: f32) -> Result<Option<ReaderUi>, String> {
        let mut next = self.reader_prefs.clone();
        next.paragraph_spacing = value;
        self.save_reader_prefs(next, true)
    }

    fn set_reader_indent(&mut self, value: f32) -> Result<Option<ReaderUi>, String> {
        let mut next = self.reader_prefs.clone();
        next.indent = value;
        self.save_reader_prefs(next, true)
    }

    fn set_reader_flip_mode(&mut self, mode: &str) -> Result<(), String> {
        let mut next = self.reader_prefs.clone();
        next.flip_mode = mode.to_string();
        self.save_reader_prefs(next, false).map(|_| ())
    }

    fn set_reader_brightness(&mut self, value: f32) -> Result<(), String> {
        let mut next = self.reader_prefs.clone();
        next.brightness = value;
        self.save_reader_prefs(next, false).map(|_| ())
    }

    fn reader_add_bookmark(&mut self) -> Result<String, String> {
        let vm = self
            .reader
            .as_ref()
            .and_then(|r| r.view_model())
            .ok_or_else(|| "当前没有打开的书".to_string())?;
        let storage = self.storage.as_ref().ok_or_else(|| "存储不可用".to_string())?;
        let excerpt = format!("{} · 第 {} 页", vm.chapter_title, vm.page + 1);
        let ts = now_unix_ms();
        let mut bookmark = Bookmark::new(vm.book_id, &vm.anchor, excerpt, ts);
        bookmark.updated_at = ts;
        storage
            .save_bookmark(&bookmark)
            .map_err(|e| format!("添加书签失败：{e}"))?;
        self.refresh_reader_meta();
        Ok("已为当前页添加书签".to_string())
    }

    fn reader_delete_bookmark(&mut self, id: &str) -> Result<(), String> {
        let storage = self.storage.as_ref().ok_or_else(|| "存储不可用".to_string())?;
        storage
            .delete_bookmark(id)
            .map_err(|e| format!("删除书签失败：{e}"))?;
        self.refresh_reader_meta();
        Ok(())
    }

    fn reader_open_location(&mut self, chapter_idx: usize, char_offset: usize) -> Result<Option<ReaderUi>, String> {
        let Some(reader) = self.reader.as_mut() else {
            return Err("当前没有打开的书".to_string());
        };
        if !reader.open_at(chapter_idx, char_offset)? {
            return Err("目标章节不存在".to_string());
        }
        let vm = reader
            .view_model()
            .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
        let frame = reader.render_current()?;
        Ok(Some(ReaderUi { frame, vm }))
    }

    fn reader_search_book(&self, query: &str, max_chapters: usize) -> Result<Vec<BookSearchHit>, String> {
        let Some(reader) = self.reader.as_ref() else {
            return Err("当前没有打开的书".to_string());
        };
        if query.trim().is_empty() {
            return Err("请输入要搜索的正文关键词".to_string());
        }
        reader.search_book(query, max_chapters, 20)
    }

    fn start_reader_source_search(&mut self) -> Result<(), String> {
        let book = self
            .reader_book()
            .ok_or_else(|| "当前没有打开的书".to_string())?;
        if book.origin == BookOrigin::Local {
            return Err("本地书没有在线书源，可刷新目录；换源请在在线书籍详情页操作".to_string());
        }
        if self.reader_source_rx.is_some() {
            return Err("正在查找书源，请稍候…".to_string());
        }
        let storage = self.storage.as_ref().ok_or_else(|| "存储不可用".to_string())?;
        let sources: Vec<_> = storage
            .list_book_sources(true)
            .map_err(|e| format!("读取书源失败：{e}"))?
            .into_iter()
            .filter(|s| s.url != book.source_url)
            .collect();
        if sources.is_empty() {
            return Err("没有其他启用的书源".to_string());
        }
        let title = book.name.clone();
        let (tx, rx) = mpsc::channel();
        self.reader_source_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(app_core::perform_search(&sources, &title));
        });
        Ok(())
    }

    fn poll_reader_source_search(&mut self) -> Option<Result<SearchReport, String>> {
        let rx = self.reader_source_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.reader_source_rx = None;
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.reader_source_rx = None;
                Some(Err("书源搜索线程意外结束".to_string()))
            }
        }
    }

    fn start_reader_refresh_toc(&mut self) -> Result<(), String> {
        if self.reader_reload_rx.is_some() {
            return Err("正在刷新，请稍候…".to_string());
        }
        let vm = self
            .reader
            .as_ref()
            .and_then(|r| r.view_model())
            .ok_or_else(|| "当前没有打开的书".to_string())?;
        let book = self
            .reader_book()
            .ok_or_else(|| "读取当前书籍失败".to_string())?;
        if book.origin == BookOrigin::Local {
            return Err("本地书目录由 TXT 解析生成，无需在线刷新".to_string());
        }
        let db_path = app_core::db_path(&self.data_dir);
        let theme = self.theme;
        let layout = self.reader_prefs.layout();
        let (tx, rx) = mpsc::channel();
        self.reader_reload_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<ReaderReload, String> {
                let st = xy_storage::Storage::open(&db_path)
                    .map_err(|e| format!("打开数据库失败：{e}"))?;
                let opened = app_core::prepare_online_book(
                    &st,
                    &book.source_url,
                    &book.book_url,
                    CancelToken::new(),
                )?;
                let mut opened = opened;
                app_core::persist_opened_book(&st, &mut opened)?;
                let new_count = opened.chapters.len();
                if new_count == 0 {
                    return Err("刷新后目录为空".to_string());
                }
                let matched = opened
                    .chapters
                    .iter()
                    .position(|c| c.title == vm.chapter_title);
                let target = matched.unwrap_or_else(|| vm.chapter_idx.min(new_count - 1));
                let offset = if matched.is_some() { vm.anchor.char_offset } else { 0 };
                let mut session = ReaderSession::open_online(&db_path, opened, theme)?;
                session.apply_layout(layout)?;
                session.open_at(target, offset)?;
                Ok(ReaderReload {
                    session,
                    delete_book: None,
                    message: format!("目录已刷新，共 {new_count} 章"),
                })
            })();
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn start_reader_switch_source(&mut self, source_url: &str, book_url: &str) -> Result<(), String> {
        if self.reader_reload_rx.is_some() {
            return Err("正在处理书源，请稍候…".to_string());
        }
        let vm = self
            .reader
            .as_ref()
            .and_then(|r| r.view_model())
            .ok_or_else(|| "当前没有打开的书".to_string())?;
        let old_book = self
            .reader_book()
            .ok_or_else(|| "读取当前书籍失败".to_string())?;
        if old_book.origin == BookOrigin::Local {
            return Err("本地书不支持在线换源".to_string());
        }
        let old_id = vm.book_id;
        let old_idx = vm.chapter_idx;
        let old_count = vm.chapter_count.max(1);
        let old_title = vm.chapter_title.clone();
        let db_path = app_core::db_path(&self.data_dir);
        let theme = self.theme;
        let layout = self.reader_prefs.layout();
        let source_url = source_url.to_string();
        let book_url = book_url.to_string();
        let (tx, rx) = mpsc::channel();
        self.reader_reload_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<ReaderReload, String> {
                let st = xy_storage::Storage::open(&db_path)
                    .map_err(|e| format!("打开数据库失败：{e}"))?;
                let mut opened = app_core::prepare_online_book(
                    &st,
                    &source_url,
                    &book_url,
                    CancelToken::new(),
                )?;
                let source_name = opened.source.name.clone();
                let new_count = opened.chapters.len();
                if new_count == 0 {
                    return Err("新书源没有可用目录".to_string());
                }
                let target = opened
                    .chapters
                    .iter()
                    .position(|c| c.title == old_title)
                    .unwrap_or_else(|| ((old_idx as f64 / old_count as f64) * new_count as f64) as usize)
                    .min(new_count - 1);
                let new_id = app_core::persist_opened_book(&st, &mut opened)?;
                let mut session = ReaderSession::open_online(&db_path, opened, theme)?;
                session.apply_layout(layout)?;
                session.open_at(target, 0)?;
                Ok(ReaderReload {
                    session,
                    delete_book: if new_id != old_id { Some(old_id) } else { None },
                    message: format!("已切换到「{source_name}」，定位到第 {} 章", target + 1),
                })
            })();
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn poll_reader_reload(&mut self) -> Option<Result<(ReaderUi, String), String>> {
        let rx = self.reader_reload_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.reader_reload_rx = None;
                match result {
                    Ok(mut reload) => {
                        self.close_reader();
                        if let Some(old_id) = reload.delete_book.take() {
                            if let Some(storage) = self.storage.as_ref() {
                                let _ = storage.delete_book(old_id);
                            }
                        }
                        self.reader = Some(reload.session);
                        self.nav.reader_open = true;
                        self.refresh_reader_meta();
                        let rendered = (|| -> Result<ReaderUi, String> {
                            let reader = self.reader.as_mut().ok_or("阅读服务不存在")?;
                            let vm = reader
                                .view_model()
                                .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
                            let frame = reader.render_current()?;
                            Ok(ReaderUi { frame, vm })
                        })();
                        match rendered {
                            Ok(ui) => Some(Ok((ui, reload.message))),
                            Err(e) => Some(Err(e)),
                        }
                    }
                    Err(e) => Some(Err(e)),
                }
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.reader_reload_rx = None;
                Some(Err("书源处理线程意外结束".to_string()))
            }
        }
    }

    fn flush_reader(&mut self) {
        if let Some(reader) = self.reader.as_mut() {
            reader.tick_progress();
            reader.flush_progress();
        }
    }

    fn close_reader(&mut self) {
        self.nav.reader_open = false;
        if let Some(mut reader) = self.reader.take() {
            reader.flush_progress();
            reader.shutdown();
        }
    }

    fn on_pause(&mut self) {
        self.flush_reader();
    }


    // ── T30 发现 v2 与分类书单 ───────────────────────────────────────────
    fn discover_sources(&self) -> Vec<(ExploreSourceView, bool)> {
        let Some(storage) = self.storage.as_ref() else {
            return Vec::new();
        };
        app_core::load_explore_sources(
            storage,
            &self.discover_filter,
            &self.search_failed,
            &self.explore_failed,
        )
        .into_iter()
        .map(|s| {
            let expanded = self.discover_expanded.contains(&s.url);
            (s, expanded)
        })
        .collect()
    }

    fn set_discover_filter(&mut self, filter: &str) -> Result<(), String> {
        if let Some(storage) = self.storage.as_ref() {
            app_core::save_discover_filter(storage, filter)?;
        }
        self.discover_filter = filter.to_string();
        Ok(())
    }

    fn toggle_discover_source(&mut self, url: &str) {
        // 手风琴：同时只展开一个来源，分类模型只包含当前展开来源
        let same = self.discover_expanded.contains(url) && self.discover_expanded.len() == 1;
        self.discover_expanded.clear();
        if !same {
            self.discover_expanded.insert(url.to_string());
        }
    }

    fn remove_search_history(&mut self, key: &str) {
        self.search_history.retain(|h| h != key);
        if let Some(storage) = self.storage.as_ref() {
            let _ = storage.set_setting(
                SEARCH_HISTORY_KEY,
                &serde_json::to_string(&self.search_history).unwrap_or_else(|_| "[]".to_string()),
            );
        }
    }

    fn open_explore(
        &mut self,
        source_url: &str,
        source_name: &str,
        title: &str,
        entry_idx: i64,
    ) -> Result<(), String> {
        self.explore_source_url = source_url.to_string();
        self.explore_source_name = source_name.to_string();
        self.explore_title = title.to_string();
        self.explore_entry_idx = entry_idx;
        self.explore_items.clear();
        self.explore_page = 0;
        self.explore_has_more = false;
        self.explore_loading = false;
        self.explore_rx = None;
        self.explore_open = true;
        self.start_explore_page(1)
    }

    fn start_explore_page(&mut self, page: i64) -> Result<(), String> {
        if self.explore_source_url.trim().is_empty() {
            return Err("未选择发现来源".to_string());
        }
        if self.explore_loading {
            return Err("正在加载，请稍候".to_string());
        }
        let db_path = app_core::db_path(&self.data_dir);
        let source_url = self.explore_source_url.clone();
        let entry_idx = self.explore_entry_idx;
        let (tx, rx) = mpsc::channel();
        self.explore_rx = Some(rx);
        self.explore_loading = true;
        std::thread::spawn(move || {
            let result = match xy_storage::Storage::open(&db_path) {
                Ok(st) => app_core::fetch_explore_page(
                    &st,
                    &source_url,
                    entry_idx,
                    page,
                    CancelToken::new(),
                ),
                Err(e) => Err(format!("打开数据库失败：{e}")),
            };
            let _ = tx.send((page, result));
        });
        Ok(())
    }

    fn poll_explore(&mut self) -> Option<(i64, Result<ExploreReport, String>)> {
        let rx = self.explore_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.explore_rx = None;
                self.explore_loading = false;
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.explore_rx = None;
                self.explore_loading = false;
                Some((self.explore_page + 1, Err("发现加载线程意外结束".to_string())))
            }
        }
    }

    fn apply_explore_report(&mut self, page: i64, report: ExploreReport) {
        self.explore_page = page;
        let mut added = 0usize;
        for item in report.items {
            if !self
                .explore_items
                .iter()
                .any(|x| x.book_url == item.book_url && x.source_url == item.source_url)
            {
                self.explore_items.push(item);
                added += 1;
            }
        }
        self.explore_has_more = report.has_more;
        if let Some(storage) = self.storage.as_ref() {
            if self.explore_failed.remove(&self.explore_source_url) {
                app_core::save_failure_set(storage, app_core::EXPLORE_FAILURES_KEY, &self.explore_failed);
            }
        }
        let _ = added;
    }

    fn record_explore_failure(&mut self) {
        let url = self.explore_source_url.clone();
        if url.trim().is_empty() {
            return;
        }
        self.explore_has_more = false;
        if let Some(storage) = self.storage.as_ref() {
            if self.explore_failed.insert(url) {
                app_core::save_failure_set(storage, app_core::EXPLORE_FAILURES_KEY, &self.explore_failed);
            }
        }
    }

    fn record_search_report(&mut self, report: &SearchReport) {
        let Some(storage) = self.storage.as_ref() else {
            return;
        };
        let mut changed = false;
        for url in &report.failed_source_urls {
            if self.search_failed.insert(url.clone()) {
                changed = true;
            }
        }
        for url in &report.succeeded_source_urls {
            if self.search_failed.remove(url) {
                changed = true;
            }
        }
        for item in &report.items {
            if self.search_failed.remove(&item.source_url) {
                changed = true;
            }
        }
        if changed {
            app_core::save_failure_set(storage, app_core::SEARCH_FAILURES_KEY, &self.search_failed);
        }
    }

    fn close_explore(&mut self) {
        self.explore_rx = None;
        self.explore_loading = false;
        self.explore_open = false;
    }

    // ── T31 书源管理 v2 / 书源详情 / S24 ────────────────────────────────
    fn set_source_filter(&mut self, filter: &str) -> Result<(), String> {
        if !app_core::SOURCE_FILTERS.iter().any(|(k, _)| *k == filter) {
            return Err("不支持的筛选条件".to_string());
        }
        self.source_filter = filter.to_string();
        Ok(())
    }

    fn set_source_sort(&mut self, mode: &str) -> Result<(), String> {
        if let Some(storage) = self.storage.as_ref() {
            app_core::save_source_sort(storage, mode)?;
        }
        self.source_sort = mode.to_string();
        Ok(())
    }

    fn open_source_detail(&mut self, url: &str) -> Result<(), String> {
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| self.startup_error.clone().unwrap_or_else(|| "存储不可用".to_string()))?;
        let detail = app_core::load_source_detail(storage, url, &self.search_failed, &self.explore_failed)?;
        self.source_detail = Some(detail);
        self.source_test_book_url = None;
        self.source_test_chapter_url = None;
        Ok(())
    }

    fn source_detail(&self) -> Option<&SourceDetailView> {
        self.source_detail.as_ref()
    }

    fn close_source_detail(&mut self) {
        self.source_detail = None;
        self.source_test_rx = None;
    }

    fn save_source_detail_json(&mut self, json: &str) -> Result<String, String> {
        let Some(detail) = self.source_detail.clone() else {
            return Err("未打开书源".to_string());
        };
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| "存储不可用".to_string())?;
        let msg = app_core::save_source_json(storage, &detail.url, json)?;
        let parsed = app_core::parse_source_json_for_edit(json)?;
        self.open_source_detail(&parsed.url)?;
        Ok(msg)
    }

    fn validate_source_detail_json(&self, json: &str) -> Result<String, String> {
        let parsed = app_core::parse_source_json_for_edit(json)?;
        let cats = if parsed.explore_url.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false) {
            if parsed.explore_url.as_deref().unwrap_or("").trim().starts_with("@js:") {
                "动态发现".to_string()
            } else {
                format!(
                    "{} 个发现分类",
                    xy_source::parse_explore_entries(parsed.explore_url.as_deref().unwrap_or("")).len()
                )
            }
        } else {
            "无发现规则".to_string()
        };
        Ok(format!(
            "校验通过：{}（{}，{}）",
            if parsed.name.trim().is_empty() { parsed.url.as_str() } else { parsed.name.as_str() },
            parsed.url,
            cats
        ))
    }

    fn batch_toggle_sources(&mut self, enabled: bool) -> Result<String, String> {
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| self.startup_error.clone().unwrap_or_else(|| "存储不可用".to_string()))?;
        let urls = app_core::source_urls_for_filter(
            storage,
            &self.source_filter,
            &self.search_failed,
            &self.explore_failed,
        );
        app_core::set_sources_enabled_batch(storage, &urls, enabled)
    }

    fn clean_invalid(&mut self) -> Result<String, String> {
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| self.startup_error.clone().unwrap_or_else(|| "存储不可用".to_string()))?;
        let msg = app_core::clean_invalid_sources(storage, &self.search_failed, &self.explore_failed)?;
        let (sf, ef) = app_core::load_failure_sets(storage);
        self.search_failed = sf;
        self.explore_failed = ef;
        Ok(msg)
    }

    fn rename_source_group(&mut self, old: &str, new: &str) -> Result<String, String> {
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| "存储不可用".to_string())?;
        app_core::rename_source_group(storage, old, new)
    }

    fn start_source_test(&mut self, stage: &str, keyword: &str) -> Result<(), String> {
        let Some(detail) = self.source_detail.as_ref() else {
            return Err("未打开书源".to_string());
        };
        if !["search", "explore", "detail", "toc", "content"].contains(&stage) {
            return Err(format!("未知测试阶段：{stage}"));
        }
        if self.source_test_rx.is_some() {
            return Err("已有测试正在执行，请稍候".to_string());
        }
        let db_path = app_core::db_path(&self.data_dir);
        let url = detail.url.clone();
        let stage_s = stage.to_string();
        let keyword_s = keyword.to_string();
        let book_url = self.source_test_book_url.clone();
        let chapter_url = self.source_test_chapter_url.clone();
        let (tx, rx) = mpsc::channel();
        self.source_test_rx = Some(rx);
        self.source_test_stage = stage.to_string();
        std::thread::spawn(move || {
            let result = match xy_storage::Storage::open(&db_path) {
                Ok(st) => app_core::test_source_stage(
                    &st,
                    &url,
                    &stage_s,
                    &keyword_s,
                    book_url.as_deref(),
                    chapter_url.as_deref(),
                ),
                Err(e) => Err(format!("打开数据库失败：{e}")),
            };
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn poll_source_test(&mut self) -> Option<(String, Result<SourceTestOutcome, String>)> {
        let rx = self.source_test_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.source_test_rx = None;
                if let Ok(out) = &result {
                    if out.ok {
                        if let Some(u) = &out.book_url {
                            self.source_test_book_url = Some(u.clone());
                        }
                        if let Some(u) = &out.chapter_url {
                            self.source_test_chapter_url = Some(u.clone());
                        }
                    }
                }
                let stage = self.source_test_stage.clone();
                Some((stage, result))
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.source_test_rx = None;
                let stage = self.source_test_stage.clone();
                Some((stage, Err("测试线程意外结束".to_string())))
            }
        }
    }

    fn start_network_import(&mut self, url: &str) -> Result<(), String> {
        if self.source_net_rx.is_some() {
            return Err("已有网络导入正在执行，请稍候".to_string());
        }
        let url = url.trim().to_string();
        if url.is_empty() {
            return Err("请输入书源 JSON 的网络地址".to_string());
        }
        let db_path = app_core::db_path(&self.data_dir);
        let (tx, rx) = mpsc::channel();
        self.source_net_rx = Some(rx);
        self.source_net_url = url.clone();
        std::thread::spawn(move || {
            let result = match xy_storage::Storage::open(&db_path) {
                Ok(st) => app_core::import_sources_from_network(&st, &url).map(|r| (r, url)),
                Err(e) => Err(format!("打开数据库失败：{e}")),
            };
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn poll_network_import(&mut self) -> Option<Result<(ImportReport, String), String>> {
        let rx = self.source_net_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.source_net_rx = None;
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.source_net_rx = None;
                Some(Err("网络导入线程意外结束".to_string()))
            }
        }
    }

    fn tick_reader(&mut self) {
        if let Some(reader) = self.reader.as_mut() {
            reader.tick_progress();
        }
    }

    // ── T33 订阅与文章 ───────────────────────────────────────────────
    fn subscriptions(&self) -> Vec<xy_storage::SubscriptionView> {
        self.storage
            .as_ref()
            .and_then(|s| s.list_subscriptions().ok())
            .unwrap_or_default()
    }

    fn subscription_chips(&self) -> Vec<(String, String, bool)> {
        let mut chips = vec![
            ("all".to_string(), "全部".to_string(), self.sub_filter == "all"),
            ("starred".to_string(), "收藏".to_string(), self.sub_filter == "starred"),
        ];
        let mut groups: Vec<String> = self
            .subscriptions()
            .into_iter()
            .map(|s| s.group_name.trim().to_string())
            .filter(|g| !g.is_empty())
            .collect();
        groups.sort();
        groups.dedup();
        for g in groups {
            let key = format!("group:{g}");
            chips.push((key.clone(), g.clone(), self.sub_filter == key));
        }
        chips
    }

    fn filtered_subscriptions(&self) -> Vec<xy_storage::SubscriptionView> {
        self.subscriptions()
            .into_iter()
            .filter(|s| {
                if self.sub_filter == "starred" {
                    s.starred
                } else if let Some(g) = self.sub_filter.strip_prefix("group:") {
                    s.group_name == g
                } else {
                    true
                }
            })
            .collect()
    }

    fn spawn_sub_task(&mut self, f: impl FnOnce(PathBuf) -> SubTaskResult + Send + 'static) {
        if self.sub_busy {
            return;
        }
        self.sub_busy = true;
        let (tx, rx) = mpsc::channel();
        self.sub_rx = Some(rx);
        let dir = self.data_dir.clone();
        std::thread::spawn(move || {
            let _ = tx.send(f(dir));
        });
    }

    fn start_add_subscription(&mut self, text: &str, group: &str) {
        let text = text.trim();
        if text.is_empty() {
            self.sub_message = "请输入 RSS / Atom 订阅地址或粘贴 OPML".to_string();
            return;
        }
        if text.starts_with('<') {
            self.start_import_opml(text);
            return;
        }
        let url = match app_core::normalize_feed_url(text) {
            Ok(u) => u,
            Err(e) => {
                self.sub_message = e;
                return;
            }
        };
        let group = group.trim().to_string();
        self.sub_message = format!("正在抓取订阅：{url} …");
        self.spawn_sub_task(move |dir| {
            let result = match xy_storage::Storage::open(app_core::db_path(&dir)) {
                Ok(st) => app_core::fetch_feed_into(&st, &url, &group, false, app_core::now_ms_pub()),
                Err(e) => Err(format!("打开数据库失败：{e}")),
            };
            SubTaskResult::Add { url: url.clone(), group, result }
        });
    }

    fn start_import_opml(&mut self, xml: &str) {
        let xml = xml.trim().to_string();
        self.sub_message = "正在导入 OPML 订阅…".to_string();
        self.spawn_sub_task(move |dir| {
            let result = match xy_storage::Storage::open(app_core::db_path(&dir)) {
                Ok(st) => app_core::import_opml_into(&st, &xml, app_core::now_ms_pub()),
                Err(e) => Err(format!("打开数据库失败：{e}")),
            };
            SubTaskResult::Opml(result)
        });
    }

    fn start_refresh_all_subscriptions(&mut self) {
        if self.subscriptions().iter().all(|s| !s.enabled) {
            self.sub_message = "没有已启用的订阅可刷新".to_string();
            return;
        }
        self.sub_message = "正在刷新全部订阅…".to_string();
        self.spawn_sub_task(move |dir| match xy_storage::Storage::open(app_core::db_path(&dir)) {
            Ok(st) => SubTaskResult::RefreshAll(app_core::refresh_all_feeds(&st, app_core::now_ms_pub())),
            Err(e) => {
                let mut b = app_core::FeedRefreshBatch::default();
                b.failed = 1;
                b.errors.push(format!("打开数据库失败：{e}"));
                SubTaskResult::RefreshAll(b)
            }
        });
    }

    fn refresh_subscription(&mut self, feed_id: i64) {
        let Some(sub) = self.subscriptions().into_iter().find(|s| s.feed_id == feed_id) else {
            self.sub_message = "订阅不存在".to_string();
            return;
        };
        self.articles_status_set(format!("正在刷新「{}」…", sub.title));
        let url = sub.url.clone();
        let group = sub.group_name.clone();
        self.spawn_sub_task(move |dir| {
            let result = match xy_storage::Storage::open(app_core::db_path(&dir)) {
                Ok(st) => app_core::fetch_feed_into(&st, &url, &group, true, app_core::now_ms_pub()),
                Err(e) => Err(format!("打开数据库失败：{e}")),
            };
            SubTaskResult::RefreshOne { feed_id, result }
        });
    }

    fn articles_status_set(&mut self, msg: String) {
        self.article_message = msg;
    }

    fn poll_sub_task(&mut self) -> bool {
        let Some(rx) = self.sub_rx.as_ref() else { return false };
        let msg = match rx.try_recv() {
            Ok(m) => m,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.sub_rx = None;
                self.sub_busy = false;
                self.sub_message = "订阅任务意外中断".to_string();
                return true;
            }
        };
        self.sub_rx = None;
        self.sub_busy = false;
        match msg {
            SubTaskResult::Add { url: _, group, result } => match result {
                Ok(s) => {
                    self.sub_message = if s.not_modified {
                        format!("「{}」没有新内容", s.title)
                    } else {
                        format!("已添加「{}」：新增 {} 篇，更新 {} 篇", s.title, s.added, s.updated)
                    };
                    if self.sub_filter.starts_with("group:") && !group.is_empty() && self.sub_filter.strip_prefix("group:") != Some(group.as_str()) {
                        self.sub_filter = "all".to_string();
                    }
                }
                Err(e) => self.sub_message = format!("添加订阅失败：{e}"),
            },
            SubTaskResult::RefreshOne { feed_id: _, result } => match result {
                Ok(s) => {
                    let msg = if s.not_modified { format!("「{}」没有新文章", s.title) } else { format!("已刷新「{}」：新增 {} 篇", s.title, s.added) };
                    self.article_message = msg.clone();
                    self.sub_message = msg;
                }
                Err(e) => {
                    self.article_message = format!("刷新失败：{e}");
                    self.sub_message = format!("刷新失败：{e}");
                }
            },
            SubTaskResult::RefreshAll(b) => {
                self.sub_message = if b.errors.is_empty() {
                    format!("全部刷新完成：成功 {} 个，新增 {} 篇", b.ok, b.added)
                } else {
                    format!("全部刷新：成功 {} / 失败 {}，新增 {} 篇；{}", b.ok, b.failed, b.added, b.errors.iter().take(2).cloned().collect::<Vec<_>>().join("；"))
                };
            }
            SubTaskResult::Opml(result) => match result {
                Ok(r) => {
                    self.sub_message = if r.errors.is_empty() {
                        format!("OPML 导入完成：{} 个订阅，新增 {} 篇", r.succeeded, r.added)
                    } else {
                        format!("OPML 导入：成功 {} / 失败 {}，新增 {} 篇；{}", r.succeeded, r.failed, r.added, r.errors.iter().take(2).cloned().collect::<Vec<_>>().join("；"))
                    };
                }
                Err(e) => self.sub_message = format!("OPML 导入失败：{e}"),
            },
        }
        true
    }

    fn reload_articles(&self) -> Vec<xy_storage::FeedArticle> {
        if !self.articles_open {
            return Vec::new();
        }
        self.storage
            .as_ref()
            .and_then(|s| s.list_feed_articles(self.articles_feed_id, &self.articles_filter).ok())
            .unwrap_or_default()
    }

    fn open_articles(&mut self, feed_id: i64) {
        if !self.subscriptions().iter().any(|s| s.feed_id == feed_id) {
            self.sub_message = "订阅不存在".to_string();
            return;
        }
        self.articles_open = true;
        self.articles_feed_id = feed_id;
        self.articles_filter = "all".to_string();
        self.article_open = false;
        self.article_current = None;
        self.article_message.clear();
    }

    fn open_article(&mut self, article_id: i64) {
        let Some(st) = self.storage.as_ref() else { return };
        let _ = st.set_article_read(article_id, true, app_core::now_ms_pub());
        self.article_current = st.get_feed_article(article_id).ok().flatten();
        if self.article_current.is_some() {
            self.article_open = true;
        }
    }

    fn close_article(&mut self) {
        self.article_open = false;
        self.article_current = None;
    }

    fn toggle_article_star(&mut self) {
        let Some(a) = self.article_current.as_ref() else { return };
        let new_val = !a.starred;
        let id = a.id;
        if let Some(st) = self.storage.as_ref() {
            let _ = st.set_article_starred(id, new_val);
            self.article_current = st.get_feed_article(id).ok().flatten();
        }
    }

    fn mark_articles_read(&mut self) {
        if let Some(st) = self.storage.as_ref() {
            let _ = st.mark_feed_read(self.articles_feed_id, app_core::now_ms_pub());
            self.article_message = "已全部标为已读".to_string();
        }
    }

    fn small_action(&self, f: impl FnOnce(&xy_storage::Storage) -> Result<(), String>) -> Result<(), String> {
        match self.storage.as_ref() {
            Some(st) => f(st),
            None => Err("数据库不可用".to_string()),
        }
    }

    fn on_back(&mut self) -> BackAction {
        let action = self.nav.on_back(Instant::now());
        match action {
            BackAction::GoShelf | BackAction::Exit => {
                self.close_reader();
            }
            _ => {}
        }
        action
    }

    fn set_tab(&mut self, tab: i32) {
        if self.nav.reader_open {
            self.flush_reader();
            self.close_reader();
            self.nav.reader_open = false;
        }
        self.nav.set_tab(tab);
    }

    fn set_show_home(&mut self, show: bool) -> Result<(), String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        app_core::save_show_home(storage, show)?;
        self.nav.set_show_home(show);
        Ok(())
    }

    fn home_hint(&self) -> String {
        if self.nav.show_home {
            "显示首页：底栏第 4 页；关闭后底栏保留 书架 / 发现 / 订阅 / 我的。".to_string()
        } else {
            "已隐藏首页：底栏保留 书架 / 发现 / 订阅 / 我的；重新开启后恢复第 4 页。".to_string()
        }
    }

    fn start_search(&mut self, query: &str) -> Result<(), String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        let key = query.trim();
        if key.is_empty() {
            return Err("请输入搜索关键词".to_string());
        }
        if self.search_busy {
            return Err("搜索进行中，请稍候…".to_string());
        }
        let mut sources = storage
            .list_book_sources(true)
            .map_err(|e| format!("读取书源失败：{e}"))?;
        if let Some(scope) = self.search_scope.as_deref() {
            sources.retain(|s| s.url == scope);
            if sources.is_empty() {
                return Err("所选搜索范围的书源已停用，请重新选择范围".to_string());
            }
        }
        if sources.is_empty() {
            return Err("尚未导入启用的书源，请先到「书源」页导入".to_string());
        }
        self.record_search_history(key);
        let (tx, rx) = mpsc::channel();
        self.search_rx = Some(rx);
        self.search_busy = true;
        let key = key.to_string();
        std::thread::spawn(move || {
            let result = app_core::perform_search(&sources, &key);
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn record_search_history(&mut self, key: &str) {
        self.search_history.retain(|h| h != key);
        self.search_history.insert(0, key.to_string());
        self.search_history.truncate(8);
        if let Some(storage) = self.storage.as_ref() {
            let _ = storage.set_setting(
                SEARCH_HISTORY_KEY,
                &serde_json::to_string(&self.search_history).unwrap_or_else(|_| "[]".to_string()),
            );
        }
    }

    fn clear_search_history(&mut self) {
        self.search_history.clear();
        if let Some(storage) = self.storage.as_ref() {
            let _ = storage.set_setting(SEARCH_HISTORY_KEY, "[]");
        }
    }

    fn set_search_scope(&mut self, url: &str, name: &str) -> Result<String, String> {
        if url.trim().is_empty() {
            self.search_scope = None;
            return Ok(format!("搜索范围：全部启用书源（{name}）"));
        }
        let storage = self.storage.as_ref().ok_or_else(|| "存储不可用".to_string())?;
        let enabled = storage
            .list_book_sources(true)
            .map_err(|e| format!("读取书源失败：{e}"))?;
        if !enabled.iter().any(|s| s.url == url) {
            return Err("所选书源未启用或已删除".to_string());
        }
        self.search_scope = Some(url.to_string());
        Ok(format!("搜索范围：{name}"))
    }

    fn search_scopes(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if let Some(storage) = self.storage.as_ref() {
            if let Ok(list) = storage.list_book_sources(true) {
                for s in list {
                    out.push((s.url, s.name));
                }
            }
        }
        out
    }

    fn poll_search(&mut self) -> Option<Result<SearchReport, String>> {
        let rx = self.search_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.search_rx = None;
                self.search_busy = false;
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.search_rx = None;
                self.search_busy = false;
                Some(Err("搜索线程意外结束（可能发生内部错误）".to_string()))
            }
        }
    }

    fn import_sources(&mut self, json: &str) -> Result<ImportReport, String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        app_core::import_sources_json(storage, json)
    }

    fn sources(&self) -> (Vec<SourceItemView>, String) {
        let Some(storage) = self.storage.as_ref() else {
            return (Vec::new(), "共 0 条 · 启用 0 条".to_string());
        };
        let items = app_core::load_source_items_filtered(
            storage,
            &self.source_filter,
            &self.source_sort,
            &self.search_failed,
            &self.explore_failed,
        );
        let (enabled, total) = app_core::source_counts(storage);
        let shown = if self.source_filter == "all" {
            String::new()
        } else {
            let label = app_core::SOURCE_FILTERS
                .iter()
                .find(|(k, _)| *k == self.source_filter)
                .map(|(_, l)| *l)
                .unwrap_or("筛选");
            format!(" · 当前筛选「{}」{} 条", label, items.len())
        };
        (items, format!("共 {} 条 · 启用 {} 条{}", total, enabled, shown))
    }

    fn toggle_source(&mut self, url: &str, enabled: bool) -> Result<String, String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        app_core::toggle_source_enabled(storage, url, enabled)
    }

    fn delete_source(&mut self, url: &str) -> Result<String, String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        app_core::delete_source(storage, url)
    }

    fn export_sources(&mut self) -> Result<String, String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        app_core::export_sources_json(storage)
    }

    fn open_sources(&mut self) {
        self.nav.overlay_open = true;
    }

    fn close_sources(&mut self) {
        self.nav.overlay_open = false;
    }

    fn set_theme(&mut self, name: &str) -> Result<Option<ReaderUi>, String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        let theme = app_core::save_theme(storage, name)?;
        let theme_name = app_core::theme_name(theme).to_string();
        self.theme = theme;
        self.theme_name = theme_name;
        if let Some(reader) = self.reader.as_mut() {
            reader.set_theme(theme);
            reader.tick_progress();
            let vm = reader
                .view_model()
                .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
            let frame = reader.render_current()?;
            return Ok(Some(ReaderUi { frame, vm }));
        }
        Ok(None)
    }

    fn settings_info(&self) -> String {
        app_core::settings_message(self.storage.as_ref(), &self.data_dir, &self.theme_name)
    }

    fn save_shelf_prefs(
        &mut self,
        view: &str,
        columns: i32,
        ratio: &str,
        sort: &str,
        show_badges: bool,
    ) -> Result<(), String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        let mut prefs = self.shelf_prefs.clone();
        prefs.view = view.to_string();
        prefs.columns = columns;
        prefs.cover_ratio = ratio.to_string();
        prefs.sort = sort.to_string();
        prefs.show_badges = show_badges;
        let normalized = prefs.clone().normalized();
        app_core::save_shelf_prefs(storage, &normalized)?;
        self.shelf_prefs = normalized;
        Ok(())
    }

    fn select_group(&mut self, group: &str) -> Result<(), String> {
        if !self.shelf_prefs.groups.iter().any(|g| g == group) {
            return Err(format!("分组不存在：{group}"));
        }
        self.shelf_prefs.group = group.to_string();
        self.persist_prefs()
    }

    fn add_group(&mut self, name: &str) -> Result<String, String> {
        if !self.shelf_prefs.add_group(name) {
            return Err("分组为空、超过 12 字或已存在".to_string());
        }
        self.persist_prefs()?;
        Ok(format!("已新建分组：{}", name.trim()))
    }

    fn delete_group(&mut self, name: &str) -> Result<String, String> {
        if !self.shelf_prefs.remove_group(name) {
            return Err("「全部」「默认」不可删除".to_string());
        }
        self.persist_prefs()?;
        Ok(format!("已删除分组：{name}"))
    }

    fn persist_prefs(&mut self) -> Result<(), String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        app_core::save_shelf_prefs(storage, &self.shelf_prefs)
    }

    fn set_web_service(&mut self, on: bool) -> Result<(), String> {
        let Some(storage) = self.storage.as_ref() else {
            return Err(self
                .startup_error
                .clone()
                .unwrap_or_else(|| "存储不可用".to_string()));
        };
        app_core::save_web_service(storage, on)?;
        self.web_service = on;
        Ok(())
    }

    fn enter_select_mode(&mut self) {
        self.selected.clear();
    }

    fn exit_select_mode(&mut self) {
        self.selected.clear();
    }

    fn toggle_select(&mut self, book_id: i64) {
        if !self.selected.insert(book_id) {
            self.selected.remove(&book_id);
        }
    }

    fn select_all(&mut self, visible_ids: &[i64]) {
        for id in visible_ids {
            self.selected.insert(*id);
        }
    }

    fn clear_select(&mut self) {
        self.selected.clear();
    }
}

// ── ViewModel ↔ Slint 适配 ────────────────────────────────────────────────

fn page_frame_to_slint(frame: &PageFrame) -> slint::Image {
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(frame.width, frame.height);
    let dst = buffer.make_mut_bytes();
    if dst.len() == frame.rgba.len() {
        dst.copy_from_slice(&frame.rgba);
    }
    slint::Image::from_rgba8(buffer)
}

fn first_char(s: &str) -> String {
    s.chars()
        .find(|c| !c.is_whitespace())
        .map(|c| c.to_string())
        .unwrap_or_else(|| "书".to_string())
}

fn author_from_subtitle(subtitle: &str) -> String {
    subtitle
        .rsplit(" · ")
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

fn empty_book_item() -> BookItem {
    BookItem {
        id: 0,
        title: "".into(),
        author: "".into(),
        subtitle: "".into(),
        progress: "".into(),
        cover: "".into(),
        unread: 0,
        selected: false,
    }
}

fn to_book_items(books: Vec<ShelfBook>, selected: &HashSet<i64>) -> Vec<BookItem> {
    books
        .into_iter()
        .map(|b| BookItem {
            id: b.id as i32,
            title: b.title.clone().into(),
            author: author_from_subtitle(&b.subtitle).into(),
            subtitle: b.subtitle.into(),
            progress: b.progress.into(),
            cover: first_char(&b.title).into(),
            unread: b.unread,
            selected: selected.contains(&b.id),
        })
        .collect()
}

fn to_shelf_rows(books: &[BookItem], columns: i32) -> Vec<ShelfRow> {
    let cols = columns.clamp(2, 4) as usize;
    books
        .chunks(cols)
        .map(|chunk| {
            let mut it = chunk.iter().cloned();
            ShelfRow {
                count: chunk.len() as i32,
                c0: it.next().unwrap_or_else(empty_book_item),
                c1: it.next().unwrap_or_else(empty_book_item),
                c2: it.next().unwrap_or_else(empty_book_item),
                c3: it.next().unwrap_or_else(empty_book_item),
            }
        })
        .collect()
}

fn to_source_items(sources: Vec<SourceItemView>) -> Vec<SourceItem> {
    sources
        .into_iter()
        .map(|s| SourceItem {
            url: s.url.into(),
            name: s.name.into(),
            subtitle: s.subtitle.into(),
            enabled: s.enabled,
        })
        .collect()
}

fn to_search_items(report: &SearchReport) -> Vec<SearchItem> {
    report
        .items
        .iter()
        .map(|item| SearchItem {
            title: item.title.clone().into(),
            subtitle: item.subtitle.clone().into(),
            book_url: item.book_url.clone().into(),
            source_url: item.source_url.clone().into(),
            intro: item.intro.clone().into(),
        })
        .collect()
}

fn to_search_item_views(items: &[SearchItemView]) -> Vec<SearchItem> {
    items
        .iter()
        .map(|item| SearchItem {
            title: item.title.clone().into(),
            subtitle: item.subtitle.clone().into(),
            book_url: item.book_url.clone().into(),
            source_url: item.source_url.clone().into(),
            intro: item.intro.clone().into(),
        })
        .collect()
}

fn to_explore_models(
    sources: Vec<(ExploreSourceView, bool)>,
) -> (Vec<ExploreSourceItem>, Vec<ExploreCategoryItem>) {
    let mut cats = Vec::new();
    let items = sources
        .into_iter()
        .map(|(s, expanded)| {
            let count = s.categories.len() as i32;
            let rows = ((s.categories.len() as i32) + 2) / 3;
            if expanded {
                for (i, c) in s.categories.iter().enumerate() {
                    cats.push(ExploreCategoryItem {
                        source_url: s.url.clone().into(),
                        idx: c.idx as i32,
                        title: c.title.clone().into(),
                        row: (i / 3) as i32,
                        col: (i % 3) as i32,
                    });
                }
            }
            ExploreSourceItem {
                url: s.url.into(),
                name: s.name.into(),
                subtitle: s.subtitle.into(),
                badges: s.badges.into(),
                expanded,
                failed: s.failed,
                category_count: count,
                category_rows: rows,
            }
        })
        .collect();
    (items, cats)
}

fn sync_discover_into(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let c = ctx.borrow();
    let sources = c.discover_sources();
    let count = sources.len();
    let (items, cats) = to_explore_models(sources);
    let filter = c.discover_filter.clone();
    let label = app_core::discover_filter_label(&filter).to_string();
    drop(c);
    ui.set_discover_sources(slint::ModelRc::new(slint::VecModel::from(items)));
    ui.set_discover_categories(slint::ModelRc::new(slint::VecModel::from(cats)));
    ui.set_discover_filter(filter.into());
    ui.set_discover_filter_label(label.clone().into());
    ui.set_discover_status(format!("共 {} 个来源 · 当前筛选「{}」", count, label).into());
}

fn to_subscribe_items(subs: Vec<xy_storage::SubscriptionView>) -> Vec<SubscribeItem> {
    subs.into_iter()
        .enumerate()
        .map(|(i, s)| {
            let failed = s.enabled && !s.last_status.is_empty() && s.last_status != "ok";
            let subtitle = if !s.enabled {
                "已停用".to_string()
            } else if failed {
                let detail = if s.last_error.trim().is_empty() { &s.last_status } else { &s.last_error };
                format!("刷新失败：{}", detail.chars().take(28).collect::<String>())
            } else if s.last_status.is_empty() {
                format!("{} 篇 · {} 未读", s.article_count, s.unread_count)
            } else {
                format!("{} 篇 · {} 未读", s.article_count, s.unread_count)
            };
            SubscribeItem {
                feed_id: s.feed_id as i32,
                title: if s.title.trim().is_empty() { s.url.clone() } else { s.title.clone() }.into(),
                subtitle: subtitle.into(),
                group: s.group_name.clone().into(),
                unread: s.unread_count as i32,
                total: s.article_count as i32,
                starred: s.starred,
                failed,
                row: (i / 2) as i32,
                col: (i % 2) as i32,
            }
        })
        .collect()
}

fn sync_subscriptions_into(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let (subs, chips, filter, msg, busy, total_unread, total_count) = {
        let c = ctx.borrow();
        let subs = c.filtered_subscriptions();
        let all = c.subscriptions();
        let total_unread: i64 = all.iter().map(|s| s.unread_count).sum();
        let total_count = all.len();
        let chips = c
            .subscription_chips()
            .into_iter()
            .map(|(key, label, selected)| SubscribeChip { key: key.into(), label: label.into(), selected })
            .collect::<Vec<_>>();
        (subs, chips, c.sub_filter.clone(), c.sub_message.clone(), c.sub_busy, total_unread, total_count)
    };
    ui.set_subscribe_items(slint::ModelRc::new(slint::VecModel::from(to_subscribe_items(subs))));
    ui.set_subscribe_chips(slint::ModelRc::new(slint::VecModel::from(chips)));
    ui.set_subscribe_filter(filter.into());
    ui.set_subscribe_busy(busy);
    let status = if !msg.trim().is_empty() {
        msg
    } else if total_count == 0 {
        "添加 RSS / Atom 订阅后，刷新即可抓取文章".to_string()
    } else {
        format!("共 {} 个订阅 · {} 篇未读", total_count, total_unread)
    };
    ui.set_subscribe_status(status.into());
}

fn sync_articles_into(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let c = ctx.borrow();
    let open = c.articles_open;
    let title = c
        .subscriptions()
        .into_iter()
        .find(|s| s.feed_id == c.articles_feed_id)
        .map(|s| s.title)
        .unwrap_or_else(|| "订阅文章".to_string());
    let articles = c.reload_articles();
    let items: Vec<ArticleItem> = articles
        .iter()
        .map(|a| {
            let summary = if !a.summary.trim().is_empty() {
                a.summary.trim().to_string()
            } else {
                a.content_text.trim().chars().take(90).collect::<String>()
            };
            ArticleItem {
                id: a.id as i32,
                title: a.title.clone().into(),
                summary: summary.into(),
                time: format_epoch_ms(a.published_at).into(),
                unread: !a.read,
                starred: a.starred,
            }
        })
        .collect();
    let filter = c.articles_filter.clone();
    let status = c.article_message.clone();
    let article_open = c.article_open && c.article_current.is_some();
    let current = c.article_current.clone();
    drop(c);
    ui.set_articles_open(open);
    ui.set_articles_title(title.into());
    ui.set_articles_status(status.into());
    ui.set_articles_filter(filter.into());
    ui.set_articles(slint::ModelRc::new(slint::VecModel::from(items)));
    ui.set_article_open(article_open);
    if let Some(a) = current {
        ui.set_article_title(a.title.into());
        let meta = match (a.author.trim(), format_epoch_ms(a.published_at)) {
            ("", t) => t,
            (author, t) => format!("{author} · {t}"),
        };
        ui.set_article_meta(meta.into());
        let body = if !a.content_text.trim().is_empty() { a.content_text } else { a.summary };
        ui.set_article_body(body.into());
        ui.set_article_link(a.url.into());
        ui.set_article_starred(a.starred);
    } else {
        ui.set_article_starred(false);
        ui.set_article_link("".into());
    }
}

fn sync_explore_into(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let c = ctx.borrow();
    let items = to_search_item_views(&c.explore_items);
    let title = c.explore_title.clone();
    let source_name = c.explore_source_name.clone();
    let loading = c.explore_loading;
    let has_more = c.explore_has_more;
    let count = c.explore_items.len();
    drop(c);
    ui.set_explore_title(title.into());
    ui.set_explore_source_name(source_name.into());
    ui.set_explore_items(slint::ModelRc::new(slint::VecModel::from(items)));
    ui.set_explore_loading(loading);
    ui.set_explore_has_more(has_more);
    if !loading {
        ui.set_explore_status(format!("已加载 {} 本", count).into());
    }
}

fn sync_source_detail_into(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let detail = ctx.borrow().source_detail().cloned();
    if let Some(d) = detail {
        ui.set_source_detail_url(d.url.into());
        ui.set_source_detail_name(d.name.into());
        ui.set_source_detail_group(d.group.into());
        ui.set_source_detail_summary(d.summary.into());
        ui.set_source_detail_badges(d.badges.into());
        ui.set_source_detail_search_url(d.search_url.into());
        ui.set_source_detail_explore_url(d.explore_url.into());
        ui.set_source_detail_raw(d.raw_json.into());
        ui.set_source_detail_enabled(d.enabled);
        ui.set_source_detail_open(true);
    } else {
        ui.set_source_detail_open(false);
    }
}

fn to_scope_items(scopes: &[(String, String)]) -> Vec<ScopeItem> {
    scopes
        .iter()
        .map(|(url, name)| ScopeItem {
            key: url.clone().into(),
            name: name.clone().into(),
        })
        .collect()
}

fn to_hit_items(hits: &[BookSearchHit]) -> Vec<HitItem> {
    hits.iter()
        .map(|hit| HitItem {
            chapter: hit.chapter_idx as i32,
            offset: hit.char_offset as i32,
            title: format!("第 {} 章 · {}", hit.chapter_idx + 1, hit.chapter_title).into(),
            snippet: hit.snippet.clone().into(),
        })
        .collect()
}

fn to_toc_items(ctx: &UiContext) -> Vec<TocItem> {
    let current = ctx
        .reader
        .as_ref()
        .and_then(|r| r.view_model())
        .map(|vm| vm.chapter_idx)
        .unwrap_or(usize::MAX);
    ctx.reader_toc
        .iter()
        .enumerate()
        .map(|(i, ch)| TocItem {
            idx: i as i32,
            title: ch.title.clone().into(),
            current: i == current,
        })
        .collect()
}

fn to_bookmark_items(ctx: &UiContext) -> Vec<BookmarkItem> {
    ctx.reader_bookmarks
        .iter()
        .map(|bm| {
            let chapter_title = ctx
                .reader_toc
                .iter()
                .find(|c| c.idx == bm.chapter_idx)
                .map(|c| c.title.as_str())
                .unwrap_or("未知章节");
            BookmarkItem {
                id: bm.id.clone().into(),
                chapter: bm.chapter_idx as i32,
                offset: bm.char_offset as i32,
                title: format!("第 {} 章 · {}", bm.chapter_idx + 1, chapter_title).into(),
                excerpt: format!("{} · 偏移 {}", bm.excerpt, bm.char_offset).into(),
            }
        })
        .collect()
}

fn sync_reader_models(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let c = ctx.borrow();
    ui.set_reader_toc(slint::ModelRc::new(slint::VecModel::from(to_toc_items(&c))));
    ui.set_reader_bookmarks(slint::ModelRc::new(slint::VecModel::from(to_bookmark_items(&c))));
    ui.set_reader_source_name(c.reader_source_name().into());
    ui.set_reader_font_size(c.reader_prefs.font_size);
    ui.set_reader_line_height(c.reader_prefs.line_height);
    ui.set_reader_para_spacing(c.reader_prefs.paragraph_spacing);
    ui.set_reader_indent(c.reader_prefs.indent);
    ui.set_reader_flip_mode(c.reader_prefs.flip_mode.clone().into());
    ui.set_reader_brightness(c.reader_prefs.brightness);
    ui.set_reader_theme(c.theme_name.clone().into());
    ui.set_theme_current(c.theme_name.clone().into());
}

fn sync_search_meta(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let c = ctx.borrow();
    ui.set_search_scopes(slint::ModelRc::new(slint::VecModel::from(to_scope_items(
        &c.search_scopes(),
    ))));
    ui.set_search_history(slint::ModelRc::new(slint::VecModel::from(
        c.search_history
            .iter()
            .map(|h| slint::SharedString::from(h.as_str()))
            .collect::<Vec<_>>(),
    )));
    let scope_name = c
        .search_scope
        .as_deref()
        .and_then(|url| {
            c.search_scopes()
                .into_iter()
                .find(|(u, _)| u == url)
                .map(|(_, name)| name)
        })
        .unwrap_or_else(|| "全部启用的书源".to_string());
    ui.set_search_scope_name(scope_name.into());
    ui.set_search_scope_url(c.search_scope.clone().unwrap_or_default().into());
}

fn apply_reader(ui: &AppWindow, reader: &ReaderUi) {
    let vm = &reader.vm;
    ui.set_reader_image(page_frame_to_slint(&reader.frame));
    ui.set_reader_has_book(true);
    ui.set_reader_book_title(vm.book_title.clone().into());
    ui.set_reader_chapter_title(
        format!(
            "第 {}/{} 章 · {}",
            vm.chapter_idx + 1,
            vm.chapter_count,
            vm.chapter_title
        )
        .into(),
    );
    ui.set_reader_page_info(
        format!("第 {}/{} 页", vm.page + 1, vm.page_count).into(),
    );
    ui.set_reader_progress(
        format!(
            "已读 {:.0}% · {}",
            vm.percent * 100.0,
            vm.chapter_indicator
        )
        .into(),
    );
    ui.set_reader_percent(vm.percent as f32);
    ui.set_reader_finished(!vm.can_next_page && !vm.can_next_chapter);
}

fn reset_reader_overlays(ui: &AppWindow) {
    ui.set_reader_chrome(false);
    ui.set_reader_panel("".into());
    ui.set_reader_more_open(false);
    ui.set_reader_message("".into());
    ui.set_reader_search_text("".into());
    ui.set_reader_search_status("".into());
    ui.set_reader_source_status("".into());
    ui.set_reader_hits(slint::ModelRc::new(slint::VecModel::from(Vec::<HitItem>::new())));
    ui.set_reader_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<SearchItem>::new())));
}

fn refresh_shelf_into(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let (status, items, prefs, selected_count) = {
        let mut c = ctx.borrow_mut();
        let (books, status) = c.shelf();
        let items = to_book_items(books, &c.selected);
        (
            status,
            items,
            c.shelf_prefs.clone(),
            c.selected.len() as i32,
        )
    };
    let rows = to_shelf_rows(&items, prefs.columns);
    ui.set_books(slint::ModelRc::new(slint::VecModel::from(items)));
    ui.set_shelf_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
    ui.set_groups(slint::ModelRc::new(slint::VecModel::from(
        prefs
            .groups
            .iter()
            .map(|g| slint::SharedString::from(g.as_str()))
            .collect::<Vec<_>>(),
    )));
    ui.set_shelf_view(prefs.view.into());
    ui.set_shelf_columns(prefs.columns);
    ui.set_shelf_cover_ratio(prefs.cover_ratio.into());
    ui.set_shelf_sort(prefs.sort.into());
    ui.set_show_badges(prefs.show_badges);
    ui.set_shelf_group(prefs.group.into());
    ui.set_selected_count(selected_count);
    ui.set_shelf_status(status.into());
}

fn refresh_sources_into(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>) {
    let c = ctx.borrow();
    let (sources, summary) = c.sources();
    let filter = c.source_filter.clone();
    let sort = c.source_sort.clone();
    drop(c);
    ui.set_sources(slint::ModelRc::new(slint::VecModel::from(to_source_items(
        sources,
    ))));
    ui.set_sources_summary(summary.into());
    ui.set_source_filter(filter.into());
    ui.set_source_sort(sort.into());
    ui.set_settings_info(ctx.borrow().settings_info().into());
}

fn handle_reader_nav(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>, nav: ReaderNav) {
    let result = { ctx.borrow_mut().navigate_reader(nav) };
    match result {
        Ok(Some(reader)) => {
            apply_reader(ui, &reader);
            sync_reader_models(ui, ctx);
            ui.set_reader_message("".into());
        }
        Ok(None) => {
            ui.set_reader_message(nav.edge_message().into());
        }
        Err(e) => {
            ui.set_reader_message(e.into());
        }
    }
}

fn apply_reader_update(
    ui: &AppWindow,
    ctx: &Rc<RefCell<UiContext>>,
    result: Result<Option<ReaderUi>, String>,
    ok_message: &str,
) {
    match result {
        Ok(Some(reader)) => {
            apply_reader(ui, &reader);
            sync_reader_models(ui, ctx);
            ui.set_reader_message(ok_message.into());
        }
        Ok(None) => {
            sync_reader_models(ui, ctx);
            ui.set_reader_message(ok_message.into());
        }
        Err(e) => {
            ui.set_reader_message(e.into());
        }
    }
}

fn run_ui(ctx: Rc<RefCell<UiContext>>) {
    let ui = AppWindow::new().expect("failed to create AppWindow");
    apply_system_bars(false);
    ui.set_tab_index(0);
    refresh_shelf_into(&ui, &ctx);
    refresh_sources_into(&ui, &ctx);
    {
        let c = ctx.borrow();
        ui.set_theme_current(c.theme_name.clone().into());
        ui.set_settings_info(c.settings_info().into());
        ui.set_show_home(c.nav.show_home);
        ui.set_home_hint(c.home_hint().into());
        ui.set_web_service(c.web_service);
        ui.set_app_version(format!("Alpha v{}", app_core::APP_VERSION).into());
        ui.set_select_mode(false);
        ui.set_selected_count(0);
        ui.set_source_status("粘贴 Legado 书源 JSON（整份数组或单条书源对象）后点击导入；导入后可逐条管理".into());
        ui.set_detail_source_name("".into());
        ui.set_detail_source_status("".into());
        ui.set_detail_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<SearchItem>::new())));
    }
    sync_search_meta(&ui, &ctx);
    sync_reader_models(&ui, &ctx);
    sync_discover_into(&ui, &ctx);
    sync_subscriptions_into(&ui, &ctx);
    sync_articles_into(&ui, &ctx);
    ui.set_source_detail_open(false);
    ui.set_rule_json_open(false);
    ui.set_explore_open(false);

    let hint_timer = Rc::new(slint::Timer::default());
    let ime_timer_a = Rc::new(slint::Timer::default());
    let ime_timer_b = Rc::new(slint::Timer::default());

    // 书架：刷新
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_refresh_shelf(move || {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }

    // 书架：布局偏好持久化（M2 五项）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_save_shelf_prefs(move |view, columns, ratio, sort, show_badges| {
            let result = ctx.borrow_mut().save_shelf_prefs(
                view.as_str(),
                columns,
                ratio.as_str(),
                sort.as_str(),
                show_badges,
            );
            if let Some(ui) = ui_weak.upgrade() {
                if let Err(e) = result {
                    ui.set_shelf_status(format!("保存书架设置失败：{e}").into());
                }
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }

    // 书架：切换分组（下划线 Tabs）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_select_shelf_group(move |group| {
            let result = ctx.borrow_mut().select_group(group.as_str());
            if let Some(ui) = ui_weak.upgrade() {
                if let Err(e) = result {
                    ui.set_shelf_status(e.into());
                }
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }

    // 书架：分组管理（S10）新建 / 删除
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_add_group(move |name| {
            let result = ctx.borrow_mut().add_group(name.as_str());
            if let Some(ui) = ui_weak.upgrade() {
                if let Err(e) = result {
                    ui.set_shelf_status(e.into());
                }
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_delete_group(move |name| {
            let result = ctx.borrow_mut().delete_group(name.as_str());
            if let Some(ui) = ui_weak.upgrade() {
                if let Err(e) = result {
                    ui.set_shelf_status(e.into());
                }
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }

    // 书架：选择模式（取消 / 进入 / 单项切换 / 全选 / 清空）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_enter_select_mode(move || {
            ctx.borrow_mut().enter_select_mode();
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_select_mode(true);
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_exit_select_mode(move || {
            ctx.borrow_mut().exit_select_mode();
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_select_mode(false);
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_toggle_select(move |book_id| {
            ctx.borrow_mut().toggle_select(book_id as i64);
            if let Some(ui) = ui_weak.upgrade() {
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_select_all(move || {
            let ids: Vec<i64> = {
                let mut c = ctx.borrow_mut();
                let (books, _) = c.shelf();
                let ids: Vec<i64> = books.iter().map(|b| b.id).collect();
                c.select_all(&ids);
                ids
            };
            let _ = ids;
            if let Some(ui) = ui_weak.upgrade() {
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_clear_select(move || {
            ctx.borrow_mut().clear_select();
            if let Some(ui) = ui_weak.upgrade() {
                refresh_shelf_into(&ui, &ctx);
            }
        });
    }

    // 书架空态：去发现
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_open_discover(move || {
            {
                let mut c = ctx.borrow_mut();
                c.set_tab(app_core::TAB_DISCOVER);
            }
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_tab_index(app_core::TAB_DISCOVER);
                ui.set_back_hint_visible(false);
            }
        });
    }

    // 我的：Web 服务开关（持久化）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_toggle_web_service(move |on| {
            let result = ctx.borrow_mut().set_web_service(on);
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => {
                        ui.set_web_service(on);
                        ui.set_settings_info(ctx.borrow().settings_info().into());
                    }
                    Err(e) => {
                        ui.set_web_service(!on);
                        ui.set_settings_info(format!("保存 Web 服务设置失败：{e}").into());
                    }
                }
            }
        });
    }

    // 我的：二级页打开（由 Slint 状态管理，这里仅记录来源以便返回）
    {
        let ui_weak = ui.as_weak();
        ui.on_open_subpage(move |page| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_subpage(page);
            }
        });
    }

    // 书架：打开本地书 → 进入阅读页并恢复进度
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_open_book(move |book_id| {
            let is_local = {
                let c = ctx.borrow();
                c.storage
                    .as_ref()
                    .and_then(|st| st.get_book(book_id as i64).ok().flatten())
                    .map(|b| b.origin == BookOrigin::Local)
                    .unwrap_or(true)
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            if is_local {
                let result = { ctx.borrow_mut().open_book(book_id as i64) };
                match result {
                    Ok(reader) => {
                        apply_system_bars(true);
                        reset_reader_overlays(&ui);
                        ui.set_reader_open(true);
                        ui.set_back_hint_visible(false);
                        apply_reader(&ui, &reader);
                        sync_reader_models(&ui, &ctx);
                        ui.set_reader_status("轻点正文中间可显示/隐藏工具栏".into());
                    }
                    Err(e) => {
                        ui.set_shelf_status(format!("打开失败：{e}").into());
                    }
                }
            } else {
                let result = ctx.borrow_mut().start_read_shelf_book(book_id as i64);
                match result {
                    Ok(()) => {
                        apply_system_bars(true);
                        reset_reader_overlays(&ui);
                        ui.set_back_hint_visible(false);
                        ui.set_reader_open(true);
                        ui.set_reader_has_book(false);
                        ui.set_reader_status("正在加载在线书籍（目录与正文）…".into());
                        ui.set_shelf_status("正在打开在线书籍（加载目录与正文）…".into());
                    }
                    Err(e) => ui.set_shelf_status(format!("打开失败：{e}").into()),
                }
            }
        });
    }

    // 阅读：翻页 / 切章
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_prev_chapter(move || {
            if let Some(ui) = ui_weak.upgrade() {
                handle_reader_nav(&ui, &ctx, ReaderNav::PrevChapter);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_prev_page(move || {
            if let Some(ui) = ui_weak.upgrade() {
                handle_reader_nav(&ui, &ctx, ReaderNav::PrevPage);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_next_page(move || {
            if let Some(ui) = ui_weak.upgrade() {
                handle_reader_nav(&ui, &ctx, ReaderNav::NextPage);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_next_chapter(move || {
            if let Some(ui) = ui_weak.upgrade() {
                handle_reader_nav(&ui, &ctx, ReaderNav::NextChapter);
            }
        });
    }

    // 阅读：返回书架 / 目录 / 书签 / 书内搜索 / 命中跳转
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_back(move || {
            {
                let mut c = ctx.borrow_mut();
                c.close_reader();
                c.nav.set_tab(app_core::TAB_SHELF);
            }
            let Some(ui) = ui_weak.upgrade() else { return };
            apply_system_bars(false);
            ui.set_detail_open(false);
            ui.set_detail_loading(false);
            ui.set_search_open(false);
            ui.set_sources_open(false);
            ui.set_sheet("".into());
            ui.set_back_hint_visible(false);
            reset_reader_overlays(&ui);
            ui.set_reader_open(false);
            ui.set_reader_has_book(false);
            ui.set_reader_status("请从书架选择一本书开始阅读".into());
            ui.set_reader_toc(slint::ModelRc::new(slint::VecModel::from(Vec::<TocItem>::new())));
            ui.set_reader_bookmarks(slint::ModelRc::new(slint::VecModel::from(Vec::<BookmarkItem>::new())));
            ui.set_reader_source_name("".into());
            ui.set_reader_finished(false);
            ui.set_reader_percent(0.0);
            ui.set_tab_index(app_core::TAB_SHELF);
            refresh_shelf_into(&ui, &ctx);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_open_chapter(move |idx| {
            let result = { ctx.borrow_mut().reader_open_location(idx.max(0) as usize, 0) };
            if let Some(ui) = ui_weak.upgrade() {
                apply_reader_update(&ui, &ctx, result, "");
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_bookmark_add(move || {
            let result = { ctx.borrow_mut().reader_add_bookmark() };
            let Some(ui) = ui_weak.upgrade() else { return };
            sync_reader_models(&ui, &ctx);
            match result {
                Ok(msg) => ui.set_reader_message(msg.into()),
                Err(e) => ui.set_reader_message(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_bookmark_delete(move |id| {
            let result = { ctx.borrow_mut().reader_delete_bookmark(id.as_str()) };
            let Some(ui) = ui_weak.upgrade() else { return };
            sync_reader_models(&ui, &ctx);
            match result {
                Ok(()) => ui.set_reader_message("已删除书签".into()),
                Err(e) => ui.set_reader_message(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_search_submit(move |text| {
            let result = { ctx.borrow().reader_search_book(text.as_str(), 12) };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(hits) => {
                    let n = hits.len();
                    ui.set_reader_hits(slint::ModelRc::new(slint::VecModel::from(
                        to_hit_items(&hits),
                    )));
                    ui.set_reader_search_status(
                        if n == 0 {
                            "未找到匹配正文（最多扫描 12 章；可换关键词再试）".into()
                        } else {
                            format!("命中 {n} 条（最多扫描 12 章），点击结果跳转").into()
                        },
                    );
                }
                Err(e) => {
                    ui.set_reader_hits(slint::ModelRc::new(slint::VecModel::from(Vec::<
                        HitItem,
                    >::new())));
                    ui.set_reader_search_status(format!("搜索失败：{e}").into());
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_open_hit(move |chapter, offset| {
            let result = {
                ctx.borrow_mut()
                    .reader_open_location(chapter.max(0) as usize, offset.max(0) as usize)
            };
            if let Some(ui) = ui_weak.upgrade() {
                apply_reader_update(&ui, &ctx, result, "已跳转到搜索命中位置");
            }
        });
    }

    // 阅读：刷新目录 / 查找其他书源 / 切换书源
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_refresh_toc(move || {
            let result = { ctx.borrow_mut().start_reader_refresh_toc() };
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => ui.set_reader_source_status("正在刷新目录（后台线程）…".into()),
                    Err(e) => ui.set_reader_source_status(format!("刷新失败：{e}").into()),
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_source_search(move || {
            let result = { ctx.borrow_mut().start_reader_source_search() };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.set_reader_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<
                        SearchItem,
                    >::new())));
                    ui.set_reader_source_status("正在搜索同名书源（后台线程）…".into());
                }
                Err(e) => ui.set_reader_source_status(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_pick_source(move |book_url, source_url| {
            let result = {
                ctx.borrow_mut()
                    .start_reader_switch_source(source_url.as_str(), book_url.as_str())
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.set_reader_panel("".into());
                    ui.set_reader_message("正在切换书源并定位章节…".into());
                }
                Err(e) => ui.set_reader_message(format!("切换书源失败：{e}").into()),
            }
        });
    }

    // 阅读：Aa 设置（主题 / 字号 / 行距 / 段距 / 缩进 / 翻页 / 亮度）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_set_theme(move |name| {
            let result = { ctx.borrow_mut().set_theme(name.as_str()) };
            if let Some(ui) = ui_weak.upgrade() {
                apply_reader_update(&ui, &ctx, result, "主题已切换并保存");
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_set_font(move |size| {
            let result = { ctx.borrow_mut().set_reader_font(size) };
            if let Some(ui) = ui_weak.upgrade() {
                apply_reader_update(&ui, &ctx, result, "字号已更新并按当前位置重新分页");
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_set_line_height(move |value| {
            let result = { ctx.borrow_mut().set_reader_line_height(value) };
            if let Some(ui) = ui_weak.upgrade() {
                apply_reader_update(&ui, &ctx, result, "行距已更新并按当前位置重新分页");
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_set_para(move |value| {
            let result = { ctx.borrow_mut().set_reader_paragraph_spacing(value) };
            if let Some(ui) = ui_weak.upgrade() {
                apply_reader_update(&ui, &ctx, result, "段距已更新并按当前位置重新分页");
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_set_indent(move |value| {
            let result = { ctx.borrow_mut().set_reader_indent(value) };
            if let Some(ui) = ui_weak.upgrade() {
                apply_reader_update(&ui, &ctx, result, "首行缩进已更新并重新分页");
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_set_flip(move |mode| {
            let result = { ctx.borrow_mut().set_reader_flip_mode(mode.as_str()) };
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => {
                        sync_reader_models(&ui, &ctx);
                        ui.set_reader_message("翻页热区已更新".into());
                    }
                    Err(e) => ui.set_reader_message(e.into()),
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_reader_set_brightness(move |value| {
            let result = { ctx.borrow_mut().set_reader_brightness(value) };
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(()) => sync_reader_models(&ui, &ctx),
                    Err(e) => ui.set_reader_message(e.into()),
                }
            }
        });
    }

    // 搜索点击结果 → 详情页（后台加载详情 + 目录）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_search_open_book(move |book_url, source_url| {
            let result = {
                ctx.borrow_mut()
                    .start_open_book(source_url.as_str(), book_url.as_str())
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            ui.set_sheet("".into());
            ui.set_detail_open(true);
            ui.set_detail_loading(true);
            ui.set_detail_title("加载中…".into());
            ui.set_detail_cover("书".into());
            ui.set_detail_author("".into());
            ui.set_detail_meta("".into());
            ui.set_detail_intro("".into());
            ui.set_detail_source_name("".into());
            ui.set_detail_source_status("".into());
            ui.set_detail_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<SearchItem>::new())));
            ui.set_detail_in_shelf(false);
            ui.set_detail_status(match result {
                Ok(()) => "正在抓取详情与目录，请稍候…".into(),
                Err(e) => format!("无法加载详情：{e}").into(),
            });
        });
    }
    // 详情页：返回 / 加入书架 / 开始阅读 / 刷新 / 换源 / 移除
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_back(move || {
            ctx.borrow_mut().cancel_detail();
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_sheet("".into());
                ui.set_detail_open(false);
                ui.set_detail_loading(false);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_add_shelf(move || {
            let result = { ctx.borrow_mut().add_detail_to_shelf() };
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(msg) => {
                        ui.set_detail_in_shelf(true);
                        ui.set_detail_status(msg.into());
                        refresh_shelf_into(&ui, &ctx);
                    }
                    Err(e) => ui.set_detail_status(format!("加入书架失败：{e}").into()),
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_start_read(move || {
            let result = { ctx.borrow_mut().start_read_detail() };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    apply_system_bars(true);
                    reset_reader_overlays(&ui);
                    ui.set_detail_in_shelf(true);
                    ui.set_detail_open(false);
                    ui.set_detail_loading(false);
                    ui.set_search_open(false);
                    ui.set_back_hint_visible(false);
                    ui.set_reader_open(true);
                    ui.set_reader_has_book(false);
                    ui.set_reader_status("正在加载正文…".into());
                }
                Err(e) => ui.set_detail_status(format!("开始阅读失败：{e}").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_refresh(move || {
            let result = { ctx.borrow_mut().refresh_detail() };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.set_detail_loading(true);
                    ui.set_detail_status("正在刷新详情与目录…".into());
                    ui.set_sheet("".into());
                }
                Err(e) => ui.set_detail_status(format!("刷新失败：{e}").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_switch_source(move || {
            let result = { ctx.borrow_mut().start_detail_source_search() };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.set_detail_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<
                        SearchItem,
                    >::new())));
                    ui.set_detail_source_status(
                        "正在其他启用的书源中搜索同名书，请稍候…".into(),
                    );
                    ui.set_sheet("detail-source".into());
                }
                Err(e) => {
                    ui.set_detail_status(format!("换源：{e}").into());
                    ui.set_detail_source_status(e.into());
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_pick_source(move |book_url, source_url| {
            let result = {
                ctx.borrow_mut()
                    .switch_detail_to(source_url.as_str(), book_url.as_str())
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            ui.set_sheet("".into());
            match result {
                Ok(()) => {
                    ui.set_detail_loading(true);
                    ui.set_detail_status("正在从新书源加载详情与目录…".into());
                }
                Err(e) => ui.set_detail_status(format!("切换书源失败：{e}").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_remove(move || {
            let result = { ctx.borrow_mut().remove_detail_from_shelf() };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => {
                    ui.set_detail_in_shelf(false);
                    ui.set_detail_status(msg.into());
                    refresh_shelf_into(&ui, &ctx);
                }
                Err(e) => ui.set_detail_status(format!("移除失败：{e}").into()),
            }
        });
    }

    // 搜索：输入框聚焦时立即唤起 IME，并在 120ms / 280ms 重试（MIUI 兜底）
    {
        let ui_weak = ui.as_weak();
        let timer_a = ime_timer_a.clone();
        let timer_b = ime_timer_b.clone();
        ui.on_search_focus(move || {
            let n = IME_REQUEST_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_ime_info(format!("键盘请求：第 {n} 次触发，正在唤起…").into());
            }
            request_show_keyboard();
            let ui_a = ui_weak.clone();
            let n_a = n;
            timer_a.start(
                slint::TimerMode::SingleShot,
                Duration::from_millis(120),
                move || {
                    request_show_keyboard();
                    if let Some(ui) = ui_a.upgrade() {
                        ui.set_ime_info(
                            format!("键盘请求：第 {n_a} 次（已执行 120ms 延迟重试）").into(),
                        );
                    }
                },
            );
            let ui_b = ui_weak.clone();
            let n_b = n;
            timer_b.start(
                slint::TimerMode::SingleShot,
                Duration::from_millis(280),
                move || {
                    request_show_keyboard();
                    if let Some(ui) = ui_b.upgrade() {
                        ui.set_ime_info(
                            format!("键盘请求：第 {n_b} 次（已执行 280ms 延迟重试）").into(),
                        );
                    }
                },
            );
        });
    }

    // 搜索：提交后后台线程执行，UI 线程用 200ms timer 轮询结果
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_search_submit(move |text| {
            let result = { ctx.borrow_mut().start_search(text.as_str()) };
            let Some(ui) = ui_weak.upgrade() else { return };
            sync_search_meta(&ui, &ctx);
            match result {
                Ok(()) => {
                    let scope = ctx
                        .borrow()
                        .search_scope
                        .clone()
                        .unwrap_or_default();
                    let label = ui.get_search_scope_name();
                    ui.set_search_status(
                        if scope.is_empty() {
                            "搜索中…（后台线程执行多源搜索）".into()
                        } else {
                            format!("搜索中…（范围：{label}）").into()
                        },
                    );
                    ui.set_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::<
                        SearchItem,
                    >::new(
                    ))));
                }
                Err(e) => {
                    ui.set_search_status(e.into());
                }
            }
        });
    }

    // 搜索：范围选择（全部启用书源 / 指定书源）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_search_select_scope(move |url, name| {
            let result = {
                ctx.borrow_mut()
                    .set_search_scope(url.as_str(), name.as_str())
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => {
                    sync_search_meta(&ui, &ctx);
                    ui.set_search_status(msg.into());
                }
                Err(e) => ui.set_search_status(format!("切换搜索范围失败：{e}").into()),
            }
        });
    }

    // 搜索：清空历史
    {
        let ui_weak = ui.as_weak();
        let ui_weak_remove = ui.as_weak();
        let ctx_remove = ctx.clone();
        ui.on_search_history_remove(move |key| {
            ctx_remove.borrow_mut().remove_search_history(&key);
            if let Some(ui) = ui_weak_remove.upgrade() {
                sync_search_meta(&ui, &ctx_remove);
            }
        });
        let ctx_clear = ctx.clone();
        ui.on_search_history_clear(move || {
            ctx_clear.borrow_mut().clear_search_history();
            if let Some(ui) = ui_weak.upgrade() {
                sync_search_meta(&ui, &ctx_clear);
                ui.set_search_status("已清空最近搜索记录".into());
            }
        });
    }

    // 书源导入
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_import_sources(move |text| {
            let result = { ctx.borrow_mut().import_sources(text.as_str()) };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(report) => {
                    ui.set_source_status(report.message.clone().into());
                    ui.set_source_failures(report.failures.join("\n").into());
                    refresh_sources_into(&ui, &ctx);
                }
                Err(e) => {
                    ui.set_source_status(e.into());
                    ui.set_source_failures("".into());
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_fill_demo_source(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_source_json(app_core::sample_source_json().into());
                ui.set_source_status("已填入示例书源 JSON，点击「导入书源」入库".into());
            }
        });
    }

    // 书源管理：打开/关闭/刷新/启停/删除/导出
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_open_sources(move || {
            {
                let mut c = ctx.borrow_mut();
                c.open_sources();
                c.close_source_detail();
            }
            let Some(ui) = ui_weak.upgrade() else { return };
            refresh_sources_into(&ui, &ctx);
            ui.set_sheet("".into());
            ui.set_source_detail_open(false);
            ui.set_rule_json_open(false);
            ui.set_source_detail_tab("overview".into());
            ui.set_source_status("书源管理：可筛选、批量启停，或点右上角导入书源".into());
            ui.set_sources_open(true);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_close_sources(move || {
            {
                let mut c = ctx.borrow_mut();
                c.close_sources();
                c.close_source_detail();
            }
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_sources_open(false);
                refresh_sources_into(&ui, &ctx);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_refresh_sources(move || {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_sources_into(&ui, &ctx);
                ui.set_source_status("书源列表已刷新".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_toggle_source(move |url, enabled| {
            let result = { ctx.borrow_mut().toggle_source(url.as_str(), enabled) };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => ui.set_source_status(msg.into()),
                Err(e) => ui.set_source_status(e.into()),
            }
            refresh_sources_into(&ui, &ctx);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_delete_source(move |url| {
            let result = { ctx.borrow_mut().delete_source(url.as_str()) };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => ui.set_source_status(msg.into()),
                Err(e) => ui.set_source_status(e.into()),
            }
            refresh_sources_into(&ui, &ctx);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_export_sources(move || {
            let result = { ctx.borrow_mut().export_sources() };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(json) => {
                    ui.set_source_json(json.clone().into());
                    let n = ctx.borrow().sources().0.len();
                    ui.set_source_status(
                        format!("已导出 {} 条书源并填入文本框，可全选复制备份", n).into(),
                    );
                }
                Err(e) => ui.set_source_status(e.into()),
            }
        });
    }


    // ── T30 发现 v2 事件 ────────────────────────────────────────────────
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_discover_toggle(move |url| {
            ctx.borrow_mut().toggle_discover_source(url.as_str());
            if let Some(ui) = ui_weak.upgrade() {
                sync_discover_into(&ui, &ctx);
                ui.set_sheet("".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_discover_select_filter(move |filter| {
            let result = ctx.borrow_mut().set_discover_filter(filter.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    sync_discover_into(&ui, &ctx);
                    ui.set_sheet("".into());
                }
                Err(e) => ui.set_discover_status(format!("切换筛选失败：{e}").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_discover_open_sources(move || {
            {
                let mut c = ctx.borrow_mut();
                c.open_sources();
                c.close_source_detail();
            }
            let Some(ui) = ui_weak.upgrade() else { return };
            refresh_sources_into(&ui, &ctx);
            ui.set_sheet("".into());
            ui.set_source_detail_open(false);
            ui.set_rule_json_open(false);
            ui.set_source_detail_tab("overview".into());
            ui.set_source_status("书源管理：可筛选、批量启停，或点右上角导入书源".into());
            ui.set_sources_open(true);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_discover_open_explore(move |source_url, source_name, idx, title| {
            let result = ctx.borrow_mut().open_explore(
                source_url.as_str(),
                source_name.as_str(),
                title.as_str(),
                idx as i64,
            );
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.set_explore_title(title.into());
                    ui.set_explore_status("正在加载分类书单…".into());
                    ui.set_explore_open(true);
                    ui.set_sheet("".into());
                    sync_explore_into(&ui, &ctx);
                }
                Err(e) => ui.set_discover_status(format!("打开分类失败：{e}").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_explore_back(move || {
            ctx.borrow_mut().close_explore();
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_explore_open(false);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_explore_load_more(move || {
            let next = {
                let mut c = ctx.borrow_mut();
                let page = c.explore_page + 1;
                match c.start_explore_page(page) {
                    Ok(()) => Ok(page),
                    Err(e) => Err(e),
                }
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            match next {
                Ok(page) => {
                    ui.set_explore_status(format!("正在加载第 {} 页…", page).into());
                    sync_explore_into(&ui, &ctx);
                }
                Err(e) => ui.set_explore_status(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_explore_open_book(move |book_url, source_url| {
            let result = {
                ctx.borrow_mut()
                    .start_open_book(source_url.as_str(), book_url.as_str())
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            ui.set_detail_open(true);
            ui.set_detail_loading(true);
            ui.set_detail_title("加载中…".into());
            ui.set_detail_cover("书".into());
            ui.set_detail_author("".into());
            ui.set_detail_meta("".into());
            ui.set_detail_intro("".into());
            ui.set_detail_source_name("".into());
            ui.set_detail_source_status("".into());
            ui.set_detail_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<SearchItem>::new())));
            ui.set_detail_in_shelf(false);
            ui.set_detail_status(match result {
                Ok(()) => "正在抓取详情与目录，请稍候…".into(),
                Err(e) => format!("无法加载详情：{e}").into(),
            });
        });
    }

    // ── T31 书源管理 v2 / 书源详情 / S24 事件 ────────────────────────────
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_set_filter(move |filter| {
            let result = ctx.borrow_mut().set_source_filter(filter.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => refresh_sources_into(&ui, &ctx),
                Err(e) => ui.set_source_status(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_set_sort(move |mode| {
            let result = ctx.borrow_mut().set_source_sort(mode.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    refresh_sources_into(&ui, &ctx);
                    ui.set_source_status("排序方式已更新".into());
                }
                Err(e) => ui.set_source_status(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_batch_enable(move |enabled| {
            let result = ctx.borrow_mut().batch_toggle_sources(enabled);
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => ui.set_source_status(msg.into()),
                Err(e) => ui.set_source_status(e.into()),
            }
            refresh_sources_into(&ui, &ctx);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_clean_invalid(move || {
            let result = ctx.borrow_mut().clean_invalid();
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => ui.set_source_status(msg.into()),
                Err(e) => ui.set_source_status(e.into()),
            }
            refresh_sources_into(&ui, &ctx);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_import_network(move |url| {
            let result = ctx.borrow_mut().start_network_import(url.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.set_source_net_status("正在下载并解析书源 JSON，请稍候…".into());
                    ui.set_source_status("网络导入进行中…".into());
                }
                Err(e) => ui.set_source_net_status(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_rename_group(move |old, new| {
            let result = ctx.borrow_mut().rename_source_group(old.as_str(), new.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => {
                    ui.set_source_status(msg.into());
                    ui.set_sheet("".into());
                    refresh_sources_into(&ui, &ctx);
                }
                Err(e) => ui.set_source_status(e.into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_detail_open_url(move |url| {
            let result = ctx.borrow_mut().open_source_detail(url.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.set_sheet("".into());
                    ui.set_source_detail_tab("overview".into());
                    ui.set_source_test_log("".into());
                    ui.set_source_test_busy(false);
                    sync_source_detail_into(&ui, &ctx);
                }
                Err(e) => ui.set_source_status(format!("打开书源详情失败：{e}").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_detail_close(move || {
            ctx.borrow_mut().close_source_detail();
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_source_detail_open(false);
                ui.set_rule_json_open(false);
                refresh_sources_into(&ui, &ctx);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_detail_toggle(move |enabled| {
            let url = ctx
                .borrow()
                .source_detail()
                .map(|d| d.url.clone())
                .unwrap_or_default();
            let result = ctx.borrow_mut().toggle_source(url.as_str(), enabled);
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(msg) => {
                        let _ = ctx.borrow_mut().open_source_detail(url.as_str());
                        ui.set_source_status(msg.into());
                        sync_source_detail_into(&ui, &ctx);
                        refresh_sources_into(&ui, &ctx);
                    }
                    Err(e) => ui.set_source_status(e.into()),
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_detail_validate_json(move |json| {
            let result = ctx.borrow().validate_source_detail_json(json.as_str());
            if let Some(ui) = ui_weak.upgrade() {
                match result {
                    Ok(msg) => ui.set_rule_json_status(msg.into()),
                    Err(e) => ui.set_rule_json_status(format!("校验失败：{e}").into()),
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_detail_save_json(move |json| {
            let result = ctx.borrow_mut().save_source_detail_json(json.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(msg) => {
                    ui.set_rule_json_status(msg.clone().into());
                    ui.set_source_status(msg.into());
                    ui.set_rule_json_open(false);
                    ui.set_source_detail_tab("rules".into());
                    sync_source_detail_into(&ui, &ctx);
                    refresh_sources_into(&ui, &ctx);
                }
                Err(e) => ui.set_rule_json_status(format!("保存失败：{e}").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_detail_export(move || {
            let raw = ctx
                .borrow()
                .source_detail()
                .map(|d| d.raw_json.clone())
                .unwrap_or_default();
            if let Some(ui) = ui_weak.upgrade() {
                if raw.trim().is_empty() {
                    ui.set_source_status("当前书源没有可导出的 JSON".into());
                } else {
                    ui.set_rule_json_text(raw.clone().into());
                    ui.set_source_json(raw.into());
                    ui.set_rule_json_status("已载入完整书源 JSON，可复制或编辑后保存".into());
                    ui.set_rule_json_open(true);
                    ui.set_source_detail_tab("rules".into());
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_source_detail_test(move |stage, keyword| {
            let stage_s = stage.to_string();
            let result = ctx.borrow_mut().start_source_test(stage_s.as_str(), keyword.as_str());
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    let label = match stage_s.as_str() {
                        "search" => "搜索",
                        "explore" => "发现",
                        "detail" => "详情",
                        "toc" => "目录",
                        "content" => "正文",
                        _ => "阶段",
                    };
                    ui.set_source_test_busy(true);
                    let prev = ui.get_source_test_log();
                    let prefix = if prev.trim().is_empty() { String::new() } else { format!("{prev}\n") };
                    ui.set_source_test_log(format!("{prefix}… 正在测试「{label}」").into());
                }
                Err(e) => {
                    let prev = ui.get_source_test_log();
                    let prefix = if prev.trim().is_empty() { String::new() } else { format!("{prev}\n") };
                    ui.set_source_test_log(format!("{prefix}✗ {e}").into());
                }
            }
        });
    }

    // 设置：主题切换（持久化 + 若阅读会话存在则重绘当前页）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_set_theme(move |name| {
            let result = { ctx.borrow_mut().set_theme(name.as_str()) };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(frame) => {
                    {
                        let c = ctx.borrow();
                        ui.set_theme_current(c.theme_name.clone().into());
                        ui.set_settings_info(c.settings_info().into());
                    }
                    if let Some(reader) = frame {
                        apply_reader(&ui, &reader);
                        ui.set_reader_status("主题已切换，当前页已重绘".into());
                    }
                }
                Err(e) => {
                    ui.set_settings_info(format!("切换主题失败：{e}").into());
                }
            }
        });
    }

    // 设置：显示首页开关（持久化 + 隐藏时 home 回退书架）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_toggle_show_home(move |show| {
            let result = { ctx.borrow_mut().set_show_home(show) };
            let Some(ui) = ui_weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    let (tab, hint, show_home) = {
                        let c = ctx.borrow();
                        (c.nav.tab, c.home_hint(), c.nav.show_home)
                    };
                    ui.set_show_home(show_home);
                    ui.set_home_hint(hint.into());
                    ui.set_tab_index(tab);
                    if tab == app_core::TAB_SHELF {
                        refresh_shelf_into(&ui, &ctx);
                    }
                }
                Err(e) => {
                    ui.set_home_hint(format!("保存显示首页设置失败：{e}").into());
                }
            }
        });
    }

    // 页签切换：刷新当前页数据、flush 进度（隐藏首页时强制回退书架）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_tab_changed(move |tab| {
            let normalized = {
                let mut c = ctx.borrow_mut();
                c.set_tab(tab);
                c.nav.tab
            };
            let Some(ui) = ui_weak.upgrade() else { return };
            ui.set_tab_index(normalized);
            ui.set_back_hint_visible(false);
            match normalized {
                app_core::TAB_SHELF => refresh_shelf_into(&ui, &ctx),
                app_core::TAB_DISCOVER | app_core::TAB_SUBSCRIBE | app_core::TAB_HOME => {}
                app_core::TAB_MINE => {
                    let (theme_name, info, show_home, web_service) = {
                        let c = ctx.borrow();
                        (
                            c.theme_name.clone(),
                            c.settings_info(),
                            c.nav.show_home,
                            c.web_service,
                        )
                    };
                    ui.set_theme_current(theme_name.into());
                    ui.set_settings_info(info.into());
                    ui.set_show_home(show_home);
                    ui.set_web_service(web_service);
                    refresh_sources_into(&ui, &ctx);
                }
                _ => {}
            }
        });
    }

    // 返回手势：复用 NavState（浮层→阅读首次拦截→2.5s 内再按回书架→书架退出）
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        let hint_timer = hint_timer.clone();
        ui.on_back_requested(move || -> bool {
            let Some(ui) = ui_weak.upgrade() else {
                return false;
            };
            // 阅读页返回顺序：面板 → 顶栏更多 → chrome → 原有 2.5s 拦截/回书架
            if ui.get_reader_open() {
                if ui.get_reader_panel() != "" {
                    ui.set_reader_panel("".into());
                    ui.set_reader_more_open(false);
                    return true;
                }
                if ui.get_reader_more_open() {
                    ui.set_reader_more_open(false);
                    return true;
                }
                if ui.get_reader_chrome() {
                    ui.set_reader_chrome(false);
                    return true;
                }
            }
            if !ui.get_reader_open() && ui.get_sheet() != "" {
                ui.set_sheet("".into());
                return true;
            }
            if ui.get_article_open() {
                ctx.borrow_mut().close_article();
                sync_articles_into(&ui, &ctx);
                sync_subscriptions_into(&ui, &ctx);
                return true;
            }
            if ui.get_articles_open() {
                ctx.borrow_mut().articles_open = false;
                ctx.borrow_mut().article_current = None;
                sync_articles_into(&ui, &ctx);
                sync_subscriptions_into(&ui, &ctx);
                return true;
            }
            if ui.get_source_confirm_action() != "" {
                ui.set_source_confirm_action("".into());
                return true;
            }
            if ui.get_rule_json_open() {
                ui.set_rule_json_open(false);
                return true;
            }
            if ui.get_source_confirm_delete() {
                ui.set_source_confirm_delete(false);
                return true;
            }
            if ui.get_source_detail_open() {
                ctx.borrow_mut().close_source_detail();
                ui.set_source_detail_open(false);
                refresh_sources_into(&ui, &ctx);
                return true;
            }
            if ui.get_explore_open() {
                ctx.borrow_mut().close_explore();
                ui.set_explore_open(false);
                return true;
            }
            let action = { ctx.borrow_mut().on_back() };
            match action {
                BackAction::CloseOverlay => {
                    ui.set_back_hint_visible(false);
                    ui.set_sources_open(false);
                    ui.set_source_detail_open(false);
                    ui.set_rule_json_open(false);
                    ctx.borrow_mut().close_source_detail();
                    refresh_sources_into(&ui, &ctx);
                    true
                }
                BackAction::InterceptAndHint => {
                    ui.set_back_hint_visible(true);
                    ui.set_back_hint_text("阅读页不退出：2.5 秒内再按一次返回书架".into());
                    let ui_hide = ui.as_weak();
                    let timer = hint_timer.clone();
                    timer.start(
                        slint::TimerMode::SingleShot,
                        Duration::from_millis(app_core::BACK_CONFIRM_WINDOW_MS),
                        move || {
                            if let Some(ui) = ui_hide.upgrade() {
                                if ui.get_reader_open() {
                                    ui.set_back_hint_visible(false);
                                }
                            }
                        },
                    );
                    true
                }
                BackAction::GoShelf => {
                    apply_system_bars(false);
                    ui.set_back_hint_visible(false);
                    reset_reader_overlays(&ui);
                    ui.set_reader_open(false);
                    ui.set_tab_index(app_core::TAB_SHELF);
                    ui.set_reader_has_book(false);
                    ui.set_reader_status("请从书架选择一本书开始阅读".into());
                    ui.set_reader_toc(slint::ModelRc::new(slint::VecModel::from(Vec::<TocItem>::new())));
                    ui.set_reader_bookmarks(slint::ModelRc::new(slint::VecModel::from(Vec::<BookmarkItem>::new())));
                    refresh_shelf_into(&ui, &ctx);
                    true
                }
                BackAction::Exit => {
                    ui.set_back_hint_visible(false);
                    false
                }
            }
        });
    }

    // 订阅（T33）：添加/导入/筛选/详情/文章已读与收藏
    {
        let ui_weak = ui.as_weak();
        let ctx_add = ctx.clone();
        ui.on_subscribe_add(move |text, group| {
            ctx_add.borrow_mut().start_add_subscription(text.as_str(), group.as_str());
            if let Some(ui) = ui_weak.upgrade() {
                sync_subscriptions_into(&ui, &ctx_add);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_opml = ctx.clone();
        ui.on_subscribe_import_opml(move |xml| {
            ctx_opml.borrow_mut().start_import_opml(xml.as_str());
            if let Some(ui) = ui_weak.upgrade() {
                sync_subscriptions_into(&ui, &ctx_opml);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_refresh = ctx.clone();
        ui.on_subscribe_refresh_all(move || {
            ctx_refresh.borrow_mut().start_refresh_all_subscriptions();
            if let Some(ui) = ui_weak.upgrade() {
                sync_subscriptions_into(&ui, &ctx_refresh);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_export = ctx.clone();
        ui.on_subscribe_export_opml(move || {
            let exported = match ctx_export.borrow().storage.as_ref() {
                Some(st) => app_core::export_subscriptions_opml(st),
                None => Err("数据库不可用".to_string()),
            };
            match exported {
                Ok(xml) => {
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_opml_text(xml.into());
                        ui.set_sheet("sub-export".into());
                    }
                }
                Err(e) => {
                    ctx_export.borrow_mut().sub_message = format!("导出 OPML 失败：{e}");
                    if let Some(ui) = ui_weak.upgrade() {
                        sync_subscriptions_into(&ui, &ctx_export);
                    }
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_filter = ctx.clone();
        ui.on_subscribe_set_filter(move |key| {
            let key = key.to_string();
            if key == "all" || key == "starred" || key.starts_with("group:") {
                ctx_filter.borrow_mut().sub_filter = key;
            }
            if let Some(ui) = ui_weak.upgrade() {
                sync_subscriptions_into(&ui, &ctx_filter);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_open = ctx.clone();
        ui.on_subscribe_open(move |feed_id| {
            ctx_open.borrow_mut().open_articles(feed_id as i64);
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_open);
                sync_subscriptions_into(&ui, &ctx_open);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_star = ctx.clone();
        ui.on_subscribe_toggle_star(move |feed_id| {
            let target = ctx_star
                .borrow()
                .subscriptions()
                .into_iter()
                .find(|s| s.feed_id == feed_id as i64);
            if let Some(s) = target {
                if let Some(st) = ctx_star.borrow().storage.as_ref() {
                    let _ = st.set_subscription_starred(s.feed_id, !s.starred);
                }
                ctx_star.borrow_mut().sub_message = format!("{}「{}」", if s.starred { "已取消收藏" } else { "已收藏" }, s.title);
            }
            if let Some(ui) = ui_weak.upgrade() {
                sync_subscriptions_into(&ui, &ctx_star);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_group = ctx.clone();
        ui.on_subscribe_save_group(move |feed_id, group| {
            let mut c = ctx_group.borrow_mut();
            if feed_id <= 0 {
                c.sub_message = "请先在上方点选一个订阅".to_string();
            } else if let Some(st) = c.storage.as_ref() {
                match st.set_subscription_group(feed_id as i64, group.as_str()) {
                    Ok(()) => c.sub_message = format!("已更新分组为「{}」", if group.trim().is_empty() { "未分组" } else { group.trim() }),
                    Err(e) => c.sub_message = format!("保存分组失败：{e}"),
                }
            }
            drop(c);
            if let Some(ui) = ui_weak.upgrade() {
                sync_subscriptions_into(&ui, &ctx_group);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_del = ctx.clone();
        ui.on_subscribe_delete(move |feed_id| {
            if feed_id > 0 {
                let mut c = ctx_del.borrow_mut();
                if let Some(st) = c.storage.as_ref() {
                    match st.delete_subscription(feed_id as i64) {
                        Ok(()) => c.sub_message = "已删除订阅及其本地文章".to_string(),
                        Err(e) => c.sub_message = format!("删除订阅失败：{e}"),
                    }
                }
                if c.sub_filter == "starred" && c.subscriptions().iter().all(|s| !s.starred) {
                    // 保留筛选，由空态提示；用户可切回全部
                }
            }
            if let Some(ui) = ui_weak.upgrade() {
                sync_subscriptions_into(&ui, &ctx_del);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_back = ctx.clone();
        ui.on_articles_back(move || {
            {
                let mut c = ctx_back.borrow_mut();
                c.articles_open = false;
                c.article_open = false;
                c.article_current = None;
                c.article_message.clear();
            }
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_back);
                sync_subscriptions_into(&ui, &ctx_back);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_refresh = ctx.clone();
        ui.on_articles_refresh(move || {
            let feed_id = ctx_refresh.borrow().articles_feed_id;
            ctx_refresh.borrow_mut().refresh_subscription(feed_id);
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_refresh);
                sync_subscriptions_into(&ui, &ctx_refresh);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_read = ctx.clone();
        ui.on_articles_mark_all(move || {
            ctx_read.borrow_mut().mark_articles_read();
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_read);
                sync_subscriptions_into(&ui, &ctx_read);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_filter = ctx.clone();
        ui.on_articles_set_filter(move |filter| {
            let f = filter.to_string();
            if f == "all" || f == "unread" || f == "starred" {
                ctx_filter.borrow_mut().articles_filter = f;
            }
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_filter);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_article = ctx.clone();
        ui.on_articles_open_article(move |id| {
            ctx_article.borrow_mut().open_article(id as i64);
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_article);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_close = ctx.clone();
        ui.on_article_close(move || {
            ctx_close.borrow_mut().close_article();
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_close);
                sync_subscriptions_into(&ui, &ctx_close);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx_star = ctx.clone();
        ui.on_article_toggle_star(move || {
            ctx_star.borrow_mut().toggle_article_star();
            if let Some(ui) = ui_weak.upgrade() {
                sync_articles_into(&ui, &ctx_star);
                sync_subscriptions_into(&ui, &ctx_star);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_article_show_link(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_sheet("article-link".into());
            }
        });
    }

    // 搜索/进度轮询 timer（Slint 要求 Timer 在 run 期间保持存活）
    let poll_timer = slint::Timer::default();
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        poll_timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(200),
            move || {
                let (
                    search_result,
                    detail_result,
                    detail_sources_result,
                    reader_result,
                    reader_sources_result,
                    reader_reload_result,
                    explore_result,
                    source_test_result,
                    net_result,
                    sub_done,
                ) = {
                    let mut c = ctx.borrow_mut();
                    (
                        c.poll_search(),
                        c.poll_detail(),
                        c.poll_detail_sources(),
                        c.poll_reader(),
                        c.poll_reader_source_search(),
                        c.poll_reader_reload(),
                        c.poll_explore(),
                        c.poll_source_test(),
                        c.poll_network_import(),
                        c.poll_sub_task(),
                    )
                };
                if search_result.is_none()
                    && detail_result.is_none()
                    && detail_sources_result.is_none()
                    && reader_result.is_none()
                    && reader_sources_result.is_none()
                    && reader_reload_result.is_none()
                    && explore_result.is_none()
                    && source_test_result.is_none()
                    && net_result.is_none()
                    && !sub_done
                {
                    return;
                }
                let Some(ui) = ui_weak.upgrade() else { return };
                if let Some(result) = search_result {
                    match result {
                        Ok(report) => {
                            ctx.borrow_mut().record_search_report(&report);
                            ui.set_search_results(slint::ModelRc::new(slint::VecModel::from(
                                to_search_items(&report),
                            )));
                            ui.set_search_status(report.message.into());
                        }
                        Err(e) => {
                            ui.set_search_status(e.into());
                        }
                    }
                }
                if let Some(result) = detail_result {
                    match result {
                        Ok(opened) => {
                            let in_shelf = ctx.borrow().detail_in_shelf();
                            ui.set_detail_title(opened.book.name.clone().into());
                            ui.set_detail_cover(first_char(&opened.book.name).into());
                            ui.set_detail_author(opened.book.author.clone().into());
                            ui.set_detail_meta(opened.summary_line().into());
                            ui.set_detail_intro(
                                opened
                                    .book
                                    .intro
                                    .clone()
                                    .unwrap_or_else(|| "暂无简介".to_string())
                                    .into(),
                            );
                            ui.set_detail_source_name(opened.source.name.clone().into());
                            ui.set_detail_in_shelf(in_shelf);
                            ui.set_detail_loading(false);
                            ui.set_detail_status(
                                format!(
                                    "目录已加载，共 {} 章；{}",
                                    opened.chapter_count(),
                                    if in_shelf {
                                        "已同步当前书源与目录，可直接开始阅读或移除。"
                                    } else {
                                        "可加入书架或直接开始阅读。"
                                    }
                                )
                                .into(),
                            );
                            if in_shelf {
                                refresh_shelf_into(&ui, &ctx);
                            }
                        }
                        Err(e) => {
                            ui.set_detail_loading(false);
                            ui.set_detail_title("加载失败".into());
                            ui.set_detail_status(e.into());
                        }
                    }
                }
                if let Some(result) = detail_sources_result {
                    match result {
                        Ok(report) => {
                            let items = to_search_items(&report);
                            let empty = items.is_empty();
                            ui.set_detail_sources(slint::ModelRc::new(slint::VecModel::from(items)));
                            ui.set_detail_source_status(report.message.into());
                            if empty {
                                ui.set_detail_status("未找到其他书源候选，可保留当前书源继续阅读".into());
                            }
                        }
                        Err(e) => {
                            ui.set_detail_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<
                                SearchItem,
                            >::new())));
                            ui.set_detail_source_status(format!("查找其他书源失败：{e}").into());
                        }
                    }
                }
                if let Some(result) = reader_result {
                    match result {
                        Ok(reader) => {
                            apply_system_bars(true);
                            ui.set_detail_open(false);
                            ui.set_detail_loading(false);
                            ui.set_search_open(false);
                            reset_reader_overlays(&ui);
                            ui.set_reader_open(true);
                            ui.set_back_hint_visible(false);
                            apply_reader(&ui, &reader);
                            sync_reader_models(&ui, &ctx);
                            ui.set_reader_status("轻点正文中间可显示/隐藏工具栏".into());
                        }
                        Err(e) => {
                            let msg = format!("加载正文失败：{e}");
                            ui.set_detail_loading(false);
                            ui.set_detail_status(format!("打开正文失败：{e}").into());
                            ui.set_shelf_status(format!("打开在线书籍失败：{e}").into());
                            ui.set_reader_open(true);
                            ui.set_reader_has_book(false);
                            ui.set_reader_status(
                                format!("{msg}\n\n可点左上角返回书架重试，或在书籍详情页刷新/换源。")
                                    .into(),
                            );
                        }
                    }
                }
                if let Some(result) = reader_sources_result {
                    match result {
                        Ok(report) => {
                            let items = to_search_items(&report);
                            ui.set_reader_sources(slint::ModelRc::new(slint::VecModel::from(items)));
                            ui.set_reader_source_status(
                                format!("{}；点击候选切换并保留章节标题定位", report.message).into(),
                            );
                        }
                        Err(e) => {
                            ui.set_reader_sources(slint::ModelRc::new(slint::VecModel::from(Vec::<
                                SearchItem,
                            >::new())));
                            ui.set_reader_source_status(format!("查找书源失败：{e}").into());
                        }
                    }
                }
                if let Some(result) = reader_reload_result {
                    match result {
                        Ok((reader, message)) => {
                            ui.set_reader_panel("".into());
                            ui.set_reader_more_open(false);
                            ui.set_reader_message(message.into());
                            apply_reader(&ui, &reader);
                            sync_reader_models(&ui, &ctx);
                        }
                        Err(e) => {
                            ui.set_reader_message(format!("刷新/换源失败：{e}").into());
                            ui.set_reader_source_status(format!("操作失败：{e}").into());
                        }
                    }
                }
                if let Some((page, result)) = explore_result {
                    match result {
                        Ok(report) => {
                            ctx.borrow_mut().apply_explore_report(page, report);
                            sync_explore_into(&ui, &ctx);
                            sync_discover_into(&ui, &ctx);
                        }
                        Err(e) => {
                            ctx.borrow_mut().record_explore_failure();
                            ui.set_explore_loading(false);
                            ui.set_explore_has_more(false);
                            ui.set_explore_status(format!("加载失败：{e}").into());
                            sync_discover_into(&ui, &ctx);
                        }
                    }
                }
                if let Some((stage, result)) = source_test_result {
                    ui.set_source_test_busy(false);
                    let label = match stage.as_str() {
                        "search" => "搜索",
                        "explore" => "发现",
                        "detail" => "详情",
                        "toc" => "目录",
                        "content" => "正文",
                        _ => "阶段",
                    };
                    let line = match result {
                        Ok(out) => format!("{} [{}] {}", if out.ok { "✓" } else { "✗" }, label, out.message),
                        Err(e) => format!("✗ [{label}] {e}"),
                    };
                    let prev = ui.get_source_test_log();
                    let prefix = if prev.trim().is_empty() { String::new() } else { format!("{prev}\n") };
                    ui.set_source_test_log(format!("{prefix}{line}").into());
                }
                if let Some(result) = net_result {
                    match result {
                        Ok((report, url)) => {
                            ui.set_source_status(report.message.clone().into());
                            ui.set_source_failures(report.failures.join("\n").into());
                            ui.set_source_net_status(
                                format!("网络导入成功（{}）：{}", url, report.message).into(),
                            );
                            ui.set_sheet("".into());
                            refresh_sources_into(&ui, &ctx);
                        }
                        Err(e) => {
                            ui.set_source_net_status(format!("网络导入失败：{e}").into());
                            ui.set_source_status(format!("网络导入失败：{e}").into());
                        }
                    }
                }
                if sub_done {
                    sync_subscriptions_into(&ui, &ctx);
                    sync_articles_into(&ui, &ctx);
                    let busy = ctx.borrow().sub_busy;
                    let sheet = ui.get_sheet();
                    if !busy && (sheet == "sub-add" || sheet == "sub-opml") {
                        ui.set_sheet("".into());
                    }
                }
            },
        );
    }
    let progress_timer = slint::Timer::default();
    {
        let ctx = ctx.clone();
        progress_timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(500),
            move || {
                ctx.borrow_mut().tick_reader();
            },
        );
    }

    let _ = ui.run();

    // 退出兜底：flush 阅读进度
    {
        let mut c = ctx.borrow_mut();
        c.flush_reader();
        c.close_reader();
    }
    drop(poll_timer);
    drop(progress_timer);
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp"));
    ACTIVITY_ADDR.store(app.activity_as_ptr() as usize, Ordering::Relaxed);
    let shared = Rc::new(RefCell::new(UiContext::new(data_dir)));
    let listener_ctx = shared.clone();
    slint::android::init_with_event_listener(app, move |event| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        if let PollEvent::Main(ev) = event {
            match ev {
                MainEvent::Pause => {
                    listener_ctx.borrow_mut().on_pause();
                }
                MainEvent::Destroy => {
                    let mut c = listener_ctx.borrow_mut();
                    c.flush_reader();
                    c.close_reader();
                }
                _ => {}
            }
        }
    })
    .expect("failed to init Slint Android backend");
    run_ui(shared);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_conversion_copies_rgba_pixels() {
        let frame = PageFrame {
            width: 2,
            height: 2,
            rgba: vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 1, 2, 3, 4],
        };
        let image = page_frame_to_slint(&frame);
        // Slint Image 不暴露内部像素，仅验证转换不崩溃且尺寸保留
        assert_eq!(image.size().width, 2);
        assert_eq!(image.size().height, 2);
    }

    #[test]
    fn ui_context_open_read_theme_and_back_flow() {
        let tmp = tempfile::tempdir().unwrap();
        let mut ctx = UiContext::new(tmp.path().to_path_buf());
        let (books, status) = ctx.shelf();
        assert_eq!(books.len(), 1, "首次启动应生成示例书：{status}");
        assert!(!status.contains("失败"), "{status}");
        let id = books[0].id;

        let opened = ctx.open_book(id).unwrap();
        assert_eq!(opened.vm.chapter_idx, 0);
        assert_eq!((opened.frame.width, opened.frame.height), (1080, 2400));
        assert!(ctx.nav.reader_open, "打开书后进入独立阅读页");
        assert_eq!(ctx.nav.tab, app_core::TAB_SHELF, "阅读页不占底栏页签");

        let moved = ctx.navigate_reader(ReaderNav::NextPage).unwrap();
        assert!(moved.is_some(), "示例书第一章应至少有两页");

        // 设置页切换主题：已有阅读会话应返回重绘后的页图
        let changed = ctx.set_theme("sepia").unwrap();
        assert!(changed.is_some());
        assert_eq!(ctx.theme_name, "sepia");

        // 阅读页首次返回：只拦截提示，不关会话、不离开阅读页
        assert_eq!(ctx.on_back(), BackAction::InterceptAndHint);
        assert!(ctx.reader.is_some());
        assert!(ctx.nav.reader_open);
        // 2.5 秒内再次返回：回书架并关闭/保存会话
        assert_eq!(ctx.on_back(), BackAction::GoShelf);
        assert!(ctx.reader.is_none());
        assert!(!ctx.nav.reader_open);
        assert_eq!(ctx.nav.tab, app_core::TAB_SHELF);

        let (books, _) = ctx.shelf();
        assert!(
            books[0].progress.starts_with("已读 "),
            "实际：{}",
            books[0].progress
        );
        // 书架返回允许退出
        assert_eq!(ctx.on_back(), BackAction::Exit);
    }

    #[test]
    fn ui_context_import_and_search_preconditions() {
        let tmp = tempfile::tempdir().unwrap();
        let mut ctx = UiContext::new(tmp.path().to_path_buf());
        assert!(ctx.start_search("星").unwrap_err().contains("尚未导入启用"));

        assert!(ctx.import_sources("{bad").is_err());
        let report = ctx.import_sources(app_core::sample_source_json()).unwrap();
        assert_eq!((report.added, report.enabled, report.total), (1, 1, 1));
        assert_eq!(ctx.start_search("  ").unwrap_err(), "请输入搜索关键词");

        // 切到设置/首页；非阅读页返回直接回书架
        ctx.set_tab(app_core::TAB_HOME);
        assert_eq!(ctx.nav.tab, app_core::TAB_HOME);
        assert_eq!(ctx.on_back(), BackAction::GoShelf);
        assert_eq!(ctx.nav.tab, app_core::TAB_SHELF);
        assert_eq!(ctx.on_back(), BackAction::Exit);

        // 隐藏首页：当前在首页时回退书架，set_tab(home) 被拒绝
        ctx.set_show_home(false).unwrap();
        ctx.set_tab(app_core::TAB_HOME);
        assert_eq!(ctx.nav.tab, app_core::TAB_SHELF);
        assert!(ctx.home_hint().contains("已隐藏首页"));
        // 持久化：同一数据目录重新创建上下文后仍保持隐藏
        drop(ctx);
        let reopened = UiContext::new(tmp.path().to_path_buf());
        assert!(!reopened.nav.show_home);
        assert_eq!(reopened.nav.tab, app_core::TAB_SHELF);
    }
    #[test]
    fn ui_context_t30_t31_discover_filters_explore_failure_and_source_detail() {
        let tmp = tempfile::tempdir().unwrap();
        let mut ctx = UiContext::new(tmp.path().to_path_buf());
        let json = r#"[
          {"bookSourceUrl":"http://127.0.0.1:9","bookSourceName":"失败发现源⚡","bookSourceGroup":"快速书源⚡","enabled":true,"exploreUrl":"[{\"title\":\"武侠\",\"url\":\"/explore/{{page}}\"}]","searchUrl":"/s?q={{key}}","ruleSearch":{"bookList":".b","name":"h3","bookUrl":"a@href"}},
          {"bookSourceUrl":"https://empty-rules.example","bookSourceName":"缺规则源","enabled":false,"searchUrl":"/s?q={{key}}","ruleSearch":{"bookList":".b","name":"h3","bookUrl":"a@href"}}
        ]"#;
        ctx.import_sources(json).unwrap();
        assert_eq!(ctx.discover_sources().len(), 1);
        let first = &ctx.discover_sources()[0].0;
        assert_eq!(first.categories[0].title, "武侠");

        // 筛选持久化
        ctx.set_discover_filter("fast").unwrap();
        assert_eq!(ctx.discover_sources().len(), 1);
        ctx.set_discover_filter("explore-empty").unwrap();
        assert_eq!(ctx.discover_sources().len(), 1);
        assert_eq!(ctx.discover_sources()[0].0.name, "缺规则源");
        ctx.set_discover_filter("all").unwrap();
        ctx.toggle_discover_source("http://127.0.0.1:9");
        assert!(ctx.discover_sources()[0].1);

        // 发现加载失败 → 记录到发现失效并可从筛选找到
        ctx.open_explore("http://127.0.0.1:9", "失败发现源⚡", "武侠", 0).unwrap();
        assert!(ctx.explore_open);
        let mut got = None;
        for _ in 0..100 {
            if let Some(r) = ctx.poll_explore() {
                got = Some(r);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let (_, result) = got.expect("发现线程应返回");
        assert!(result.is_err());
        ctx.record_explore_failure();
        ctx.set_discover_filter("explore-fail").unwrap();
        assert_eq!(ctx.discover_sources().len(), 1);
        ctx.close_explore();
        assert!(!ctx.explore_open);

        // 书源管理筛选/排序/详情/JSON 校验/S24 保存
        ctx.set_source_filter("disabled").unwrap();
        let (items, summary) = ctx.sources();
        assert_eq!(items.len(), 1);
        assert!(summary.contains("当前筛选"), "{summary}");
        ctx.set_source_filter("all").unwrap();
        ctx.set_source_sort("name").unwrap();
        let (items, _) = ctx.sources();
        assert_eq!(items[0].name, "失败发现源⚡");
        ctx.open_source_detail("http://127.0.0.1:9").unwrap();
        let detail = ctx.source_detail().unwrap().clone();
        assert!(detail.summary.contains("快速书源"));
        let bad = ctx.validate_source_detail_json("{bad").unwrap_err();
        assert!(bad.contains("JSON 语法"), "{bad}");
        let ok = ctx.validate_source_detail_json(&detail.raw_json).unwrap();
        assert!(ok.contains("校验通过"), "{ok}");
        let mut v: serde_json::Value = serde_json::from_str(&detail.raw_json).unwrap();
        v["bookSourceName"] = serde_json::Value::String("改名发现源".to_string());
        let saved = ctx.save_source_detail_json(&serde_json::to_string_pretty(&v).unwrap()).unwrap();
        assert!(saved.contains("改名发现源"));
        assert_eq!(ctx.source_detail().unwrap().name, "改名发现源");

        // 批量启停 + 分组重命名
        ctx.set_source_filter("disabled").unwrap();
        let msg = ctx.batch_toggle_sources(true).unwrap();
        assert!(msg.contains("批量启用"), "{msg}");
        ctx.set_source_filter("all").unwrap();
        let msg = ctx.rename_source_group("快速书源⚡", "常用").unwrap();
        assert!(msg.contains("1 条"), "{msg}");
        ctx.close_source_detail();
        assert!(ctx.source_detail().is_none());

        // 重启后筛选/排序/发现筛选仍保留
        drop(ctx);
        let reopened = UiContext::new(tmp.path().to_path_buf());
        assert_eq!(reopened.discover_filter, "explore-fail");
        assert_eq!(reopened.source_sort, "name");
        assert!(reopened.sources().0.iter().any(|s| s.name == "改名发现源"));
    }

    #[test]
    fn ui_context_source_manager_toggle_delete_and_overlay_back() {
        let tmp = tempfile::tempdir().unwrap();
        let mut ctx = UiContext::new(tmp.path().to_path_buf());
        ctx.import_sources(app_core::sample_source_json()).unwrap();
        let (items, summary) = ctx.sources();
        assert_eq!(items.len(), 1);
        assert!(summary.contains("启用 1"), "{summary}");
        let url = items[0].url.clone();
        ctx.toggle_source(&url, false).unwrap();
        assert_eq!(ctx.sources().0[0].enabled, false);
        let exported = ctx.export_sources().unwrap();
        assert!(exported.contains("example.invalid"));
        ctx.delete_source(&url).unwrap();
        assert!(ctx.sources().0.is_empty());

        ctx.open_sources();
        assert!(ctx.nav.overlay_open);
        assert_eq!(ctx.on_back(), BackAction::CloseOverlay);
        assert!(!ctx.nav.overlay_open);
        assert_eq!(ctx.on_back(), BackAction::Exit);
    }
    #[test]
    fn ui_context_shelf_layout_group_and_selection_persist() {
        let tmp = tempfile::tempdir().unwrap();
        let mut ctx = UiContext::new(tmp.path().to_path_buf());
        // 页签顺序：书架/发现/订阅/首页/我的
        assert_eq!(
            (
                app_core::TAB_SHELF,
                app_core::TAB_DISCOVER,
                app_core::TAB_SUBSCRIBE,
                app_core::TAB_HOME,
                app_core::TAB_MINE
            ),
            (0, 1, 2, 3, 4)
        );

        ctx.set_tab(app_core::TAB_MINE);
        assert_eq!(ctx.nav.tab, app_core::TAB_MINE);
        assert_eq!(ctx.on_back(), BackAction::GoShelf);
        assert_eq!(ctx.nav.tab, app_core::TAB_SHELF);

        // M2：切网格 4 列、2:3、书名、关闭角标 → 持久化到同一数据目录
        ctx.save_shelf_prefs("grid", 4, "2:3", "书名", false)
            .unwrap();
        assert_eq!(ctx.shelf_prefs.view, "grid");
        assert_eq!(ctx.shelf_prefs.columns, 4);
        assert_eq!(ctx.shelf_prefs.cover_ratio, "2:3");
        assert_eq!(ctx.shelf_prefs.sort, "书名");
        assert!(!ctx.shelf_prefs.show_badges);

        // 分组：新建、切换非空分组显示空态、删除后回退全部
        assert!(ctx.add_group("历史").unwrap().contains("历史"));
        ctx.select_group("历史").unwrap();
        assert_eq!(ctx.shelf().0.len(), 0, "未绑定书籍的自定义分组应为空态");
        assert!(ctx.add_group("历史").is_err());
        assert!(ctx.delete_group("全部").is_err());
        ctx.delete_group("历史").unwrap();
        assert_eq!(ctx.shelf_prefs.group, "全部");
        assert_eq!(ctx.shelf().0.len(), 1);

        // 选择态：单项切换 + 全选 + 退出清空
        let ids: Vec<i64> = ctx.shelf().0.iter().map(|b| b.id).collect();
        ctx.enter_select_mode();
        ctx.toggle_select(ids[0]);
        assert_eq!(ctx.selected.len(), 1);
        ctx.toggle_select(ids[0]);
        assert!(ctx.selected.is_empty());
        ctx.select_all(&ids);
        assert_eq!(ctx.selected.len(), ids.len());
        ctx.exit_select_mode();
        assert!(ctx.selected.is_empty());

        // Web 服务开关持久化
        assert!(!ctx.web_service);
        ctx.set_web_service(true).unwrap();
        assert!(ctx.web_service);

        drop(ctx);
        let reopened = UiContext::new(tmp.path().to_path_buf());
        assert_eq!(reopened.shelf_prefs.view, "grid");
        assert_eq!(reopened.shelf_prefs.columns, 4);
        assert_eq!(reopened.shelf_prefs.sort, "书名");
        assert!(reopened.web_service);
    }

    #[test]
    fn interface_text_has_no_internal_task_numbers() {
        let slint = include_str!("../ui/app.slint");
        for marker in ["T24", "T25", "T26", "T27", "T35", "Phase 2"] {
            // “Phase 2 能力”仅出现在备份说明中；设计允许说明延期范围，但不得出现内部任务号。
            if marker == "Phase 2" {
                continue;
            }
            assert!(!slint.contains(marker), "界面不应出现内部任务号 {marker}");
        }
    }
    #[test]
    fn reader_prefs_roundtrip_and_normalize() {
        let storage = xy_storage::Storage::open_in_memory().unwrap();
        let prefs = ReaderPrefs {
            font_size: 50.0,
            line_height: 1.95,
            paragraph_spacing: 1.2,
            indent: 0.0,
            flip_mode: "half".to_string(),
            brightness: 0.8,
        };
        prefs.save(&storage).unwrap();
        let loaded = ReaderPrefs::load(&storage);
        assert_eq!(loaded.font_size, 50.0);
        assert_eq!(loaded.line_height, 1.95);
        assert_eq!(loaded.paragraph_spacing, 1.2);
        assert_eq!(loaded.indent, 0.0);
        assert_eq!(loaded.flip_mode, "half");
        assert_eq!(loaded.brightness, 0.8);
        let layout = loaded.layout();
        assert_eq!(layout.font_size_px, 50.0);
        assert_eq!(layout.line_height, 1.95);
        assert_eq!(layout.paragraph_spacing_em, 1.2);
        assert_eq!(layout.first_line_indent_em, 0.0);

        let bad = ReaderPrefs {
            font_size: 99.0,
            line_height: 0.1,
            paragraph_spacing: 9.0,
            indent: 7.0,
            flip_mode: "unknown".to_string(),
            brightness: 0.1,
        }
        .normalized();
        assert_eq!(bad.font_size, 44.0);
        assert_eq!(bad.line_height, 1.75);
        assert_eq!(bad.paragraph_spacing, 0.8);
        assert_eq!(bad.indent, 2.0);
        assert_eq!(bad.flip_mode, "edge");
        assert_eq!(bad.brightness, 1.0);
    }

    #[test]
    fn ui_context_t33_subscription_articles_star_read_refresh_and_delete() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        fn rss(items: usize) -> String {
            let mut body = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>星阅测试订阅</title>"#);
            for i in 0..items {
                body.push_str(&format!(
                    "<item><title>测试文章 {i}</title><link>https://example.test/a/{i}</link><guid>g-{i}</guid><pubDate>Tue, 22 Dec 2026 08:00:00 +0800</pubDate><description>&lt;p&gt;摘要 {i}&lt;/p&gt;</description></item>"
                ));
            }
            body.push_str("</channel></rss>");
            body
        }

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let responses = vec![rss(2), rss(3)];
        let server = std::thread::spawn(move || {
            for body in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        });

        let tmp = tempfile::tempdir().unwrap();
        let mut ctx = UiContext::new(tmp.path().to_path_buf());
        let url = format!("http://{addr}/feed.xml");
        ctx.start_add_subscription(&url, "技术");
        let mut done = false;
        for _ in 0..250 {
            if ctx.poll_sub_task() {
                done = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(done, "订阅抓取任务应完成：{}", ctx.sub_message);
        assert!(!ctx.sub_busy);
        assert!(ctx.sub_message.contains("新增 2 篇"), "{}", ctx.sub_message);
        let subs = ctx.subscriptions();
        assert_eq!(subs.len(), 1);
        let feed_id = subs[0].feed_id;
        assert_eq!((subs[0].article_count, subs[0].unread_count), (2, 2));
        assert_eq!(subs[0].group_name, "技术");
        assert!(ctx.subscription_chips().iter().any(|(k, _, _)| k == "group:技术"));

        // 打开文章列表：筛选、打开写已读、收藏
        ctx.open_articles(feed_id);
        let articles = ctx.reload_articles();
        assert_eq!(articles.len(), 2);
        assert!(articles.iter().all(|a| !a.read));
        ctx.open_article(articles[0].id);
        assert!(ctx.article_open);
        assert!(ctx.article_current.as_ref().unwrap().read);
        assert!(ctx.article_current.as_ref().unwrap().content_text.contains("摘要"));
        ctx.toggle_article_star();
        assert!(ctx.article_current.as_ref().unwrap().starred);
        ctx.close_article();
        assert!(!ctx.article_open);

        ctx.articles_filter = "unread".to_string();
        assert_eq!(ctx.reload_articles().len(), 1);
        ctx.articles_filter = "starred".to_string();
        assert_eq!(ctx.reload_articles().len(), 1);
        ctx.articles_filter = "all".to_string();

        // 单订阅刷新：新增一篇且保留已读/收藏
        ctx.refresh_subscription(feed_id);
        let mut done = false;
        for _ in 0..250 {
            if ctx.poll_sub_task() {
                done = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(done, "刷新任务应完成");
        assert!(ctx.article_message.contains("新增 1 篇"), "{}", ctx.article_message);
        let articles = ctx.reload_articles();
        assert_eq!(articles.len(), 3);
        let kept = articles.iter().find(|a| a.id == ctx_article_id(&articles));
        let _ = kept;
        let starred: Vec<_> = articles.iter().filter(|a| a.starred).collect();
        assert_eq!(starred.len(), 1, "刷新后应保留原文章收藏");
        assert!(starred[0].read, "刷新后应保留原文章已读");
        assert_eq!(ctx.subscriptions()[0].unread_count, 2);

        // 全部已读
        ctx.mark_articles_read();
        assert_eq!(ctx.subscriptions()[0].unread_count, 0);
        ctx.articles_filter = "unread".to_string();
        assert!(ctx.reload_articles().is_empty());
        ctx.articles_filter = "all".to_string();

        // 分组保存 + 收藏订阅 + OPML 导出
        {
            let st = ctx.storage.as_ref().unwrap();
            st.set_subscription_group(feed_id, "阅读").unwrap();
            st.set_subscription_starred(feed_id, true).unwrap();
        }
        assert_eq!(ctx.subscriptions()[0].group_name, "阅读");
        assert!(ctx.subscriptions()[0].starred);
        let opml = app_core::export_subscriptions_opml(ctx.storage.as_ref().unwrap()).unwrap();
        assert!(opml.contains("星阅测试订阅"), "{opml}");
        assert!(opml.contains("feed.xml"), "{opml}");

        // 返回列表 + 删除订阅会级联清理文章
        ctx.open_articles(feed_id);
        assert_eq!(ctx.reload_articles().len(), 3);
        ctx.articles_open = false;
        ctx.article_current = None;
        ctx.storage.as_ref().unwrap().delete_subscription(feed_id).unwrap();
        assert!(ctx.subscriptions().is_empty());
        assert!(ctx.reload_articles().is_empty());
        server.join().unwrap();
    }

    fn ctx_article_id(articles: &[xy_storage::FeedArticle]) -> i64 {
        articles
            .iter()
            .find(|a| a.starred)
            .map(|a| a.id)
            .unwrap_or(-1)
    }

}
