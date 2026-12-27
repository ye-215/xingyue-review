//! 字体管理 Binder（XY-ARCH-008 §5.2 / XY-PLAN-015 Phase 6）。
//!
//! 下载/导入在后台线程完成网络与文件读取，管理器锁内只做校验/落盘；主线程通过事件轮询
//! 刷新字体目录、应用字体选择并触发重排，不跨线程触碰 Slint 对象。

use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::composition::{BuiltinFontSpec, FontStatus};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};
use xy_reader_model::SourceCancel;
use xy_reader_net::{NetClient, NetConfig, NetHttpFetcher, NetRequest};

use super::font_catalog::{build_reader_font_catalog, FontCatalogView};
use super::settings::run_settings_action;
use crate::composition::{pick_font_file, RegistryFontProvider};
use crate::{AppState, ReaderSliceWindow, ReaderUi};

/// 单文件导入上限（与平台 `MAX_IMPORT_FONT_BYTES` 一致；读文件前先按元数据拦截）。
const MAX_IMPORT_FONT_BYTES: u64 = 50 * 1024 * 1024;
/// 字体/许可证下载总大小上限（最大内置字体约 25 MiB，留足校验与重定向余量）。
const MAX_FONT_FETCH_BYTES: usize = 64 * 1024 * 1024;
const FONT_FETCH_TIMEOUT_MS: u64 = 120_000;

/// 后台字体任务回到 UI 线程的事件。
#[derive(Debug)]
pub(crate) enum FontEvent {
    Progress { id: String, done: u64, total: u64 },
    Downloaded { id: String },
    Imported { id: String },
    Failed { message: String },
    DownloadFailed { id: String, message: String },
}

/// 字体目录投影：从注册表与当前设置重建列表，并把当前字体 logical id 映射到选择索引。
pub(crate) fn sync_font_catalog(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (provider, active_id, progress) = {
        let borrowed = state.borrow();
        (
            borrowed.font_provider.clone(),
            borrowed.host.settings().current().font_family.clone(),
            borrowed.font_progress.clone(),
        )
    };
    let items = build_reader_font_catalog(FontCatalogView {
        provider: Some(provider.as_ref()),
        active_id: &active_id,
        progress: &progress,
    });
    let active_index = items
        .iter()
        .position(|item| item.logical_id.as_str() == active_id)
        .unwrap_or(0) as i32;
    let ui = window.global::<ReaderUi>();
    ui.set_reader_fonts(ModelRc::from(Rc::new(VecModel::from(items))));
    ui.set_reader_font_choice(active_index);
}

fn registry_id_at(state: &Rc<RefCell<AppState>>, index: i32) -> Option<String> {
    let provider = state.borrow().font_provider.clone();
    provider
        .catalog()
        .into_iter()
        .nth(usize::try_from(index).ok()?)
        .map(|entry| entry.logical_id)
}

fn send_event(tx: &Sender<FontEvent>, event: FontEvent) {
    if tx.send(event).is_err() {
        eprintln!("字体后台任务通知 UI 失败：主线程事件轮询已退出");
    }
}

fn show_toast(window: &ReaderSliceWindow, message: impl Into<String>) {
    window
        .global::<ReaderUi>()
        .set_reader_toast(message.into().into());
}

fn font_display_name(provider: &RegistryFontProvider, logical_id: &str) -> String {
    provider
        .catalog()
        .into_iter()
        .find(|entry| entry.logical_id == logical_id)
        .map(|entry| entry.display_name)
        .unwrap_or_else(|| logical_id.to_string())
}

/// 把已安装字体设为当前字体：先同步注册表 active，再提交设置触发当前页重排；失败回滚。
fn apply_font_by_id(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    logical_id: &str,
) -> bool {
    let provider = state.borrow().font_provider.clone();
    let previous = state.borrow().host.settings().current().font_family.clone();
    if let Err(error) = provider.set_active(logical_id) {
        sync_font_catalog(state, window);
        show_toast(window, format!("切换字体失败：{error}"));
        return false;
    }
    if previous != logical_id
        && !run_settings_action(state, window, |settings| {
            settings.set_font_family(logical_id)
        })
    {
        if let Err(error) = provider.set_active(&previous) {
            eprintln!("回滚字体 active 状态失败：{error}");
        }
        sync_font_catalog(state, window);
        return false;
    }
    sync_font_catalog(state, window);
    true
}

