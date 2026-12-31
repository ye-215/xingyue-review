//! Windows WebView2 宿主（隐藏窗口 + 独立临时用户数据目录 + 仅在内存提取 Cookie/HTML）。

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, ExecuteScriptCompletedHandler,
    GetCookiesCompletedHandler, NavigationCompletedEventHandler,
};
use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, PeekMessageW, RegisterClassW,
    TranslateMessage, MSG, PM_REMOVE, WINDOW_EX_STYLE, WNDCLASSW, WS_POPUP,
};

use crate::protocol::{SidecarInput, SidecarOutput};

type HostResult<T> = std::result::Result<T, String>;

const HIDDEN_CLASS: PCWSTR = w!("XingYueBrowserAssistHidden");

/// 求解/渲染一次：加载 URL 或 HTML、等待页面稳定、可选执行页面脚本，提取最终 URL/HTML/Cookie/脚本结果；
/// 退出前关闭 WebView 并清理临时目录。
pub fn solve(input: &SidecarInput) -> HostResult<SidecarOutput> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = solve_inner(input);
        CoUninitialize();
        result
    }
}

unsafe fn solve_inner(input: &SidecarInput) -> HostResult<SidecarOutput> {
    let hwnd = create_hidden_window()?;
    let temp_dir = make_temp_dir();
    let result = run_webview(hwnd, input, &temp_dir);
    let _ = DestroyWindow(hwnd);
    for _ in 0..5 {
        if std::fs::remove_dir_all(&temp_dir).is_ok() || !temp_dir.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    result
}

unsafe extern "system" fn hidden_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn create_hidden_window() -> HostResult<HWND> {
    let hinstance = GetModuleHandleW(None).map_err(|_| "host_init_failed".to_string())?;
    let class = WNDCLASSW {
        lpfnWndProc: Some(hidden_wnd_proc),
        hInstance: hinstance.into(),
        lpszClassName: HIDDEN_CLASS,
        ..Default::default()
    };
    if RegisterClassW(&class) == 0 {
        return Err("host_window_failed".into());
    }
    CreateWindowExW(
        WINDOW_EX_STYLE(0),
        HIDDEN_CLASS,
        w!(""),
        WS_POPUP,
        0,
        0,
        1,
        1,
        None,
        None,
        Some(hinstance.into()),
        None,
    )
    .map_err(|_| "host_window_failed".into())
}

fn make_temp_dir() -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "xingyue-browser-assist-{}-{nanos}",
        std::process::id()
    ))
}

