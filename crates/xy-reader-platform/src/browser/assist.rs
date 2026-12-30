//! 可选浏览器验证组件（XY-PLAN-023 Wave 5D）：默认不安装、不启动；仅用户安装并开启后按需启动 sidecar，
//! 通过 stdin/stdout JSON 协作，超时/取消立即终止子进程。组件本体不在主进程内加载 WebView2。

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{
    degraded_browser_solver, BrowserError, BrowserSolveRequest, BrowserSolveResponse, BrowserSolver,
};
use xy_reader_model::SourceCancel;

const COMPONENT_DIR: &str = "browser-assist";
const MAX_COMPONENT_BYTES: u64 = 50 * 1024 * 1024;
const LOADER_NAME: &str = "WebView2Loader.dll";
const MAX_LOADER_BYTES: u64 = 16 * 1024 * 1024;
const MAX_STDOUT_BYTES: usize = 2 * 1024 * 1024;
const MAX_TIMEOUT_MS: u64 = 30_000;

/// 组件状态快照（供维护页展示，不触发任何浏览器启动）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserAssistComponentStatus {
    pub installed: bool,
    pub binary: PathBuf,
    pub runtime_available: bool,
}

#[derive(Debug, Clone, Serialize)]
struct SidecarInput<'a> {
    url: &'a str,
    wait_ms: u64,
}

#[derive(Debug, Deserialize)]
struct SidecarOutput {
    final_url: String,
    body: String,
    #[serde(default)]
    cookies: Vec<(String, String)>,
    #[serde(default)]
    user_agent: String,
}

pub fn component_binary(app_data_dir: &Path) -> PathBuf {
    let name = if cfg!(windows) {
        "browser-assist.exe"
    } else {
        "browser-assist"
    };
    app_data_dir.join(COMPONENT_DIR).join(name)
}

