//! 平台原生文件/保存/目录对话框（XY-PLAN-023 CHAIN-03）：仅在平台层使用 `cfg(target_os)`。

use std::path::PathBuf;
use std::process::Command;

use crate::files::{FileDialogOptions, FileToolError};

/// Windows GUI 子系统启动 PowerShell 对话框时必须显式隐藏控制台窗口，避免弹出 powershell.exe 黑色窗口。
#[cfg(target_os = "windows")]
pub(crate) fn windows_command(program: &str) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(program);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(target_os = "windows")]
fn escape_ps(value: &str) -> String {
    value.replace('\'', "''")
}

#[cfg(target_os = "windows")]
fn ps_filter(filters: &[crate::files::FileDialogFilter]) -> String {
    filters
        .iter()
        .map(|filter| {
            let patterns = filter
                .extensions
                .iter()
                .filter(|ext| !ext.trim().is_empty())
                .map(|ext| format!("*.{}", ext.trim().trim_start_matches('.')))
                .collect::<Vec<_>>()
                .join(";");
            format!("{} ({})|{}", filter.name, patterns, patterns)
        })
        .collect::<Vec<_>>()
        .join("|")
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn normalize_command_error_stdout(stdout: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stdout)
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

#[cfg(target_os = "windows")]
pub(crate) fn pick_files(
    options: &FileDialogOptions,
    multiple: bool,
) -> Result<Option<Vec<PathBuf>>, FileToolError> {
    let title = escape_ps(&options.title);
    let filter = escape_ps(&ps_filter(&options.filters));
    let initial = options
        .start_dir
        .as_ref()
        .map(|p| {
            format!(
                "$d.InitialDirectory = '{}'; ",
                escape_ps(&p.to_string_lossy())
            )
        })
        .unwrap_or_default();
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{title}'; $d.Filter = '{filter}'; $d.Multiselect = ${multiple}; {initial}\
         if ($d.ShowDialog() -eq 'OK') {{ $d.FileNames | ForEach-Object {{ Write-Output $_ }} }}"
    );
    let output = windows_command("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .output()
        .map_err(|_| FileToolError::Unavailable)?;
    if !output.status.success() {
        return Err(FileToolError::Unavailable);
    }
    let paths = normalize_command_error_stdout(&output.stdout)
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    Ok(if paths.is_empty() { None } else { Some(paths) })
}

#[cfg(target_os = "windows")]
pub(crate) fn pick_save_path(
    options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    let title = escape_ps(&options.title);
    let filter = escape_ps(&ps_filter(&options.filters));
    let initial = options
        .start_dir
        .as_ref()
        .map(|p| {
            format!(
                "$d.InitialDirectory = '{}'; ",
                escape_ps(&p.to_string_lossy())
            )
        })
        .unwrap_or_default();
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         $d = New-Object System.Windows.Forms.SaveFileDialog; \
         $d.Title = '{title}'; $d.Filter = '{filter}'; $d.OverwritePrompt = $true; {initial}\
         if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.FileName }}"
    );
    let output = windows_command("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .output()
        .map_err(|_| FileToolError::Unavailable)?;
    if !output.status.success() {
        return Err(FileToolError::Unavailable);
    }
    Ok(normalize_command_error_stdout(&output.stdout)
        .into_iter()
        .next()
        .map(PathBuf::from))
}

#[cfg(target_os = "windows")]
pub(crate) fn pick_directory(
    options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    let title = escape_ps(&options.title);
    let initial = options
        .start_dir
        .as_ref()
        .map(|p| format!("$d.SelectedPath = '{}'; ", escape_ps(&p.to_string_lossy())))
        .unwrap_or_default();
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.Description = '{title}'; {initial}\
         if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.SelectedPath }}"
    );
    let output = windows_command("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .output()
        .map_err(|_| FileToolError::Unavailable)?;
    if !output.status.success() {
        return Err(FileToolError::Unavailable);
    }
    Ok(normalize_command_error_stdout(&output.stdout)
        .into_iter()
        .next()
        .map(PathBuf::from))
}

#[cfg(target_os = "macos")]
pub(crate) fn pick_files(
    options: &FileDialogOptions,
    multiple: bool,
) -> Result<Option<Vec<PathBuf>>, FileToolError> {
    let title = escape_osascript(&options.title);
    let script = if multiple {
        format!(
            "POSIX path of (choose file with prompt \"{title}\" with multiple selections allowed)"
        )
    } else {
        format!("POSIX path of (choose file with prompt \"{title}\")")
    };
    let output = Command::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|_| FileToolError::Unavailable)?;
    if !output.status.success() {
        return cancelled_or_unavailable(&output);
    }
    Ok(Some(
        normalize_command_error_stdout(&output.stdout)
            .into_iter()
            .map(PathBuf::from)
            .collect(),
    ))
}