unsafe fn run_webview(
    hwnd: HWND,
    input: &SidecarInput,
    temp_dir: &std::path::Path,
) -> HostResult<SidecarOutput> {
    let environment = create_environment(temp_dir)?;
    let controller = create_controller(&environment, hwnd)?;
    let _ = controller.SetBounds(RECT {
        left: 0,
        top: 0,
        right: 1,
        bottom: 1,
    });
    let webview = controller
        .CoreWebView2()
        .map_err(|_| "webview_core_failed".to_string())?;
    harden_settings(&webview);

    let nav_done = Rc::new(Cell::new(false));
    let nav_failed = Rc::new(Cell::new(false));
    let done_flag = nav_done.clone();
    let fail_flag = nav_failed.clone();
    let handler = NavigationCompletedEventHandler::create(Box::new(move |_sender, args| {
        if let Some(args) = args {
            let mut ok = windows::core::BOOL(0);
            if args.IsSuccess(&mut ok).is_ok() && !ok.as_bool() {
                fail_flag.set(true);
            }
        }
        done_flag.set(true);
        Ok(())
    }));
    let mut token = 0i64;
    webview
        .add_NavigationCompleted(&handler, &mut token)
        .map_err(|_| "webview_event_failed".to_string())?;
    if input.html.trim().is_empty() {
        let pcw = CoTaskMemPWSTR::from(input.url.as_str());
        webview
            .Navigate(*pcw.as_ref().as_pcwstr())
            .map_err(|_| "navigation_start_failed".to_string())?;
    } else {
        let html = CoTaskMemPWSTR::from(input.html.as_str());
        webview
            .NavigateToString(*html.as_ref().as_pcwstr())
            .map_err(|_| "navigation_start_failed".to_string())?;
    }

    let started = Instant::now();
    let wait_ms = input.wait_ms;
    let deadline = started + Duration::from_millis(wait_ms.min(30_000));
    let mut stable_since: Option<Instant> = None;
    let mut last_len: Option<usize> = None;
    let mut last_extract: Option<Extracted> = None;
    loop {
        pump_once();
        if nav_done.get() {
            if let Some(extracted) = try_extract(&webview) {
                if last_len == Some(extracted.html.len()) {
                    stable_since.get_or_insert_with(Instant::now);
                } else {
                    stable_since = None;
                }
                last_len = Some(extracted.html.len());
                let settled =
                    stable_since.is_some_and(|t| t.elapsed() >= Duration::from_millis(1200));
                let challenge_like = looks_like_challenge(&extracted.html, &extracted.final_url);
                last_extract = Some(extracted);
                if settled && !challenge_like {
                    break;
                }
            }
        }
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let _ = webview.remove_NavigationCompleted(token);

    let extracted = last_extract.ok_or_else(|| {
        if nav_failed.get() {
            "navigation_failed".to_string()
        } else {
            "extract_timeout".to_string()
        }
    })?;
    let script_result = if input.script.trim().is_empty() {
        None
    } else {
        Some(
            eval_json_result(&webview, &input.script)
                .ok_or_else(|| "script_failed".to_string())?,
        )
    };
    let cookies = extract_cookies(&webview, &extracted.final_url);
    let user_agent = eval_json_string(&webview, "navigator.userAgent").unwrap_or_default();
    let _ = controller.Close();
    Ok(SidecarOutput {
        final_url: extracted.final_url,
        body: extracted.html,
        cookies,
        user_agent,
        script_result,
    })
}

/// 常见挑战/验证标记（小写）；命中时坚持等到 wait_ms 截止，避免页面尚未跳转就提前返回。
fn looks_like_challenge(html: &str, url: &str) -> bool {
    const MARKERS: &[&str] = &[
        "just a moment",
        "checking your browser",
        "cf-challenge",
        "cf_chl",
        "challenge-platform",
        "captcha",
        "verify you are human",
        "attention required",
        "ddos-guard",
    ];
    let url_lower = url.to_ascii_lowercase();
    if url_lower.contains("challenge") || url_lower.contains("captcha") {
        return true;
    }
    let prefix: String = html.chars().take(32768).collect();
    let sample = prefix.to_ascii_lowercase();
    MARKERS.iter().any(|marker| sample.contains(marker))
}

struct Extracted {
    final_url: String,
    html: String,
}

unsafe fn create_environment(temp_dir: &std::path::Path) -> HostResult<ICoreWebView2Environment> {
    let (tx, rx) = std::sync::mpsc::channel();
    let data_path = temp_dir.to_string_lossy().into_owned();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| {
            let data = CoTaskMemPWSTR::from(data_path.as_str());
            unsafe {
                CreateCoreWebView2EnvironmentWithOptions(
                    PCWSTR::null(),
                    *data.as_ref().as_pcwstr(),
                    None,
                    &handler,
                )
            }
            .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, environment| {
            error_code?;
            let _ =
                tx.send(environment.ok_or_else(|| {
                    windows::core::Error::from(windows::Win32::Foundation::E_POINTER)
                }));
            Ok(())
        }),
    )
    .map_err(|_| "webview2_runtime_unavailable".to_string())?;
    rx.recv()
        .map_err(|_| "webview2_runtime_unavailable".to_string())?
        .map_err(|_| "webview2_runtime_unavailable".to_string())
}

unsafe fn create_controller(
    environment: &ICoreWebView2Environment,
    hwnd: HWND,
) -> HostResult<ICoreWebView2Controller> {
    let (tx, rx) = std::sync::mpsc::channel();
    let environment = environment.clone();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            environment
                .CreateCoreWebView2Controller(hwnd, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, controller| {
            error_code?;
            let _ =
                tx.send(controller.ok_or_else(|| {
                    windows::core::Error::from(windows::Win32::Foundation::E_POINTER)
                }));
            Ok(())
        }),
    )
    .map_err(|_| "webview2_controller_failed".to_string())?;
    rx.recv()
        .map_err(|_| "webview2_controller_failed".to_string())?
        .map_err(|_| "webview2_controller_failed".to_string())
}

