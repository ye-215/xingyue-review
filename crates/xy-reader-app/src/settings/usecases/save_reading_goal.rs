use std::sync::Arc;

use crate::settings::{ReadingGoal, SettingsRepository};
use crate::ReadingError;

pub struct SaveReadingGoal {
    settings: Arc<dyn SettingsRepository>,
}

impl SaveReadingGoal {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    /// 校验后写入 `app_settings["reading.goal"]`；两项均为 `None` 时清除目标并返回 `Ok(None)`。
    pub fn execute(&self, goal: ReadingGoal) -> Result<Option<ReadingGoal>, ReadingError> {
        let goal = goal.validated()?;
        if goal.is_cleared() {
            self.settings.save_reading_goal(None)?;
            return Ok(None);
        }
        self.settings.save_reading_goal(Some(&goal))?;
        Ok(Some(goal))
    }
}