fn select_font_at(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, index: i32) {
    let Some(id) = registry_id_at(state, index) else {
        return;
    };
    let entry = state
        .borrow()
        .font_provider
        .catalog()
        .into_iter()
        .find(|entry| entry.logical_id == id);
    let Some(entry) = entry else {
        return;
    };
    let ready =
        entry.source == "system" || matches!(entry.status, FontStatus::Ready | FontStatus::Active);
    if !ready {
        return;
    }
    apply_font_by_id(state, window, &id);
}

fn request_download_at(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, index: i32) {
    let Some(id) = registry_id_at(state, index) else {
        return;
    };
    let (provider, tx) = {
        let borrowed = state.borrow();
        (
            borrowed.font_provider.clone(),
            borrowed.font_event_tx.clone(),
        )
    };
    if state.borrow().font_progress.contains_key(&id) {
        return;
    }
    let spec = match provider.builtin_spec(&id) {
        Ok(spec) => spec,
        Err(error) => {
            show_toast(window, error);
            return;
        }
    };
    state
        .borrow_mut()
        .font_progress
        .insert(id.clone(), (0, spec.size_bytes));
    sync_font_catalog(state, window);
    let worker_tx = tx.clone();
    let worker_id = id.clone();
    let spawned = thread::Builder::new()
        .name("xy-font-download".into())
        .spawn(move || download_font_worker(provider, spec, worker_id, worker_tx));
    if let Err(error) = spawned {
        state.borrow_mut().font_progress.remove(&id);
        if let Err(record_error) = state
            .borrow()
            .font_provider
            .record_failure(&id, error.to_string())
        {
            eprintln!("记录字体下载失败状态失败：{record_error}");
        }
        send_event(
            &tx,
            FontEvent::DownloadFailed {
                id,
                message: format!("无法启动下载线程：{error}"),
            },
        );
    }
}

fn request_import(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (provider, tx) = {
        let borrowed = state.borrow();
        (
            borrowed.font_provider.clone(),
            borrowed.font_event_tx.clone(),
        )
    };
    if let Err(error) = thread::Builder::new()
        .name("xy-font-import".into())
        .spawn(move || import_font_worker(provider, tx))
    {
        show_toast(window, format!("无法启动导入线程：{error}"));
    }
}

fn request_delete_at(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, index: i32) {
    let Some(id) = registry_id_at(state, index) else {
        return;
    };
    let provider = state.borrow().font_provider.clone();
    let name = font_display_name(&provider, &id);
    match provider.remove_font(&id) {
        Ok(new_active) => {
            let current = state.borrow().host.settings().current().font_family.clone();
            let fallback = current == id && new_active != current;
            if fallback {
                if !run_settings_action(state, window, |settings| {
                    settings.set_font_family(&new_active)
                }) {
                    eprintln!("删除字体后提交回退设置失败");
                }
            }
            sync_font_catalog(state, window);
            if fallback {
                show_toast(
                    window,
                    format!("已删除字体「{name}」，当前字体已回退系统默认"),
                );
            } else {
                show_toast(window, format!("已删除字体「{name}」"));
            }
        }
        Err(error) => show_toast(window, format!("删除字体失败：{error}")),
    }
}

/// 安装字体选择/下载/导入/删除回调（由 main 在初始化字体目录后调用一次）。
pub(crate) fn install_font_callbacks(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let ui = window.global::<ReaderUi>();

    let state_select = state.clone();
    let weak_select = window.as_weak();
    ui.on_select_font(move |index| {
        let Some(window) = weak_select.upgrade() else {
            return;
        };
        select_font_at(&state_select, &window, index);
    });

    let state_download = state.clone();
    let weak_download = window.as_weak();
    ui.on_download_font(move |index| {
        let Some(window) = weak_download.upgrade() else {
            return;
        };
        request_download_at(&state_download, &window, index);
    });

    let state_import = state.clone();
    let weak_import = window.as_weak();
    ui.on_import_font(move || {
        let Some(window) = weak_import.upgrade() else {
            return;
        };
        request_import(&state_import, &window);
    });

    let state_delete = state.clone();
    let weak_delete = window.as_weak();
    ui.on_delete_font(move |index| {
        let Some(window) = weak_delete.upgrade() else {
            return;
        };
        request_delete_at(&state_delete, &window, index);
    });
}