unsafe fn harden_settings(webview: &ICoreWebView2) {
    if let Ok(settings) = webview.Settings() {
        let _ = settings.SetAreDefaultContextMenusEnabled(false);
        let _ = settings.SetAreDevToolsEnabled(false);
        let _ = settings.SetIsStatusBarEnabled(false);
        let _ = settings.SetIsZoomControlEnabled(false);
    }
}

fn pump_once() {
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            let _ = DispatchMessageW(&msg);
        }
    }
}

/// 用 ExecuteScript 读取 location.href 与 document.documentElement.outerHTML；页面未就绪返回 None。
unsafe fn try_extract(webview: &ICoreWebView2) -> Option<Extracted> {
    let href = eval_json_string(webview, "location.href")?;
    if href.is_empty() {
        return None;
    }
    let ready = eval_json_string(webview, "document.readyState")?;
    if ready != "complete" && ready != "interactive" {
        return None;
    }
    let html = eval_json_string(webview, "document.documentElement.outerHTML")?;
    if html.is_empty() {
        return None;
    }
    Some(Extracted {
        final_url: href,
        html,
    })
}

unsafe fn eval_json_string(webview: &ICoreWebView2, js: &str) -> Option<String> {
    let webview = webview.clone();
    let script_text = js.to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    ExecuteScriptCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| {
            let script = CoTaskMemPWSTR::from(script_text.as_str());
            unsafe { webview.ExecuteScript(*script.as_ref().as_pcwstr(), &handler) }
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, text| {
            error_code?;
            let _ = tx.send(serde_json::from_str::<String>(&text).ok());
            Ok(())
        }),
    )
    .ok()?;
    rx.recv().ok().flatten()
}

/// 执行页面脚本并把返回 JSON 值统一转成字符串（字符串去引号，其余用 JSON 文本）。
unsafe fn eval_json_result(webview: &ICoreWebView2, js: &str) -> Option<String> {
    let webview = webview.clone();
    let script_text = js.to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    ExecuteScriptCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| {
            let script = CoTaskMemPWSTR::from(script_text.as_str());
            unsafe { webview.ExecuteScript(*script.as_ref().as_pcwstr(), &handler) }
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, text| {
            error_code?;
            let _ = tx.send(Some(text));
            Ok(())
        }),
    )
    .ok()?;
    let raw = rx.recv().ok().flatten()?;
    match serde_json::from_str::<serde_json::Value>(&raw) {
        Ok(serde_json::Value::String(s)) => Some(s),
        Ok(serde_json::Value::Null) => Some(String::new()),
        Ok(other) => Some(other.to_string()),
        Err(_) => Some(raw),
    }
}

unsafe fn extract_cookies(webview: &ICoreWebView2, final_url: &str) -> Vec<(String, String)> {
    let Ok(v2) = webview.cast::<ICoreWebView2_2>() else {
        return Vec::new();
    };
    let Ok(manager) = v2.CookieManager() else {
        return Vec::new();
    };
    let uri = CoTaskMemPWSTR::from(final_url);
    let (tx, rx) = std::sync::mpsc::channel();
    let callback = GetCookiesCompletedHandler::create(Box::new(move |error_code, list| {
        let mut out = Vec::new();
        if error_code.is_ok() {
            if let Some(list) = list {
                let mut count = 0u32;
                if list.Count(&mut count).is_ok() {
                    for i in 0..count {
                        if let Ok(cookie) = list.GetValueAtIndex(i) {
                            let (mut name, mut value) =
                                (windows::core::PWSTR::null(), windows::core::PWSTR::null());
                            let name_ok = cookie.Name(&mut name).is_ok();
                            let value_ok = cookie.Value(&mut value).is_ok();
                            if name_ok && value_ok {
                                out.push((
                                    CoTaskMemPWSTR::from(name).to_string(),
                                    CoTaskMemPWSTR::from(value).to_string(),
                                ));
                            }
                        }
                    }
                }
            }
        }
        let _ = tx.send(out);
        Ok(())
    }));
    if manager
        .GetCookies(*uri.as_ref().as_pcwstr(), &callback)
        .is_err()
    {
        return Vec::new();
    }
    wait_pump_rx(&rx, Duration::from_secs(3)).unwrap_or_default()
}

fn wait_pump_rx<T>(rx: &std::sync::mpsc::Receiver<T>, timeout: Duration) -> Option<T> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Ok(value) = rx.try_recv() {
            return Some(value);
        }
        pump_once();
        if Instant::now() >= deadline {
            return rx.try_recv().ok();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
