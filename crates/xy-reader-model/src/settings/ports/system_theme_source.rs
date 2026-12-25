/// 系统当前浅/深色外观；`Unknown` 表示当前平台无法可靠检测，一律按浅色处理、不猜测。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SystemTheme {
    Light,
    Dark,
    #[default]
    Unknown,
}

pub trait SystemThemeSource: Send + Sync {
    fn current_theme(&self) -> SystemTheme;
}

/// 根据应用主题模式与系统外观解析最终明暗：System 时仅 Dark 为深色，Light/Unknown 为浅色。
pub fn resolve_dark_mode(mode: crate::settings::ThemeMode, system_theme: SystemTheme) -> bool {
    match mode {
        crate::settings::ThemeMode::Dark => true,
        crate::settings::ThemeMode::Light => false,
        crate::settings::ThemeMode::System => system_theme == SystemTheme::Dark,
    }
}