/// 安装后台字体事件轮询定时器；返回值必须由 main 持有到窗口退出。
pub(crate) fn install_font_event_poll(
    state: Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> Timer {
    let timer = Timer::default();
    let weak = window.as_weak();
    timer.start(TimerMode::Repeated, Duration::from_millis(80), move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let events: Vec<FontEvent> = {
            let borrowed = state.borrow();
            borrowed.font_event_rx.try_iter().collect()
        };
        for event in events {
            handle_font_event(&state, &window, event);
        }
    });
    timer
}

fn handle_font_event(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow, event: FontEvent) {
    match event {
        FontEvent::Progress { id, done, total } => {
            state.borrow_mut().font_progress.insert(id, (done, total));
            sync_font_catalog(state, window);
        }
        FontEvent::Downloaded { id } => {
            state.borrow_mut().font_progress.remove(&id);
            let provider = state.borrow().font_provider.clone();
            let name = font_display_name(&provider, &id);
            if apply_font_by_id(state, window, &id) {
                show_toast(window, format!("已下载并应用字体「{name}」"));
            }
        }
        FontEvent::Imported { id } => {
            let provider = state.borrow().font_provider.clone();
            let name = font_display_name(&provider, &id);
            if apply_font_by_id(state, window, &id) {
                show_toast(window, format!("已导入并应用字体「{name}」"));
            }
        }
        FontEvent::DownloadFailed { id, message } => {
            state.borrow_mut().font_progress.remove(&id);
            sync_font_catalog(state, window);
            show_toast(window, format!("字体下载失败：{message}"));
        }
        FontEvent::Failed { message } => {
            show_toast(window, message);
        }
    }
}

struct FontTransport {
    fetcher: NetHttpFetcher,
}

impl FontTransport {
    fn new() -> Result<Self, String> {
        let config = NetConfig {
            max_bytes: MAX_FONT_FETCH_BYTES,
            default_timeout_ms: FONT_FETCH_TIMEOUT_MS,
            ..NetConfig::default()
        };
        let (client, _cookies) = NetClient::new_with_cookies(config)
            .map_err(|error| format!("初始化字体下载网络客户端失败：{error}"))?;
        let fetcher = NetHttpFetcher::new(client)
            .map_err(|error| format!("初始化字体下载线程失败：{error}"))?;
        Ok(Self { fetcher })
    }

    fn fetch(&self, url: &str) -> Result<Vec<u8>, String> {
        let mut request = NetRequest::get(url)
            .with_timeout_ms(FONT_FETCH_TIMEOUT_MS)
            .with_cookie_jar(false);
        request.max_bytes = MAX_FONT_FETCH_BYTES;
        let response = self
            .fetcher
            .fetch_net(&request, &SourceCancel::new())
            .map_err(|error| error.to_string())?;
        if !response.is_success() {
            return Err(format!("HTTP {}", response.status));
        }
        if response.truncated {
            return Err("响应超出字体下载大小上限".into());
        }
        Ok(response.raw_bytes)
    }
}

fn download_font_worker(
    provider: Arc<RegistryFontProvider>,
    spec: BuiltinFontSpec,
    id: String,
    tx: Sender<FontEvent>,
) {
    send_event(
        &tx,
        FontEvent::Progress {
            id: id.clone(),
            done: 0,
            total: spec.size_bytes,
        },
    );
    let result = fetch_and_install_builtin(&provider, &spec, &tx);
    match result {
        Ok(()) => {
            send_event(&tx, FontEvent::Downloaded { id });
        }
        Err(message) => {
            if let Err(error) = provider.record_failure(&id, message.clone()) {
                eprintln!("记录字体下载失败状态失败：{error}");
            }
            send_event(&tx, FontEvent::DownloadFailed { id, message });
        }
    }
}

