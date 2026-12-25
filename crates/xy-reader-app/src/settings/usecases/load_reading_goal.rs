use std::sync::Arc;

use crate::settings::{ReadingGoal, SettingsRepository};
use crate::ReadingError;

pub struct LoadReadingGoal {
    settings: Arc<dyn SettingsRepository>,
}

impl LoadReadingGoal {
    pub fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    pub fn execute(&self) -> Result<Option<ReadingGoal>, ReadingError> {
        match self.settings.load_reading_goal()? {
            Some(goal) => Ok(Some(goal.validated()?).filter(|goal| !goal.is_cleared())),
            None => Ok(None),
        }
    }
}
