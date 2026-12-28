use std::sync::Arc;

use crate::{
    resolve_dark_mode, AppearanceSettings, FontScale, LoadAppearanceSettings, ReadingError,
    SaveAppearanceSettings, ShelfDensity, SystemTheme, SystemThemeSource, ThemeMode,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceStatus {
    Idle,
    Ready,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppearanceState {
    pub settings: AppearanceSettings,
    pub status: AppearanceStatus,
    pub error: Option<String>,
    pub system_theme: SystemTheme,
}

/// 应用外观状态机：与 `ReaderSettingsFeature` 并列，互不依赖、互不覆盖。
pub struct AppearanceFeature {
    load: LoadAppearanceSettings,
    save: SaveAppearanceSettings,
    system_theme_source: Arc<dyn SystemThemeSource>,
    settings: AppearanceSettings,
    status: AppearanceStatus,
    error: Option<String>,
    system_theme: SystemTheme,
}

impl AppearanceFeature {
    pub fn new(
        load: LoadAppearanceSettings,
        save: SaveAppearanceSettings,
        system_theme_source: Arc<dyn SystemThemeSource>,
    ) -> Self {
        Self {
            load,
            save,
            system_theme_source,
            settings: AppearanceSettings::default(),
            status: AppearanceStatus::Idle,
            error: None,
            system_theme: SystemTheme::Unknown,
        }
    }

    pub fn state(&self) -> AppearanceState {
        AppearanceState {
            settings: self.settings.clone(),
            status: self.status,
            error: self.error.clone(),
            system_theme: self.system_theme,
        }
    }

    pub fn settings(&self) -> &AppearanceSettings {
        &self.settings
    }

    pub fn theme_mode(&self) -> ThemeMode {
        self.settings.theme_mode
    }

    pub fn font_scale(&self) -> FontScale {
        self.settings.font_scale
    }

    pub fn show_covers(&self) -> bool {
        self.settings.show_covers
    }

    pub fn shelf_density(&self) -> ShelfDensity {
        self.settings.shelf_density
    }

    pub fn system_theme(&self) -> SystemTheme {
        self.system_theme
    }

    pub fn status(&self) -> AppearanceStatus {
        self.status
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// 最终应用明暗：System 时仅系统 Dark 为深色，Light/Unknown 为浅色。
    pub fn effective_dark(&self) -> bool {
        resolve_dark_mode(self.settings.theme_mode, self.system_theme)
    }

    /// 刷新系统主题检测结果（启动、打开设置页或系统主题变化时调用）；不写库。
    pub fn refresh_system_theme(&mut self) -> SystemTheme {
        self.system_theme = self.system_theme_source.current_theme();
        self.system_theme
    }

    /// 启动/恢复后加载：失败保留当前（启动时为默认）并记录可读错误，不静默写回存储。
    pub fn load(&mut self) -> Result<AppearanceSettings, ReadingError> {
        self.refresh_system_theme();
        match self.load.execute() {
            Ok(settings) => {
                self.settings = settings.clone();
                self.status = AppearanceStatus::Ready;
                self.error = None;
                Ok(settings)
            }
            Err(error) => {
                self.status = AppearanceStatus::Error;
                self.error = Some(crate::safe_error_text(
                    &error,
                    "加载外观设置失败，请稍后重试",
                ));
                Err(error)
            }
        }
    }

    fn update(
        &mut self,
        transform: impl FnOnce(AppearanceSettings) -> AppearanceSettings,
    ) -> Result<AppearanceSettings, ReadingError> {
        let candidate = match transform(self.settings.clone()).validated() {
            Ok(candidate) => candidate,
            Err(error) => {
                self.status = AppearanceStatus::Error;
                self.error = Some(crate::safe_error_text(&error, "外观设置无效，请检查后重试"));
                return Err(error);
            }
        };
        match self.save.execute(candidate) {
            Ok(saved) => {
                self.settings = saved.clone();
                self.status = AppearanceStatus::Ready;
                self.error = None;
                Ok(saved)
            }
            Err(error) => {
                // 保存失败：保留旧值，只记录错误供 UI 展示。
                self.status = AppearanceStatus::Error;
                self.error = Some(crate::safe_error_text(
                    &error,
                    "保存外观设置失败，请稍后重试",
                ));
                Err(error)
            }
        }
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) -> Result<AppearanceSettings, ReadingError> {
        self.update(|mut settings| {
            settings.theme_mode = mode;
            settings
        })
    }

    pub fn set_font_scale(&mut self, scale: FontScale) -> Result<AppearanceSettings, ReadingError> {
        self.update(|mut settings| {
            settings.font_scale = scale;
            settings
        })
    }

    pub fn set_show_covers(&mut self, show: bool) -> Result<AppearanceSettings, ReadingError> {
        self.update(|mut settings| {
            settings.show_covers = show;
            settings
        })
    }

    pub fn set_shelf_density(
        &mut self,
        density: ShelfDensity,
    ) -> Result<AppearanceSettings, ReadingError> {
        self.update(|mut settings| {
            settings.shelf_density = density;
            settings
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingsRepository;
    use std::sync::Mutex;

    #[derive(Default)]
    struct FakeRepo {
        stored: Mutex<Option<String>>,
        fail_save: Mutex<bool>,
    }

    impl SettingsRepository for FakeRepo {
        fn load_appearance(&self) -> Result<AppearanceSettings, ReadingError> {
            match self.stored.lock().unwrap().as_deref() {
                None => Ok(AppearanceSettings::default()),
                Some(json) => AppearanceSettings::from_json(json),
            }
        }

        fn save_appearance(&self, settings: &AppearanceSettings) -> Result<(), ReadingError> {
            if *self.fail_save.lock().unwrap() {
                return Err(ReadingError::Storage("disk full".into()));
            }
            *self.stored.lock().unwrap() = Some(settings.to_json()?);
            Ok(())
        }

        fn load_reading_goal(&self) -> Result<Option<crate::ReadingGoal>, ReadingError> {
            Ok(None)
        }

        fn save_reading_goal(
            &self,
            _goal: Option<&crate::ReadingGoal>,
        ) -> Result<(), ReadingError> {
            Ok(())
        }

        fn load_stats_local_date_offset_min(&self) -> Result<Option<i32>, ReadingError> {
            Ok(None)
        }

        fn save_stats_local_date_offset_min(
            &self,
            _offset_minutes: i32,
        ) -> Result<(), ReadingError> {
            Ok(())
        }
    }

    struct FixedSource(Mutex<SystemTheme>);

    impl SystemThemeSource for FixedSource {
        fn current_theme(&self) -> SystemTheme {
            *self.0.lock().unwrap()
        }
    }

    fn feature(repo: Arc<FakeRepo>, source: SystemTheme) -> AppearanceFeature {
        let repo_port: Arc<dyn SettingsRepository> = repo;
        let source_port: Arc<dyn SystemThemeSource> = Arc::new(FixedSource(Mutex::new(source)));
        AppearanceFeature::new(
            LoadAppearanceSettings::new(repo_port.clone()),
            SaveAppearanceSettings::new(repo_port),
            source_port,
        )
    }

    #[test]
    fn updates_persist_and_effective_theme_follows_system_only_in_system_mode() {
        let repo = Arc::new(FakeRepo::default());
        let mut feature = feature(repo.clone(), SystemTheme::Dark);
        feature.load().unwrap();
        assert!(feature.effective_dark());

        feature.set_theme_mode(ThemeMode::Light).unwrap();
        assert!(!feature.effective_dark());
        assert_eq!(feature.settings().theme_mode, ThemeMode::Light);

        feature.set_theme_mode(ThemeMode::System).unwrap();
        assert!(feature.effective_dark());
        assert!(repo.stored.lock().unwrap().is_some());

        feature.set_font_scale(FontScale::Large).unwrap();
        feature.set_show_covers(false).unwrap();
        feature.set_shelf_density(ShelfDensity::Compact).unwrap();
        assert_eq!(feature.font_scale(), FontScale::Large);
        assert!(!feature.show_covers());
        assert_eq!(feature.shelf_density(), ShelfDensity::Compact);
    }

    #[test]
    fn system_unknown_maps_to_light_and_refresh_picks_new_value() {
        let repo = Arc::new(FakeRepo::default());
        let source = Arc::new(FixedSource(Mutex::new(SystemTheme::Unknown)));
        let source_port: Arc<dyn SystemThemeSource> = source.clone();
        let repo_port: Arc<dyn SettingsRepository> = repo;
        let mut feature = AppearanceFeature::new(
            LoadAppearanceSettings::new(repo_port.clone()),
            SaveAppearanceSettings::new(repo_port),
            source_port,
        );
        feature.load().unwrap();
        assert!(!feature.effective_dark());
        *source.0.lock().unwrap() = SystemTheme::Dark;
        assert_eq!(feature.refresh_system_theme(), SystemTheme::Dark);
        assert!(feature.effective_dark());
    }

    #[test]
    fn save_failure_keeps_previous_settings_and_reports_error() {
        let repo = Arc::new(FakeRepo::default());
        let mut feature = feature(repo.clone(), SystemTheme::Light);
        feature.load().unwrap();
        feature.set_theme_mode(ThemeMode::Dark).unwrap();
        *repo.fail_save.lock().unwrap() = true;
        let error = feature.set_font_scale(FontScale::Small).unwrap_err();
        assert!(matches!(error, ReadingError::Storage(_)));
        assert_eq!(feature.theme_mode(), ThemeMode::Dark);
        assert_eq!(feature.font_scale(), FontScale::Normal);
        assert_eq!(feature.status(), AppearanceStatus::Error);
        assert_eq!(feature.error().unwrap(), "保存外观设置失败，请稍后重试");
    }

    #[test]
    fn load_failure_keeps_default_without_overwriting_store() {
        let repo = Arc::new(FakeRepo::default());
        *repo.stored.lock().unwrap() = Some(r#"{"version":9}"#.into());
        let mut feature = feature(repo.clone(), SystemTheme::Light);
        assert!(feature.load().is_err());
        assert_eq!(feature.settings(), &AppearanceSettings::default());
        assert_eq!(feature.status(), AppearanceStatus::Error);
        assert_eq!(
            repo.stored.lock().unwrap().as_deref(),
            Some(r#"{"version":9}"#)
        );
    }
}
