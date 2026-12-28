//! 书源导入输入解析、文件选择与后台任务辅助（XY-PLAN-022/023 WIN-007）。
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use super::source_selection::source_id_at;
use crate::async_tasks::RequestGenerations;
use crate::composition::{pick_text_file, read_text_limited, MAX_TEXT_FILE_BYTES};
use crate::navigation::Route;
use crate::*;
use xy_reader_app::{BookSourceImportSummary, ReadingError};
use xy_reader_net::ProxyHandle;

/// 后台导入任务结果：输入错误与解析/写入错误分开，UI 线程只做安全文案投影。
pub(super) enum ImportJobOutcome {
    Success(BookSourceImportSummary),
    InputError(String),
    ImportError(ReadingError),
}

/// 解析书源导入输入：本地文件只读取文本；网络抓取走 15s/10MiB/http(s) 并注入共享代理。
pub(super) fn resolve_import_input(raw: &str) -> Result<String, String> {
    resolve_import_input_with_proxy(raw, &ProxyHandle::default())
}

fn resolve_import_input_with_proxy(raw: &str, proxy: &ProxyHandle) -> Result<String, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("请先选择文件、粘贴书源 JSON 或输入网络地址".into());
    }
    if text.starts_with("http://") || text.starts_with("https://") {
        return fetch_import_text(text, proxy);
    }
    let path_text = if let Some(rest) = text.strip_prefix("file://") {
        // 兼容 file:///C:/... 与 file:///path；解码失败时按原路径处理。
        let decoded = url::Url::parse(text)
            .ok()
            .and_then(|url| url.to_file_path().ok())
            .map(|path| path.to_string_lossy().into_owned());
        decoded.unwrap_or_else(|| rest.to_string())
    } else {
        text.to_string()
    };
    let looks_path = path_text.starts_with('/')
        || path_text.starts_with("\\\\")
        || (path_text.len() >= 3
            && path_text.as_bytes()[1] == b':'
            && path_text.as_bytes()[2] == b'\\');
    if looks_path {
        return read_text_limited(std::path::Path::new(&path_text), MAX_TEXT_FILE_BYTES);
    }
    Ok(raw.to_string())
}

fn fetch_import_text(url: &str, proxy: &ProxyHandle) -> Result<String, String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("仅支持 http(s) 网络地址".into());
    }
    let config = xy_reader_net::NetConfig {
        max_bytes: MAX_TEXT_FILE_BYTES as usize,
        default_timeout_ms: 15_000,
        ..xy_reader_net::NetConfig::default()
    };
    let client = xy_reader_net::NetClient::new_with_proxy(
        config,
        Arc::new(xy_reader_net::MemoryCookieStore::new()),
        proxy.clone(),
    )
    .map_err(|_| "初始化书源网络请求失败".to_string())?;
    let fetcher = xy_reader_net::NetHttpFetcher::new(client)
        .map_err(|_| "初始化书源网络请求失败".to_string())?;
    let mut request = xy_reader_net::NetRequest::get(url)
        .with_timeout_ms(15_000)
        .with_cookie_jar(false);
    request.max_bytes = MAX_TEXT_FILE_BYTES as usize;
    let response = fetcher
        .fetch_net(&request, &xy_reader_model::SourceCancel::new())
        .map_err(|_| "网络请求失败或超时，请检查地址与网络后重试".to_string())?;
    if !response.is_success() {
        return Err(format!("下载书源失败：HTTP {}", response.status));
    }
    if response.truncated {
        return Err("书源内容超过 10 MB 上限".into());
    }
    Ok(String::from_utf8_lossy(&response.raw_bytes).into_owned())
}

/// 把当前会话的导入忙态/状态/所选文件名投影到 `SearchUi`（不触碰持久化）。
pub(super) fn sync_source_import_ui(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let (busy, status, selected) = {
        let borrowed = state.borrow();
        (
            borrowed.source_import_busy,
            borrowed.source_import_status.clone(),
            borrowed.source_import_selected_file.clone(),
        )
    };
    let ui = window.global::<crate::SearchUi>();
    ui.set_source_import_busy(busy);
    ui.set_source_import_status(status.into());
    ui.set_source_import_selected(selected.into());
}

/// 结束或作废当前书源导入任务：递增代次后旧任务结果不再回填。
pub(super) fn cancel_source_import_state(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let mut borrowed = state.borrow_mut();
    RequestGenerations::next(&mut borrowed.generations.source_import);
    borrowed.source_import_busy = false;
    borrowed.source_import_status.clear();
    borrowed.source_import_selected_file.clear();
    drop(borrowed);
    sync_source_import_ui(state, window);
}

