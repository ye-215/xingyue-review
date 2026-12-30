//! 本地字体文件选择器（XY-PLAN-015 Phase 6）。
//!
//! 桌面端调用系统文件选择器（Windows PowerShell / macOS osascript / Linux zenity|kdialog），
//! 只返回路径；扩展名、大小与内容校验由 platform `FontManager::import_font` 统一完成。

use std::path::PathBuf;
use std::process::Command;

pub fn pick_font_file() -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "windows")]
    {
        windows_pick()
    }
    #[cfg(target_os = "macos")]
    {
        macos_pick()
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        linux_pick()
    }
    #[cfg(target_os = "android")]
    {
        Err("Android 文件选择器（SAF）尚未接入，请在桌面端导入字体".into())
    }
}

#[cfg(target_os = "windows")]
fn windows_pick() -> Result<Option<PathBuf>, String> {
    let script = "Add-Type -AssemblyName System.Windows.Forms; \
$d = New-Object System.Windows.Forms.OpenFileDialog; \
$d.Title = '选择字体文件'; \
$d.Filter = '字体文件 (*.ttf;*.otf)|*.ttf;*.otf'; \
if ($d.ShowDialog() -eq 'OK') { \
  [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
  Write-Output $d.FileName \
}";
    let output = crate::files_dialogs::windows_command("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .output()
        .map_err(|error| format!("无法打开系统文件选择器：{error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    })
}

#[cfg(target_os = "macos")]
fn macos_pick() -> Result<Option<PathBuf>, String> {
    let output = Command::new("osascript")
        .args([
            "-e",
            "POSIX path of (choose file with prompt \"选择字体文件\" of type {\"public.truetype-font\", \"public.opentype-font\"})",
        ])
        .output()
        .map_err(|error| format!("无法打开系统文件选择器：{error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("User canceled") || stderr.contains("-128") {
            return Ok(None);
        }
        return Err(stderr.trim().to_string());
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    })
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn linux_pick() -> Result<Option<PathBuf>, String> {
    if let Ok(output) = Command::new("zenity")
        .args([
            "--file-selection",
            "--title=选择字体文件",
            "--file-filter=字体文件 (*.ttf *.otf) | *.ttf *.otf",
        ])
        .output()
    {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if path.is_empty() {
                None
            } else {
                Some(PathBuf::from(path))
            });
        }
        if output.status.code() == Some(1) {
            return Ok(None);
        }
    }
    if let Ok(output) = Command::new("kdialog")
        .args([
            "--title",
            "选择字体文件",
            "--getopenfilename",
            ".",
            "*.ttf *.otf|字体文件",
        ])
        .output()
    {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if path.is_empty() {
                None
            } else {
                Some(PathBuf::from(path))
            });
        }
        if output.status.code() == Some(1) {
            return Ok(None);
        }
    }
    Err("当前桌面环境未提供 zenity/kdialog 文件选择器，无法打开字体选择窗口".into())
}