/// Windows 检查 WebView2 Runtime 常见安装目录；非 Windows 无 WebView2（Android WebView 归后续壳）。
pub fn webview2_runtime_available() -> bool {
    #[cfg(windows)]
    {
        let mut roots = Vec::new();
        for key in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Ok(root) = std::env::var(key) {
                roots.push(
                    PathBuf::from(root)
                        .join("Microsoft")
                        .join("EdgeWebView")
                        .join("Application"),
                );
            }
        }
        roots.iter().any(|dir| dir.is_dir())
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn component_status(app_data_dir: &Path) -> BrowserAssistComponentStatus {
    let binary = component_binary(app_data_dir);
    let loader_ok = binary
        .parent()
        .is_some_and(|d| d.join(LOADER_NAME).is_file());
    BrowserAssistComponentStatus {
        installed: binary.is_file() && (!cfg!(windows) || loader_ok),
        binary,
        runtime_available: webview2_runtime_available(),
    }
}

/// 从用户选择的本地组件文件安装到应用私有目录（原子替换，≤50 MiB）；不下载、不执行。
pub fn install_component(app_data_dir: &Path, source: &Path) -> Result<PathBuf, BrowserError> {
    let meta = std::fs::metadata(source)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_missing".into()))?;
    if !meta.is_file() {
        return Err(BrowserError::Unsupported(
            "browser_assist_component_not_file".into(),
        ));
    }
    if meta.len() == 0 || meta.len() > MAX_COMPONENT_BYTES {
        return Err(BrowserError::Unsupported(
            "browser_assist_component_size_invalid".into(),
        ));
    }
    let dest = component_binary(app_data_dir);
    let parent = dest
        .parent()
        .ok_or_else(|| BrowserError::Unsupported("browser_assist_path_invalid".into()))?;
    std::fs::create_dir_all(parent)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_install_failed".into()))?;
    let tmp = parent.join("browser-assist.tmp");
    std::fs::copy(source, &tmp)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_install_failed".into()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
    std::fs::rename(&tmp, &dest)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_install_failed".into()))?;
    copy_loader_if_present(source, parent)?;
    Ok(dest)
}

/// 从官方分发的 zip 组件包安装（`browser-assist.exe` + `WebView2Loader.dll`）。
/// 允许用户直接选择 `xingyue-browser-assist-windows.zip`，避免 Windows 资源管理器临时解压目录缺 DLL。
pub fn install_component_bundle(
    app_data_dir: &Path,
    source: &Path,
) -> Result<PathBuf, BrowserError> {
    let is_zip = source
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"));
    if !is_zip {
        return install_component(app_data_dir, source);
    }
    let meta = std::fs::metadata(source)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_missing".into()))?;
    if meta.len() == 0 || meta.len() > MAX_COMPONENT_BYTES {
        return Err(BrowserError::Unsupported(
            "browser_assist_component_size_invalid".into(),
        ));
    }
    let file = std::fs::File::open(source)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_missing".into()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|_| BrowserError::Unsupported("browser_assist_zip_invalid".into()))?;
    let dest = component_binary(app_data_dir);
    let parent = dest
        .parent()
        .ok_or_else(|| BrowserError::Unsupported("browser_assist_path_invalid".into()))?;
    std::fs::create_dir_all(parent)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_install_failed".into()))?;
    let exe_tmp = parent.join("browser-assist.tmp");
    let dll_tmp = parent.join("WebView2Loader.dll.tmp");
    let mut got_exe = false;
    let mut got_dll = false;
    for idx in 0..archive.len() {
        let mut entry = archive
            .by_index(idx)
            .map_err(|_| BrowserError::Unsupported("browser_assist_zip_invalid".into()))?;
        if !entry.is_file() {
            continue;
        }
        let name = entry
            .name()
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let (target, limit, flag) = if name == "browser-assist.exe" {
            (&exe_tmp, MAX_COMPONENT_BYTES, &mut got_exe)
        } else if name == "webview2loader.dll" {
            (&dll_tmp, MAX_LOADER_BYTES, &mut got_dll)
        } else {
            continue;
        };
        if entry.size() == 0 || entry.size() > limit {
            return Err(BrowserError::Unsupported(
                "browser_assist_component_size_invalid".into(),
            ));
        }
        let mut out = std::fs::File::create(target).map_err(|_| {
            BrowserError::Unsupported("browser_assist_component_install_failed".into())
        })?;
        std::io::copy(&mut entry, &mut out).map_err(|_| {
            BrowserError::Unsupported("browser_assist_component_install_failed".into())
        })?;
        *flag = true;
    }
    if !got_exe {
        let _ = std::fs::remove_file(&exe_tmp);
        let _ = std::fs::remove_file(&dll_tmp);
        return Err(BrowserError::Unsupported(
            "browser_assist_component_missing".into(),
        ));
    }
    if !got_dll {
        let _ = std::fs::remove_file(&exe_tmp);
        return Err(BrowserError::Unsupported(
            "browser_assist_loader_missing".into(),
        ));
    }
    std::fs::rename(&exe_tmp, &dest)
        .map_err(|_| BrowserError::Unsupported("browser_assist_component_install_failed".into()))?;
    std::fs::rename(&dll_tmp, parent.join(LOADER_NAME))
        .map_err(|_| BrowserError::Unsupported("browser_assist_loader_install_failed".into()))?;
    Ok(dest)
}

fn copy_loader_if_present(source: &Path, dest_dir: &Path) -> Result<(), BrowserError> {
    let Some(src_dir) = source.parent() else {
        return Ok(());
    };
    let loader = src_dir.join(LOADER_NAME);
    if !loader.is_file() {
        if cfg!(windows) {
            return Err(BrowserError::Unsupported(
                "browser_assist_loader_missing".into(),
            ));
        }
        return Ok(());
    }
    let size = std::fs::metadata(&loader).map(|m| m.len()).unwrap_or(0);
    if size == 0 || size > MAX_LOADER_BYTES {
        return Err(BrowserError::Unsupported(
            "browser_assist_loader_size_invalid".into(),
        ));
    }
    std::fs::copy(&loader, dest_dir.join(LOADER_NAME))
        .map_err(|_| BrowserError::Unsupported("browser_assist_loader_install_failed".into()))?;
    Ok(())
}

/// 卸载组件：删除应用私有组件目录；不触碰用户书源/设置与系统 WebView2。
pub fn uninstall_component(app_data_dir: &Path) -> Result<(), BrowserError> {
    let dir = app_data_dir.join(COMPONENT_DIR);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|_| {
            BrowserError::Unsupported("browser_assist_component_uninstall_failed".into())
        })?;
    }
    Ok(())
}

/// 通过独立 sidecar 求解挑战；每次请求启动新进程，成功/失败/取消/超时都终止并回收进程。
pub struct SidecarBrowserSolver {
    binary: PathBuf,
}

impl SidecarBrowserSolver {
    pub fn new(binary: PathBuf) -> Self {
        Self { binary }
    }
}