/// 后台执行“读取输入（文件/路径/URL）→ 解析校验 → 写入书源”，返回给 UI 线程应用。
pub(super) fn run_import_job(
    raw: String,
    task: xy_reader_app::ImportBookSources,
    now_ms: i64,
    proxy: ProxyHandle,
) -> ImportJobOutcome {
    let json = match resolve_import_input_with_proxy(&raw, &proxy) {
        Ok(text) => text,
        Err(message) => return ImportJobOutcome::InputError(message),
    };
    match task.execute(&json, now_ms) {
        Ok(summary) => ImportJobOutcome::Success(summary),
        Err(error) => ImportJobOutcome::ImportError(error),
    }
}

pub(super) fn install_pick_import_file_callback(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let state = state.clone();
    let ui_weak = window.as_weak();
    window
        .global::<crate::SearchUi>()
        .on_pick_import_file(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            // 导入页“选择文件”复用同一平台选择器回调，但路径回填本地 TXT 输入框且不打开书源弹窗。
            if state.borrow().routes.current() == Route::Import {
                spawn_pick_local_txt_file(&state, &window);
                return;
            }
            let token = {
                let mut borrowed = state.borrow_mut();
                if borrowed.source_import_busy {
                    return;
                }
                let token = RequestGenerations::next(&mut borrowed.generations.source_import);
                borrowed.source_import_busy = true;
                borrowed.source_import_status = "正在选择书源文件…".into();
                borrowed.host.sources_mut().clear_error();
                token
            };
            window.set_source_error("".into());
            sync_source_import_ui(&state, &window);
            let spawn_state = state.clone();
            let spawned = state.borrow().tasks.spawn(
                move || match pick_text_file() {
                    Ok(Some(path)) => {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "已选择文件".into());
                        match read_text_limited(&path, MAX_TEXT_FILE_BYTES) {
                            Ok(text) => Ok((name, text)),
                            Err(message) => Err(message),
                        }
                    }
                    Ok(None) => Ok((String::new(), String::new())),
                    Err(message) => Err(message),
                },
                move |result: Result<(String, String), String>,
                      state: &Rc<RefCell<AppState>>,
                      window: &ReaderSliceWindow| {
                    let (token_ok, selected) = {
                        let borrowed = state.borrow();
                        (
                            borrowed.generations.source_import == token,
                            borrowed.source_import_selected_file.clone(),
                        )
                    };
                    if !token_ok {
                        return;
                    }
                    match result {
                        Ok((name, text)) if !name.is_empty() => {
                            window.set_import_json(text.into());
                            {
                                let mut borrowed = state.borrow_mut();
                                borrowed.source_import_busy = false;
                                borrowed.source_import_status.clear();
                                borrowed.source_import_selected_file = name;
                                borrowed.host.sources_mut().clear_error();
                            }
                            window.set_source_error("".into());
                        }
                        Ok(_) => {
                            let mut borrowed = state.borrow_mut();
                            borrowed.source_import_busy = false;
                            borrowed.source_import_status.clear();
                            drop(borrowed);
                        }
                        Err(message) => {
                            let mut borrowed = state.borrow_mut();
                            borrowed.source_import_busy = false;
                            borrowed.source_import_status.clear();
                            borrowed.source_import_selected_file = selected;
                            drop(borrowed);
                            window.set_source_error(message.into());
                        }
                    }
                    sync_source_import_ui(state, window);
                },
            );
            if !spawned {
                let mut borrowed = spawn_state.borrow_mut();
                borrowed.source_import_busy = false;
                borrowed.source_import_status.clear();
                drop(borrowed);
                window.set_source_error("后台任务繁忙，请稍后重试".into());
                sync_source_import_ui(&spawn_state, &window);
            }
        });
}

/// 本地 TXT 导入页选择文件：后台执行系统对话框，完成后只回填路径输入框。
fn spawn_pick_local_txt_file(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let token = {
        let mut borrowed = state.borrow_mut();
        if borrowed.import_busy {
            return;
        }
        let token = RequestGenerations::next(&mut borrowed.generations.source_import);
        borrowed.import_busy = true;
        token
    };
    window.set_import_error("".into());
    window.global::<crate::SearchUi>().set_import_busy(true);
    let state_for_spawn = state.clone();
    let spawned = state.borrow().tasks.spawn(
        pick_text_file,
        move |result: Result<Option<std::path::PathBuf>, String>,
              state: &Rc<RefCell<AppState>>,
              window: &ReaderSliceWindow| {
            let token_ok = state.borrow().generations.source_import == token;
            if !token_ok {
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                borrowed.import_busy = false;
            }
            window.global::<crate::SearchUi>().set_import_busy(false);
            match result {
                Ok(Some(path)) => {
                    window.set_import_txt_path(path.to_string_lossy().into_owned().into());
                }
                Ok(None) => {}
                Err(message) => window.set_import_error(message.into()),
            }
        },
    );
    if !spawned {
        let mut borrowed = state_for_spawn.borrow_mut();
        borrowed.import_busy = false;
        drop(borrowed);
        window.global::<crate::SearchUi>().set_import_busy(false);
        window.set_import_error("后台任务繁忙，请稍后重试".into());
    }
}

