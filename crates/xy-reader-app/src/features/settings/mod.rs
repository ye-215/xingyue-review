mod appearance;
mod maintenance;
use crate::{
    LoadReaderSettings, PageTurnMode, ReaderSettings, ReadingError, ReadingTheme,
    SaveReaderSettings, ScriptMode, FONT_FAMILY_DEFAULT, FONT_FAMILY_SERIF, MAX_FONT_SIZE_PX,
    MAX_LETTER_SPACING_EM, MAX_PARAGRAPH_SPACING_EM, MIN_FIRST_LINE_INDENT_EM, MIN_FONT_SIZE_PX,
    MIN_LETTER_SPACING_EM, MIN_PARAGRAPH_SPACING_EM,
};
pub use appearance::{AppearanceFeature, AppearanceState, AppearanceStatus};
pub use maintenance::{CacheStatus, MaintenanceEntry, MaintenanceFeature, MaintenanceState};

/// E1 基础阅读设置状态机：所有入口（阅读页 Aa / 设置）共享同一份配置并立即持久化。
pub struct ReaderSettingsFeature {
    load: LoadReaderSettings,
    save: SaveReaderSettings,
    current: ReaderSettings,
    last_error: Option<String>,
}

impl ReaderSettingsFeature {
    pub fn new(load: LoadReaderSettings, save: SaveReaderSettings) -> Self {
        Self {
            load,
            save,
            current: ReaderSettings::default(),
            last_error: None,
        }
    }

    pub fn current(&self) -> &ReaderSettings {
        &self.current
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn load(&mut self) -> Result<ReaderSettings, ReadingError> {
        match self.load.execute() {
            Ok(settings) => {
                self.current = settings.clone();
                self.last_error = None;
                Ok(settings)
            }
            Err(error) => {
                self.last_error = Some(error.user_message());
                Err(error)
            }
        }
    }

    fn update(
        &mut self,
        transform: impl FnOnce(ReaderSettings) -> ReaderSettings,
    ) -> Result<ReaderSettings, ReadingError> {
        let candidate = transform(self.current.clone()).sanitized();
        match self.save.execute(candidate) {
            Ok(saved) => {
                self.current = saved.clone();
                self.last_error = None;
                Ok(saved)
            }
            Err(error) => {
                self.last_error = Some(error.user_message());
                Err(error)
            }
        }
    }

    pub fn set_font_size(&mut self, px: f32) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.font_size_px = px;
            settings
        })
    }

    pub fn decrease_font_size(&mut self) -> Result<ReaderSettings, ReadingError> {
        let next = (self.current.font_size_px - 1.0).clamp(MIN_FONT_SIZE_PX, MAX_FONT_SIZE_PX);
        self.set_font_size(next)
    }

    pub fn increase_font_size(&mut self) -> Result<ReaderSettings, ReadingError> {
        let next = (self.current.font_size_px + 1.0).clamp(MIN_FONT_SIZE_PX, MAX_FONT_SIZE_PX);
        self.set_font_size(next)
    }

    pub fn set_font_family(&mut self, font_family: &str) -> Result<ReaderSettings, ReadingError> {
        let family = font_family.to_string();
        self.update(|mut settings| {
            settings.font_family = family;
            settings
        })
    }

    pub fn toggle_font_family(&mut self) -> Result<ReaderSettings, ReadingError> {
        let next = if self.current.font_family == FONT_FAMILY_SERIF {
            FONT_FAMILY_DEFAULT
        } else {
            FONT_FAMILY_SERIF
        };
        self.set_font_family(next)
    }

    pub fn set_line_height(&mut self, line_height: f32) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.line_height = line_height;
            settings
        })
    }

    pub fn set_paragraph_spacing_em(
        &mut self,
        spacing: f32,
    ) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.paragraph_spacing_em = spacing;
            settings
        })
    }

    pub fn set_first_line_indent_em(
        &mut self,
        indent: f32,
    ) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.first_line_indent_em = indent;
            settings
        })
    }

    pub fn set_letter_spacing_em(
        &mut self,
        letter_spacing_em: f32,
    ) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.letter_spacing_em = letter_spacing_em;
            settings
        })
    }

    /// 数据层步进入口：0 → 0.1 → 0.25 → 0.5em 循环（Phase 6 再按最终 UI 形态细化）。
    pub fn step_letter_spacing(&mut self) -> Result<ReaderSettings, ReadingError> {
        let steps = [0.0, 0.1, 0.25, 0.5];
        let next = steps
            .iter()
            .copied()
            .find(|value| *value > self.current.letter_spacing_em + 0.01)
            .unwrap_or(MIN_LETTER_SPACING_EM);
        let next = next.clamp(MIN_LETTER_SPACING_EM, MAX_LETTER_SPACING_EM);
        self.set_letter_spacing_em(next)
    }

    pub fn set_script_mode(&mut self, mode: ScriptMode) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.script_mode = mode;
            settings
        })
    }

    pub fn set_script_convert(&mut self, enabled: bool) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.script_convert = enabled;
            settings
        })
    }

    pub fn set_reading_theme(
        &mut self,
        theme: ReadingTheme,
    ) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.reading_theme = theme;
            settings
        })
    }

    pub fn set_page_turn_mode(
        &mut self,
        mode: PageTurnMode,
    ) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.page_turn_mode = mode;
            settings
        })
    }

    pub fn reset_defaults(&mut self) -> Result<ReaderSettings, ReadingError> {
        self.update(|_| ReaderSettings::default())
    }

    pub fn step_paragraph_spacing(&mut self) -> Result<ReaderSettings, ReadingError> {
        let steps = [0.0, 0.8, 1.2];
        let next = steps
            .iter()
            .copied()
            .find(|value| *value > self.current.paragraph_spacing_em + 0.01)
            .unwrap_or(MIN_PARAGRAPH_SPACING_EM);
        let next = next.clamp(MIN_PARAGRAPH_SPACING_EM, MAX_PARAGRAPH_SPACING_EM);
        self.set_paragraph_spacing_em(next)
    }

    /// 首行缩进三档循环：不缩进 → 1 字 → 2 字 → 不缩进（整合原型口径）。
    pub fn toggle_first_line_indent(&mut self) -> Result<ReaderSettings, ReadingError> {
        let next = if self.current.first_line_indent_em < 0.5 {
            1.0
        } else if self.current.first_line_indent_em < 1.5 {
            2.0
        } else {
            MIN_FIRST_LINE_INDENT_EM
        };
        self.set_first_line_indent_em(next)
    }
}