impl BrowserSolver for SidecarBrowserSolver {
    fn solve(
        &self,
        request: &BrowserSolveRequest,
        cancel: &SourceCancel,
    ) -> Result<BrowserSolveResponse, BrowserError> {
        if cancel.is_cancelled() {
            return Err(BrowserError::Cancelled);
        }
        if !(request.url.starts_with("http://") || request.url.starts_with("https://")) {
            return Err(BrowserError::Unsupported(
                "browser_assist_unsupported_scheme".into(),
            ));
        }
        if !self.binary.is_file() {
            return Err(BrowserError::Unsupported(
                "browser_assist_not_installed".into(),
            ));
        }
        let mut child = Command::new(&self.binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| BrowserError::Unsupported("browser_assist_start_failed".into()))?;
        let payload = serde_json::to_vec(&SidecarInput {
            url: &request.url,
            wait_ms: request.wait_ms.min(MAX_TIMEOUT_MS),
        })
        .map_err(|_| BrowserError::Unsupported("browser_assist_request_encode_failed".into()))?;
        if let Some(mut stdin) = child.stdin.take() {
            if stdin.write_all(&payload).is_err() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(BrowserError::Unsupported(
                    "browser_assist_start_failed".into(),
                ));
            }
        }
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(BrowserError::Unsupported(
                "browser_assist_start_failed".into(),
            ));
        };
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = stdout
                .by_ref()
                .take(MAX_STDOUT_BYTES as u64 + 1)
                .read_to_end(&mut buf);
            let _ = tx.send(buf);
        });
        let timeout = Duration::from_millis(
            request
                .wait_ms
                .min(MAX_TIMEOUT_MS)
                .saturating_add(10_000)
                .max(2_000),
        );
        let deadline = Instant::now() + timeout;
        let bytes = loop {
            if cancel.is_cancelled() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(BrowserError::Cancelled);
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(BrowserError::Timeout);
            }
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok(bytes) => break bytes,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break Vec::new(),
            }
        };
        let status = child.wait();
        if !status.map(|s| s.success()).unwrap_or(false) {
            return Err(BrowserError::Failed("browser_assist_exit_failed".into()));
        }
        if bytes.is_empty() || bytes.len() > MAX_STDOUT_BYTES {
            return Err(BrowserError::Failed("browser_assist_output_invalid".into()));
        }
        let output: SidecarOutput = serde_json::from_slice(&bytes)
            .map_err(|_| BrowserError::Failed("browser_assist_output_invalid".into()))?;
        Ok(BrowserSolveResponse {
            final_url: output.final_url,
            body: output.body,
            cookies: output.cookies,
            user_agent: output.user_agent,
        })
    }
}

/// 仅当组件已安装且（Windows）运行时可用时返回 sidecar solver；否则保持降级占位。
pub fn component_browser_solver(app_data_dir: &Path) -> std::sync::Arc<dyn BrowserSolver> {
    let binary = component_binary(app_data_dir);
    if binary.is_file() && (!cfg!(windows) || webview2_runtime_available()) {
        std::sync::Arc::new(SidecarBrowserSolver::new(binary))
    } else {
        degraded_browser_solver()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xy-browser-assist-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn install_status_uninstall_lifecycle_and_size_validation() {
        let root = temp_dir("life");
        let source = root.join("src.bin");
        std::fs::write(&source, b"mock-component").unwrap();
        std::fs::write(root.join(LOADER_NAME), b"mock-loader").unwrap();
        assert!(!component_status(&root).installed);
        let installed = install_component(&root, &source).unwrap();
        assert!(installed.is_file());
        assert!(installed.parent().unwrap().join(LOADER_NAME).is_file());
        assert!(component_status(&root).installed);
        uninstall_component(&root).unwrap();
        assert!(!component_status(&root).installed);
        let empty = root.join("empty.bin");
        std::fs::write(&empty, b"").unwrap();
        assert!(install_component(&root, &empty).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    fn write_mock_script(root: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = root.join("mock-browser-assist");
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn sidecar_solver_parses_json_and_honours_cancel() {
        let root = temp_dir("solver");
        let ok = write_mock_script(
            &root,
            r#"read line; printf '%s' '{"final_url":"https://e.test/final","body":"clearance ok","cookies":[["cf_clearance","abc"]]}'"#,
        );
        let solver = SidecarBrowserSolver::new(ok);
        let resp = solver
            .solve(
                &BrowserSolveRequest {
                    url: "https://e.test/challenge".into(),
                    wait_ms: 100,
                },
                &SourceCancel::new(),
            )
            .unwrap();
        assert_eq!(resp.final_url, "https://e.test/final");
        assert_eq!(resp.body, "clearance ok");
        assert_eq!(resp.cookies, vec![("cf_clearance".into(), "abc".into())]);

        let slow = write_mock_script(&root, "sleep 5; echo '{}'");
        let cancel = SourceCancel::new();
        let cancel_clone = cancel.clone();
        let solver = SidecarBrowserSolver::new(slow);
        let handle = thread::spawn(move || {
            solver.solve(
                &BrowserSolveRequest {
                    url: "https://e.test/slow".into(),
                    wait_ms: 0,
                },
                &cancel_clone,
            )
        });
        thread::sleep(Duration::from_millis(150));
        cancel.cancel();
        assert_eq!(handle.join().unwrap().unwrap_err(), BrowserError::Cancelled);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_component_and_non_http_scheme_are_rejected() {
        let root = temp_dir("missing");
        let solver = SidecarBrowserSolver::new(component_binary(&root));
        let err = solver
            .solve(
                &BrowserSolveRequest {
                    url: "https://e.test".into(),
                    wait_ms: 0,
                },
                &SourceCancel::new(),
            )
            .unwrap_err();
        assert!(matches!(err, BrowserError::Unsupported(_)));
        let root2 = temp_dir("scheme");
        let bin = component_binary(&root2);
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, b"x").unwrap();
        let solver = SidecarBrowserSolver::new(bin);
        let err = solver
            .solve(
                &BrowserSolveRequest {
                    url: "file:///etc/passwd".into(),
                    wait_ms: 0,
                },
                &SourceCancel::new(),
            )
            .unwrap_err();
        assert!(matches!(err, BrowserError::Unsupported(_)));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&root2);
    }
}
