//! WebView 页面执行 sidecar 适配（XY-ADR-0021）：与挑战求解共用同一组件二进制，但协议字段/错误语义独立。

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use xy_reader_model::ports::{WebPageError, WebPageRequest, WebPageResponse};
use xy_reader_model::SourceCancel;

use super::assist::{SidecarInput, SidecarOutput, MAX_STDOUT_BYTES, MAX_TIMEOUT_MS};

/// 启动 sidecar；Linux 多线程下刚写完的可执行文件可能短暂返回 ETXTBSY（ExecutableFileBusy），
/// 做有限重试，避免偶发启动失败。
fn spawn_sidecar(binary: &Path) -> Result<Child, WebPageError> {
    const MAX_ATTEMPTS: usize = 5;
    const RETRY_DELAY: Duration = Duration::from_millis(10);

    for attempt in 0..MAX_ATTEMPTS {
        let spawned = Command::new(binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        match spawned {
            Ok(child) => return Ok(child),
            Err(err)
                if attempt + 1 < MAX_ATTEMPTS
                    && err.kind() == std::io::ErrorKind::ExecutableFileBusy =>
            {
                thread::sleep(RETRY_DELAY);
            }
            Err(_) => {
                return Err(WebPageError::Unavailable(
                    "browser_assist_start_failed".into(),
                ))
            }
        }
    }
    Err(WebPageError::Unavailable(
        "browser_assist_start_failed".into(),
    ))
}

/// 页面执行单次 sidecar 调用（不持有持久进程；超时/取消立即 kill 回收）。
pub struct SidecarPageExecutor {
    binary: PathBuf,
}

impl SidecarPageExecutor {
    pub fn new(binary: PathBuf) -> Self {
        Self { binary }
    }

    pub fn execute(
        &self,
        request: &WebPageRequest,
        cancel: &SourceCancel,
    ) -> Result<WebPageResponse, WebPageError> {
        if cancel.is_cancelled() {
            return Err(WebPageError::Cancelled);
        }
        if request.url.trim().is_empty() && request.html.trim().is_empty() {
            return Err(WebPageError::Protocol("web_page_empty_input".into()));
        }
        if !request.url.trim().is_empty()
            && !(request.url.starts_with("http://") || request.url.starts_with("https://"))
        {
            return Err(WebPageError::Unsupported(
                "web_page_unsupported_scheme".into(),
            ));
        }
        if !self.binary.is_file() {
            return Err(WebPageError::Unavailable(
                "browser_assist_not_installed".into(),
            ));
        }
        let wait_ms = request.wait_ms.clamp(500, MAX_TIMEOUT_MS);
        let mut child = spawn_sidecar(&self.binary)?;
        let payload = serde_json::to_vec(&SidecarInput {
            url: &request.url,
            wait_ms,
            html: (!request.html.trim().is_empty()).then_some(request.html.as_str()),
            mode: Some("render_page"),
            script: (!request.script.trim().is_empty()).then_some(request.script.as_str()),
        })
        .map_err(|_| WebPageError::Protocol("browser_assist_request_encode_failed".into()))?;
        if let Some(mut stdin) = child.stdin.take() {
            if stdin.write_all(&payload).is_err() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(WebPageError::Protocol("browser_assist_start_failed".into()));
            }
        }
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(WebPageError::Protocol("browser_assist_start_failed".into()));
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
        let timeout = Duration::from_millis(wait_ms.saturating_add(10_000).max(2_000));
        let deadline = Instant::now() + timeout;
        let bytes = loop {
            if cancel.is_cancelled() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(WebPageError::Cancelled);
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(WebPageError::Timeout);
            }
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok(bytes) => break bytes,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break Vec::new(),
            }
        };
        let status = child.wait();
        if !status.map(|s| s.success()).unwrap_or(false) {
            return Err(WebPageError::Failed("browser_assist_exit_failed".into()));
        }
        if bytes.is_empty() {
            return Err(WebPageError::Protocol(
                "browser_assist_output_invalid".into(),
            ));
        }
        if bytes.len() > MAX_STDOUT_BYTES {
            return Err(WebPageError::TooLarge);
        }
        let output: SidecarOutput = serde_json::from_slice(&bytes)
            .map_err(|_| WebPageError::Protocol("browser_assist_output_invalid".into()))?;
        Ok(WebPageResponse {
            final_url: output.final_url,
            body: output.body,
            script_result: output.script_result,
            cookies: output.cookies,
            user_agent: output.user_agent,
        })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn script(dir: &std::path::Path, body: &str) -> PathBuf {
        let path = dir.join("mock-browser-assist");
        std::fs::write(&path, format!("#!/bin/sh\ncat >/dev/null\n{body}\n")).unwrap();
        let mut perm = std::fs::metadata(&path).unwrap().permissions();
        perm.set_mode(0o755);
        std::fs::set_permissions(&path, perm).unwrap();
        path
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xy-web-page-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn request() -> WebPageRequest {
        WebPageRequest {
            url: "http://example.test/a".into(),
            html: String::new(),
            wait_ms: 500,
            script: "document.title".into(),
        }
    }

    #[test]
    fn renders_page_and_returns_script_result() {
        let dir = temp_dir("ok");
        let binary = script(
            &dir,
            r#"printf '%s' '{"final_url":"http://example.test/final","body":"<p>ok</p>","script_result":"标题","cookies":[],"user_agent":"UA"}'"#,
        );
        let out = SidecarPageExecutor::new(binary)
            .execute(&request(), &SourceCancel::new())
            .unwrap();
        assert_eq!(out.final_url, "http://example.test/final");
        assert_eq!(out.body, "<p>ok</p>");
        assert_eq!(out.script_result.as_deref(), Some("标题"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_binary_is_unavailable() {
        let err = SidecarPageExecutor::new(PathBuf::from("/nonexistent/browser-assist"))
            .execute(&request(), &SourceCancel::new())
            .unwrap_err();
        assert!(matches!(err, WebPageError::Unavailable(_)));
    }

    #[test]
    fn invalid_output_is_protocol_error() {
        let dir = temp_dir("bad");
        let binary = script(&dir, "printf 'not-json'");
        let err = SidecarPageExecutor::new(binary)
            .execute(&request(), &SourceCancel::new())
            .unwrap_err();
        assert!(matches!(err, WebPageError::Protocol(_)), "{err:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn pre_cancel_is_cancelled() {
        let cancel = SourceCancel::new();
        cancel.cancel();
        let err = SidecarPageExecutor::new(PathBuf::from("/nonexistent"))
            .execute(&request(), &cancel)
            .unwrap_err();
        assert_eq!(err, WebPageError::Cancelled);
    }

    #[test]
    fn cancel_kills_running_sidecar() {
        let dir = temp_dir("cancel");
        let binary = script(&dir, "sleep 5");
        let cancel = SourceCancel::new();
        let c2 = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            c2.cancel();
        });
        let started = std::time::Instant::now();
        let err = SidecarPageExecutor::new(binary)
            .execute(&request(), &cancel)
            .unwrap_err();
        assert_eq!(err, WebPageError::Cancelled);
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        let _ = std::fs::remove_dir_all(dir);
    }
}
