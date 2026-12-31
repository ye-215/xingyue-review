//! 系统默认浏览器打开网页链接（仅平台层使用 `cfg(target_os)`）。

use std::process::Command;

/// 仅接受 http/https 且不含空白或控制字符的链接。
pub fn is_web_url(url: &str) -> bool {
    let trimmed = url.trim();
    (trimmed.starts_with("http://") || trimmed.starts_with("https://"))
        && !trimmed
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
}

/// 请求系统默认浏览器打开链接；只返回“是否成功发起进程”，不保证浏览器已加载页面。
pub fn open_external_url(url: &str) -> bool {
    let trimmed = url.trim();
    if !is_web_url(trimmed) {
        return false;
    }
    #[cfg(target_os = "windows")]
    let child = Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", trimmed])
        .spawn();
    #[cfg(target_os = "macos")]
    let child = Command::new("open").arg(trimmed).spawn();
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    let child = Command::new("xdg-open").arg(trimmed).spawn();
    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        all(unix, not(target_os = "macos"), not(target_os = "android"))
    )))]
    let child: std::io::Result<std::process::Child> =
        Err(std::io::Error::other("unsupported platform"));
    child.is_ok()
}
