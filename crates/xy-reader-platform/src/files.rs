//! 最小文件能力端口（XY-PLAN-022 WIN-007 / CHAIN-03 最小实现）：
//! 选择文本文件与受限读取（≤10 MiB，UTF-8/BOM、UTF-16 LE/BE BOM），不新增第三方依赖。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 书源文本文件读取上限：10 MiB。
pub const MAX_TEXT_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// 打开系统文件选择器选择书源 JSON/文本文件；取消返回 `Ok(None)`。
pub fn pick_text_file() -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "windows")]
    {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
$d = New-Object System.Windows.Forms.OpenFileDialog; \
$d.Title = '选择书源文件'; \
$d.Filter = '书源文本 (*.json;*.txt)|*.json;*.txt|所有文件 (*.*)|*.*'; \
if ($d.ShowDialog() -eq 'OK') { \
  [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
  Write-Output $d.FileName \
}";
        let output = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", script])
            .output()
            .map_err(|_| "无法打开系统文件选择器".to_string())?;
        if !output.status.success() {
            return Err("系统文件选择器不可用或已取消".into());
        }
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Ok(if path.is_empty() {
            None
        } else {
            Some(PathBuf::from(path))
        });
    }
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("osascript")
            .args([
                "-e",
                "POSIX path of (choose file with prompt \"选择书源文件\")",
            ])
            .output()
            .map_err(|_| "无法打开系统文件选择器".to_string())?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("User canceled") || stderr.contains("-128") {
                return Ok(None);
            }
            return Err("系统文件选择器不可用".into());
        }
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Ok(if path.is_empty() {
            None
        } else {
            Some(PathBuf::from(path))
        });
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        let output = Command::new("zenity")
            .args([
                "--file-selection",
                "--title=选择书源文件",
                "--file-filter=书源文本 (*.json *.txt) | *.json *.txt",
            ])
            .output()
            .map_err(|_| "当前桌面环境未提供文件选择器".to_string())?;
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
        return Err("系统文件选择器不可用".into());
    }
    #[cfg(target_os = "android")]
    {
        Err("Android 文件选择器（SAF）尚未接入，请在桌面端导入书源".into())
    }
}

/// 受限读取本地书源文本；不把本机绝对路径写入错误文案。
pub fn read_text_limited(path: &Path, max_bytes: u64) -> Result<String, String> {
    let meta = fs::metadata(path)
        .map_err(|_| "无法读取所选书源文件，请检查文件权限或文件是否存在".to_string())?;
    if !meta.is_file() {
        return Err("所选路径不是文件".into());
    }
    if meta.len() > max_bytes {
        return Err("书源文件超过 10 MB 上限".into());
    }
    let bytes = fs::read(path).map_err(|_| "无法读取所选书源文件，请检查文件权限".to_string())?;
    decode_text(&bytes)
}

/// 解码 UTF-8（可带 BOM）与 UTF-16 LE/BE BOM 文本。
pub fn decode_text(bytes: &[u8]) -> Result<String, String> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return std::str::from_utf8(&bytes[3..])
            .map(|text| text.to_string())
            .map_err(|_| "书源文件不是有效的 UTF-8/UTF-16 文本".into());
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect::<Vec<_>>();
        return Ok(String::from_utf16_lossy(&units));
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect::<Vec<_>>();
        return Ok(String::from_utf16_lossy(&units));
    }
    std::str::from_utf8(bytes)
        .map(|text| text.to_string())
        .map_err(|_| "书源文件不是有效的 UTF-8/UTF-16 文本".into())
}
