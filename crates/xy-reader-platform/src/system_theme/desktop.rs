use xy_reader_model::{SystemTheme, SystemThemeSource};

/// 桌面系统主题检测：Windows 读取 `AppsUseLightTheme` DWORD；
/// 非 Windows 或读取失败返回 `Unknown`（由上层按浅色处理，不猜测）。
pub struct DesktopSystemThemeSource;

impl DesktopSystemThemeSource {
    pub fn new() -> Self {
        Self
    }
}

impl Default for DesktopSystemThemeSource {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemThemeSource for DesktopSystemThemeSource {
    fn current_theme(&self) -> SystemTheme {
        current_desktop_theme()
    }
}

/// 注册表值映射：0=深色，非 0=浅色，缺失/读取失败=未知。
#[cfg(any(windows, test))]
pub(crate) fn theme_from_registry_dword(value: Option<u32>) -> SystemTheme {
    match value {
        Some(0) => SystemTheme::Dark,
        Some(_) => SystemTheme::Light,
        None => SystemTheme::Unknown,
    }
}

#[cfg(windows)]
fn read_apps_use_light_theme() -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: 传入的键路径与值名均以 NUL 结尾的 UTF-16 缓冲区，输出缓冲区与长度匹配。
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    if status == 0 && size == std::mem::size_of::<u32>() as u32 {
        Some(data)
    } else {
        None
    }
}

#[cfg(windows)]
fn current_desktop_theme() -> SystemTheme {
    theme_from_registry_dword(read_apps_use_light_theme())
}

#[cfg(not(windows))]
fn current_desktop_theme() -> SystemTheme {
    SystemTheme::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_mapping_and_unknown_fallback() {
        assert_eq!(theme_from_registry_dword(Some(0)), SystemTheme::Dark);
        assert_eq!(theme_from_registry_dword(Some(1)), SystemTheme::Light);
        assert_eq!(theme_from_registry_dword(Some(42)), SystemTheme::Light);
        assert_eq!(theme_from_registry_dword(None), SystemTheme::Unknown);
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_reports_unknown() {
        assert_eq!(
            DesktopSystemThemeSource::new().current_theme(),
            SystemTheme::Unknown
        );
    }
}