#[cfg(target_os = "macos")]
fn escape_osascript(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(target_os = "macos")]
fn cancelled_or_unavailable<T>(output: &std::process::Output) -> Result<Option<T>, FileToolError> {
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.contains("User canceled") || stderr.contains("-128") {
        Ok(None)
    } else {
        Err(FileToolError::Unavailable)
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn pick_save_path(
    options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    let title = escape_osascript(&options.title);
    let script = format!("POSIX path of (choose file name with prompt \"{title}\")");
    let output = Command::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|_| FileToolError::Unavailable)?;
    if !output.status.success() {
        return cancelled_or_unavailable(&output);
    }
    Ok(normalize_command_error_stdout(&output.stdout)
        .into_iter()
        .next()
        .map(PathBuf::from))
}

#[cfg(target_os = "macos")]
pub(crate) fn pick_directory(
    options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    let title = escape_osascript(&options.title);
    let script = format!("POSIX path of (choose folder with prompt \"{title}\")");
    let output = Command::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|_| FileToolError::Unavailable)?;
    if !output.status.success() {
        return cancelled_or_unavailable(&output);
    }
    Ok(normalize_command_error_stdout(&output.stdout)
        .into_iter()
        .next()
        .map(PathBuf::from))
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn zenity_filter(filters: &[crate::files::FileDialogFilter]) -> Vec<String> {
    filters
        .iter()
        .filter(|filter| !filter.extensions.is_empty())
        .map(|filter| {
            let patterns = filter
                .extensions
                .iter()
                .map(|ext| format!("*.{}", ext.trim().trim_start_matches('.')))
                .collect::<Vec<_>>()
                .join(" ");
            format!("--file-filter={} | {}", filter.name, patterns)
        })
        .collect()
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn run_dialog(program: &str, args: &[String]) -> Result<Option<Vec<PathBuf>>, FileToolError> {
    let output = match Command::new(program).args(args).output() {
        Ok(output) => output,
        Err(_) if program == "zenity" => return run_dialog("kdialog", args),
        Err(_) => return Err(FileToolError::Unavailable),
    };
    if output.status.success() {
        let paths = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .map(PathBuf::from)
            .collect::<Vec<_>>();
        return Ok(if paths.is_empty() { None } else { Some(paths) });
    }
    if output.status.code() == Some(1) {
        return Ok(None);
    }
    Err(FileToolError::Unavailable)
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
pub(crate) fn pick_files(
    options: &FileDialogOptions,
    multiple: bool,
) -> Result<Option<Vec<PathBuf>>, FileToolError> {
    let mut args = vec![
        "--file-selection".to_string(),
        format!("--title={}", options.title),
    ];
    if multiple {
        args.push("--multiple".into());
        args.push("--separator=\n".into());
    }
    if let Some(start) = &options.start_dir {
        args.push(format!("--filename={}/", start.to_string_lossy()));
    }
    args.extend(zenity_filter(&options.filters));
    run_dialog("zenity", &args)
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
pub(crate) fn pick_save_path(
    options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    let mut args = vec![
        "--file-selection".to_string(),
        "--save".to_string(),
        "--confirm-overwrite".to_string(),
        format!("--title={}", options.title),
    ];
    if let Some(start) = &options.start_dir {
        args.push(format!("--filename={}/", start.to_string_lossy()));
    }
    args.extend(zenity_filter(&options.filters));
    Ok(run_dialog("zenity", &args)?.and_then(|mut paths| paths.drain(..).next()))
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
pub(crate) fn pick_directory(
    options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    let args = vec![
        "--file-selection".to_string(),
        "--directory".to_string(),
        format!("--title={}", options.title),
    ];
    Ok(run_dialog("zenity", &args)?.and_then(|mut paths| paths.drain(..).next()))
}

#[cfg(target_os = "android")]
pub(crate) fn pick_files(
    _options: &FileDialogOptions,
    _multiple: bool,
) -> Result<Option<Vec<PathBuf>>, FileToolError> {
    Err(FileToolError::Unsupported(
        "Android 文件选择器（SAF）尚未接入，请在桌面端导入".into(),
    ))
}

#[cfg(target_os = "android")]
pub(crate) fn pick_save_path(
    _options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    Err(FileToolError::Unsupported(
        "Android 保存对话框（SAF）尚未接入".into(),
    ))
}

#[cfg(target_os = "android")]
pub(crate) fn pick_directory(
    _options: &FileDialogOptions,
) -> Result<Option<PathBuf>, FileToolError> {
    Err(FileToolError::Unsupported(
        "Android 目录选择器（SAF）尚未接入".into(),
    ))
}
