mod appearance;
mod cache;
mod maintenance;
mod maintenance_tasks;
mod network;
#[cfg(test)]
mod rollback_tests;
use crate::{
    LoadReaderSettings, PageTurnMode, ReaderSettings, ReaderViewMode, ReadingError, ReadingTheme,
    SaveReaderSettings, ScriptMode, FONT_FAMILY_DEFAULT, FONT_FAMILY_SERIF, MAX_FONT_SIZE_PX,
    MAX_LETTER_SPACING_EM, MAX_PARAGRAPH_SPACING_EM, MIN_FIRST_LINE_INDENT_EM, MIN_FONT_SIZE_PX,
    MIN_LETTER_SPACING_EM, MIN_PARAGRAPH_SPACING_EM,
};
pub use appearance::{AppearanceFeature, AppearanceState, AppearanceStatus};
pub use cache::CacheSettingsFeature;
pub use maintenance::{CacheStatus, MaintenanceEntry, MaintenanceFeature, MaintenanceState};
pub use network::{NetworkSettingsFeature, NetworkSettingsState, NetworkSettingsStatus};

/// E1 基础阅读设置状态机：所有入口（阅读页 Aa / 设置）共享同一份配置并立即持久化。
pub struct ReaderSettingsFeature {
    load: LoadReaderSettings,
    save: SaveReaderSettings,
    current: ReaderSettings,
    /// 最近一次已被 Reader 重排接受并确认持久化的设置快照（GAP-001 回滚基线）。
    /// `update` 保存成功后 `current` 会先行变化；重排失败时必须把 `current` 与仓储回写为
    /// 这个快照，保证内存设置、数据库与 Reader 排版状态一致。
    applied: ReaderSettings,
    last_error: Option<String>,
}

impl ReaderSettingsFeature {
    pub fn new(load: LoadReaderSettings, save: SaveReaderSettings) -> Self {
        let defaults = ReaderSettings::default();
        Self {
            load,
            save,
            current: defaults.clone(),
            applied: defaults,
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
                // 启动/备份恢复后，仓储读出的设置即新的回滚基线；Reader 随后会尝试应用同一份配置。
                self.current = settings.clone();
                self.applied = settings.clone();
                self.last_error = None;
                Ok(settings)
            }
            Err(error) => {
                self.last_error = Some(error.user_message());
                Err(error)
            }
        }
    }

    /// 阅读重排成功且设置已持久化后调用：把回滚基线推进到当前配置。
    pub fn mark_applied(&mut self) {
        self.applied = self.current.clone().sanitized();
    }

    /// 阅读重排失败时调用：把 `current` 与仓储一起回滚到最后一次成功应用的快照。
    ///
    /// 返回 `Err` 表示旧设置未能写回仓储；此时保留 `current`（与仓储中的新值保持一致），
    /// 并把明确错误写入 `last_error`，由上层显示“回滚失败”而不是“已回滚”。
    pub fn rollback_after_failed_apply(&mut self) -> Result<(), ReadingError> {
        let previous = self.applied.clone().sanitized();
        match self.save.execute(previous) {
            Ok(saved) => {
                self.current = saved.clone();
                self.applied = saved;
                self.last_error = None;
                Ok(())
            }
            Err(error) => {
                self.last_error = Some(format!("回滚保存失败：{}", error.user_message()));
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

    pub fn set_view_mode(&mut self, mode: ReaderViewMode) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.view_mode = mode;
            settings
        })
    }

    pub fn set_hide_page_seam(&mut self, hidden: bool) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.hide_page_seam = hidden;
            settings
        })
    }

    pub fn set_hide_page_border(&mut self, hidden: bool) -> Result<ReaderSettings, ReadingError> {
        self.update(|mut settings| {
            settings.hide_page_border = hidden;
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