/// XY-PLAN-023 WIN-007：后台读取并导入书源；入口只负责取原文本，代次与忙态在此维护。
pub(super) fn start_source_import(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let raw_input = window.get_import_json().to_string();
    let editing_id = {
        let borrowed = state.borrow();
        if window.get_show_source_editor() {
            source_id_at(borrowed.host.sources().items(), window.get_editing_index())
        } else {
            None
        }
    };
    let (token, task, now_ms) = {
        let mut borrowed = state.borrow_mut();
        if borrowed.source_import_busy {
            return;
        }
        let token = RequestGenerations::next(&mut borrowed.generations.source_import);
        let task = borrowed.host.sources().import_task();
        let now_ms = borrowed.host.now_ms();
        borrowed.source_import_busy = true;
        borrowed.source_import_status = "正在读取并导入书源…".into();
        (token, task, now_ms)
    };
    window.set_source_error("".into());
    sync_source_import_ui(&state, &window);
    let spawn_state = state.clone();
    let proxy = state.borrow().proxy.clone();
    let spawned = state.borrow().tasks.spawn(
        move || run_import_job(raw_input, task, now_ms, proxy),
        move |outcome: ImportJobOutcome,
              state: &Rc<RefCell<AppState>>,
              window: &ReaderSliceWindow| {
            let token_ok = {
                let borrowed = state.borrow();
                borrowed.generations.source_import == token
            };
            if !token_ok {
                return;
            }
            match outcome {
                ImportJobOutcome::Success(summary) => {
                    let summary_message = summary.message();
                    let (snapshot, reload_error) = {
                        let mut borrowed = state.borrow_mut();
                        borrowed.source_import_busy = false;
                        borrowed.source_import_status.clear();
                        borrowed.source_import_selected_file.clear();
                        let applied = borrowed.host.sources_mut().apply_import_result(Ok(summary));
                        let error = applied.err();
                        let snapshot = borrowed.host.sources().snapshot();
                        (snapshot, error)
                    };
                    window.set_import_json("".into());
                    window.set_source_import_open(false);
                    // 再导入也会更新 updated_at 并重排：按写前编辑项 id 恢复选中而不是旧下标。
                    let next_index = super::source::align_source_editor_by_id(
                        &state,
                        &window,
                        editing_id.as_deref(),
                    );
                    super::source::apply_source_snapshot(&window, &state, &snapshot);
                    if window.get_show_source_editor() {
                        if let Some(index) = next_index {
                            super::source::apply_source_select(&state, &window, index);
                        }
                    }
                    if let Some(error) = reload_error {
                        eprintln!("书源导入后刷新列表失败：{error}");
                    }
                    if snapshot.error.is_none() {
                        window.set_source_message(summary_message.into());
                    }
                    sync_source_import_ui(state, window);
                }
                ImportJobOutcome::InputError(message) => {
                    {
                        let mut borrowed = state.borrow_mut();
                        borrowed.source_import_busy = false;
                        borrowed.source_import_status.clear();
                    }
                    window.set_source_error(message.into());
                    sync_source_import_ui(state, window);
                }
                ImportJobOutcome::ImportError(error) => {
                    eprintln!("导入书源失败（技术细节）：{error}");
                    let snapshot = {
                        let mut borrowed = state.borrow_mut();
                        borrowed.source_import_busy = false;
                        borrowed.source_import_status.clear();
                        let outcome = borrowed.host.sources_mut().apply_import_result(Err(error));
                        if outcome.is_ok() {
                            eprintln!("导入书源失败但未记录错误状态");
                        }
                        borrowed.host.sources().snapshot()
                    };
                    super::source::apply_source_snapshot(&window, &state, &snapshot);
                    if snapshot.error.is_none() {
                        window.set_source_error("导入书源失败，请稍后重试".into());
                    }
                    sync_source_import_ui(state, window);
                }
            }
        },
    );
    if !spawned {
        {
            let mut borrowed = spawn_state.borrow_mut();
            borrowed.source_import_busy = false;
            borrowed.source_import_status.clear();
        }
        window.set_source_error("后台任务繁忙，请稍后重试".into());
        sync_source_import_ui(&spawn_state, &window);
    }
}