fn fetch_and_install_builtin(
    provider: &RegistryFontProvider,
    spec: &BuiltinFontSpec,
    tx: &Sender<FontEvent>,
) -> Result<(), String> {
    let transport = FontTransport::new()?;
    let mut urls = vec![spec.download_url.clone()];
    urls.extend(spec.mirrors.iter().cloned());
    let mut font_bytes = None;
    let mut last_error = String::new();
    for url in urls {
        match transport.fetch(&url) {
            Ok(bytes) => {
                font_bytes = Some(bytes);
                break;
            }
            Err(error) => last_error = format!("{url}：{error}"),
        }
    }
    let font_bytes = font_bytes.ok_or_else(|| {
        if last_error.is_empty() {
            "字体下载地址为空".to_string()
        } else {
            last_error
        }
    })?;
    send_event(
        tx,
        FontEvent::Progress {
            id: spec.logical_id.clone(),
            done: font_bytes.len() as u64,
            total: spec.size_bytes,
        },
    );
    let license_text = transport
        .fetch(&spec.license_url)
        .map_err(|error| format!("许可证下载失败：{error}"))?;
    let license_text = String::from_utf8_lossy(&license_text).into_owned();
    provider.install_builtin(&spec.logical_id, font_bytes, license_text)
}

fn import_font_worker(provider: Arc<RegistryFontProvider>, tx: Sender<FontEvent>) {
    let path = match pick_font_file() {
        Ok(Some(path)) => path,
        Ok(None) => return,
        Err(error) => {
            send_event(
                &tx,
                FontEvent::Failed {
                    message: format!("导入字体失败：{error}"),
                },
            );
            return;
        }
    };
    match import_font_path(&provider, &path) {
        Ok(logical_id) => {
            send_event(&tx, FontEvent::Imported { id: logical_id });
        }
        Err(error) => {
            send_event(
                &tx,
                FontEvent::Failed {
                    message: format!("导入字体失败：{error}"),
                },
            );
        }
    }
}

fn import_font_path(provider: &RegistryFontProvider, path: &Path) -> Result<String, String> {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| "无效的字体文件名".to_string())?;
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .unwrap_or_default();
    if ext != "ttf" && ext != "otf" {
        return Err("仅支持 .ttf / .otf 字体文件".into());
    }
    let metadata = fs::metadata(path).map_err(|error| format!("读取字体文件信息失败：{error}"))?;
    if metadata.len() > MAX_IMPORT_FONT_BYTES {
        return Err("字体文件超过 50 MB 上限".into());
    }
    let bytes = fs::read(path).map_err(|error| format!("读取字体文件失败：{error}"))?;
    provider
        .import_font(filename, &bytes)
        .map(|imported| imported.logical_id)
}
#[cfg(test)]
mod live_network_tests {
    use super::*;
    use std::sync::mpsc;

    /// 真实联网核验（Phase 6）：通过生产 `NetHttpFetcher` 抓取思源宋体与许可证 → SHA-256/大小
    /// 校验 → 原子安装；默认忽略，避免 CI/离线环境外网波动，可按需手动运行。
    #[test]
    #[ignore = "live network: downloads official Source Han Serif (~11 MiB) + OFL license"]
    fn live_download_builtin_font_through_net_transport() {
        let dir = std::env::temp_dir().join(format!("xy-p015-font-live-{}", std::process::id()));
        let provider = Arc::new(RegistryFontProvider::open(dir.clone()));
        let spec = provider
            .builtin_spec("builtin:source-han-serif-cn")
            .expect("official spec");
        let (tx, _rx) = mpsc::channel();
        fetch_and_install_builtin(&provider, &spec, &tx).expect("live font download and install");
        let entry = provider
            .catalog()
            .into_iter()
            .find(|entry| entry.logical_id == spec.logical_id)
            .expect("font catalog entry");
        assert_eq!(entry.status, FontStatus::Ready);
        assert_eq!(entry.size_bytes, spec.size_bytes);
        provider.set_active(&spec.logical_id).expect("set active");
        assert!(provider.system_default_ready());
        std::fs::remove_dir_all(&dir).ok();
    }
}
