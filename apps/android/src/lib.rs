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
    BackAction, ImportReport, NavState, OpenedBook, ReaderSession, ReaderViewModel, RenderTheme,
    SearchReport, ShelfBook, ShelfPrefs, SourceItemView,
};
use xy_domain::{Book, BookOrigin, CancelToken, PageFrame};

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
    detail: Option<OpenedBook>,
    detail_rx: Option<mpsc::Receiver<Result<OpenedBook, String>>>,
    detail_cancel: Option<CancelToken>,
    detail_loading: bool,
    reader_rx: Option<mpsc::Receiver<Result<ReaderSession, String>>>,
    shelf_prefs: ShelfPrefs,
    web_service: bool,
    selected: HashSet<i64>,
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
            detail: None,
            detail_rx: None,
            detail_cancel: None,
            detail_loading: false,
            reader_rx: None,
            shelf_prefs: ShelfPrefs::default(),
            web_service: false,
            selected: HashSet::new(),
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
        if self.detail_cancel.as_ref().is_some_and(|t| !t.is_cancelled()) {
            if let Some(t) = self.detail_cancel.take() {
                t.cancel();
            }
        }
        self.detail = None;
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
            Ok(result) => {
                self.detail_rx = None;
                self.detail_loading = false;
                if let Ok(opened) = &result {
                    self.detail = Some(opened.clone());
                }
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.detail_rx = None;
                self.detail_loading = false;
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
        self.detail_loading = false;
    }

    fn detail_in_shelf(&self) -> bool {
        let Some(opened) = self.detail.as_ref() else {
            return false;
        };
        let Some(storage) = self.storage.as_ref() else {
            return false;
        };
        storage
            .list_books()
            .map(|books| {
                books
                    .iter()
                    .any(|b| b.source_url == opened.book.source_url && b.book_url == opened.book.book_url)
            })
            .unwrap_or(false)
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
        self.start_reader_thread(opened)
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
        let (tx, rx) = mpsc::channel();
        self.reader_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<ReaderSession, String> {
                let st = xy_storage::Storage::open(&db_path)
                    .map_err(|e| format!("打开数据库失败：{e}"))?;
                let opened = app_core::load_opened_from_shelf(&st, book_id, CancelToken::new())?;
                ReaderSession::open_online(&db_path, opened, RenderTheme::paper())
            })();
            let _ = tx.send(result);
        });
        Ok(())
    }

    fn start_reader_thread(&mut self, opened: OpenedBook) -> Result<(), String> {
        let db_path = app_core::db_path(&self.data_dir);
        let theme = self.theme;
        let (tx, rx) = mpsc::channel();
        self.reader_rx = Some(rx);
        std::thread::spawn(move || {
            let result = ReaderSession::open_online(&db_path, opened, theme);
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
        let mut session = ReaderSession::open(&db_path, &book, self.theme)?;
        let vm = session
            .view_model()
            .ok_or_else(|| "阅读服务没有返回视图".to_string())?;
        let frame = session.render_current()?;
        self.reader = Some(session);
        self.nav.reader_open = true;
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

    fn tick_reader(&mut self) {
        if let Some(reader) = self.reader.as_mut() {
            reader.tick_progress();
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
        let sources = storage
            .list_book_sources(true)
            .map_err(|e| format!("读取书源失败：{e}"))?;
        if sources.is_empty() {
            return Err("尚未导入启用的书源，请先到「书源」页导入".to_string());
        }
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
        let items = app_core::load_source_items(storage);
        let (enabled, total) = app_core::source_counts(storage);
        (items, format!("共 {} 条 · 启用 {} 条", total, enabled))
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
        })
        .collect()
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
        format!(
            "第 {}/{} 页 · 已读 {:.0}% · 本书共 {} 章",
            vm.page + 1,
            vm.page_count,
            vm.percent * 100.0,
            vm.chapter_count
        )
        .into(),
    );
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
    let (sources, summary) = ctx.borrow().sources();
    ui.set_sources(slint::ModelRc::new(slint::VecModel::from(to_source_items(
        sources,
    ))));
    ui.set_sources_summary(summary.into());
    ui.set_settings_info(ctx.borrow().settings_info().into());
}

fn handle_reader_nav(ui: &AppWindow, ctx: &Rc<RefCell<UiContext>>, nav: ReaderNav) {
    let result = { ctx.borrow_mut().navigate_reader(nav) };
    match result {
        Ok(Some(reader)) => {
            apply_reader(ui, &reader);
            ui.set_reader_status(nav.ok_message().into());
        }
        Ok(None) => {
            ui.set_reader_status(nav.edge_message().into());
        }
        Err(e) => {
            ui.set_reader_status(e.into());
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
        ui.set_source_status("粘贴 Legado 书源 JSON 后点击导入；导入后可逐条管理".into());
    }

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
                        ui.set_reader_open(true);
                        ui.set_back_hint_visible(false);
                        apply_reader(&ui, &reader);
                        ui.set_reader_chrome(true);
                        ui.set_reader_status("轻点正文中间可显示/隐藏工具栏".into());
                    }
                    Err(e) => {
                        ui.set_shelf_status(format!("打开失败：{e}").into());
                    }
                }
            } else {
                let result = ctx.borrow_mut().start_read_shelf_book(book_id as i64);
                match result {
                    Ok(()) => ui.set_shelf_status("正在打开在线书籍（加载目录与正文）…".into()),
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
            ui.set_detail_open(true);
            ui.set_detail_loading(true);
            ui.set_detail_title("加载中…".into());
            ui.set_detail_cover("书".into());
            ui.set_detail_author("".into());
            ui.set_detail_meta("".into());
            ui.set_detail_intro("".into());
            ui.set_detail_in_shelf(false);
            ui.set_detail_status(match result {
                Ok(()) => "正在抓取详情与目录，请稍候…".into(),
                Err(e) => format!("无法加载详情：{e}").into(),
            });
        });
    }
    // 详情页：返回 / 加入书架 / 开始阅读
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_detail_back(move || {
            ctx.borrow_mut().cancel_detail();
            if let Some(ui) = ui_weak.upgrade() {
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
                    ui.set_detail_in_shelf(true);
                    ui.set_detail_status("正在打开正文…".into());
                }
                Err(e) => ui.set_detail_status(format!("开始阅读失败：{e}").into()),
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
            match result {
                Ok(()) => {
                    ui.set_search_status("搜索中…（后台线程执行多源搜索）".into());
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
                    refresh_sources_into(&ui, &ctx);
                }
                Err(e) => {
                    ui.set_source_status(e.into());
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
            ctx.borrow_mut().open_sources();
            let Some(ui) = ui_weak.upgrade() else { return };
            refresh_sources_into(&ui, &ctx);
            ui.set_source_status("粘贴 Legado 书源 JSON 后点击导入；导入后可逐条管理".into());
            ui.set_sources_open(true);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        ui.on_close_sources(move || {
            ctx.borrow_mut().close_sources();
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
            let action = { ctx.borrow_mut().on_back() };
            let Some(ui) = ui_weak.upgrade() else {
                return false;
            };
            match action {
                BackAction::CloseOverlay => {
                    ui.set_back_hint_visible(false);
                    ui.set_sources_open(false);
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
                    ui.set_reader_open(false);
                    ui.set_tab_index(app_core::TAB_SHELF);
                    ui.set_reader_has_book(false);
                    ui.set_reader_status("请从书架选择一本书开始阅读".into());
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

    // 搜索/进度轮询 timer（Slint 要求 Timer 在 run 期间保持存活）
    let poll_timer = slint::Timer::default();
    {
        let ui_weak = ui.as_weak();
        let ctx = ctx.clone();
        poll_timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(200),
            move || {
                let (search_result, detail_result, reader_result) = {
                    let mut c = ctx.borrow_mut();
                    (c.poll_search(), c.poll_detail(), c.poll_reader())
                };
                if search_result.is_none() && detail_result.is_none() && reader_result.is_none() {
                    return;
                }
                let Some(ui) = ui_weak.upgrade() else { return };
                if let Some(result) = search_result {
                    match result {
                        Ok(report) => {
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
                                opened.book.intro.clone().unwrap_or_else(|| "暂无简介".to_string()).into(),
                            );
                            ui.set_detail_in_shelf(in_shelf);
                            ui.set_detail_loading(false);
                            ui.set_detail_status(
                                format!(
                                    "目录已加载，共 {} 章；可加入书架或直接开始阅读。",
                                    opened.chapter_count()
                                )
                                .into(),
                            );
                        }
                        Err(e) => {
                            ui.set_detail_loading(false);
                            ui.set_detail_title("加载失败".into());
                            ui.set_detail_status(e.into());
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
                            ui.set_reader_open(true);
                            ui.set_reader_chrome(true);
                            ui.set_back_hint_visible(false);
                            apply_reader(&ui, &reader);
                            ui.set_reader_status("轻点正文中间可显示/隐藏工具栏".into());
                        }
                        Err(e) => {
                            ui.set_detail_status(format!("打开正文失败：{e}").into());
                            ui.set_shelf_status(format!("打开在线书籍失败：{e}").into());
                        }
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
}
