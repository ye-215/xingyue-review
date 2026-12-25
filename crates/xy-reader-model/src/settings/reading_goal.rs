use serde::{Deserialize, Serialize};

use crate::reader::DailyReadingTotals;
use crate::ReadingError;

pub const READING_GOAL_VERSION: u32 = 1;
pub const MIN_DAILY_MINUTES: u32 = 1;
pub const MAX_DAILY_MINUTES: u32 = 1_440;
pub const MIN_DAILY_WORDS: u32 = 1;
pub const MAX_DAILY_WORDS: u32 = 1_000_000;

fn default_version() -> u32 {
    READING_GOAL_VERSION
}

/// 每日阅读目标：时长（分钟）与字数至少设一项，或两项均为 `None` 表示清除目标。
///
/// 独立持久化于 `app_settings["reading.goal"]`，不与外观/阅读设置互相覆盖。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadingGoal {
    pub version: u32,
    pub daily_minutes: Option<u32>,
    pub daily_words: Option<u32>,
}

impl Default for ReadingGoal {
    fn default() -> Self {
        Self {
            version: default_version(),
            daily_minutes: None,
            daily_words: None,
        }
    }
}

/// 今日目标进度：按已设项分别计算百分比（向下取整，clamp 0..=100）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GoalProgress {
    pub minutes_percent: Option<u32>,
    pub words_percent: Option<u32>,
}

impl ReadingGoal {
    pub fn new(daily_minutes: Option<u32>, daily_words: Option<u32>) -> Self {
        Self {
            version: READING_GOAL_VERSION,
            daily_minutes,
            daily_words,
        }
    }

    /// 两项均为 `None` 即表示清除目标。
    pub fn is_cleared(&self) -> bool {
        self.daily_minutes.is_none() && self.daily_words.is_none()
    }

    /// 校验版本与范围：时长 1..=1440 分钟、字数 1..=1_000_000；两项均 `None` 合法（清除）。
    pub fn validated(self) -> Result<Self, ReadingError> {
        if self.version != READING_GOAL_VERSION {
            return Err(ReadingError::InvalidInput(format!(
                "不支持的阅读目标版本：{}",
                self.version
            )));
        }
        if let Some(minutes) = self.daily_minutes {
            if !(MIN_DAILY_MINUTES..=MAX_DAILY_MINUTES).contains(&minutes) {
                return Err(ReadingError::InvalidInput(format!(
                    "每日阅读时长需在 {MIN_DAILY_MINUTES}～{MAX_DAILY_MINUTES} 分钟之间"
                )));
            }
        }
        if let Some(words) = self.daily_words {
            if !(MIN_DAILY_WORDS..=MAX_DAILY_WORDS).contains(&words) {
                return Err(ReadingError::InvalidInput(format!(
                    "每日阅读字数需在 {MIN_DAILY_WORDS}～{MAX_DAILY_WORDS} 字之间"
                )));
            }
        }
        Ok(self)
    }

    /// 从持久化 JSON 解析：版本不符或字段非法返回 `InvalidInput`，不静默回落。
    pub fn from_json(raw: &str) -> Result<Self, ReadingError> {
        let parsed = serde_json::from_str::<Self>(raw)
            .map_err(|error| ReadingError::InvalidInput(format!("阅读目标 JSON 无效：{error}")))?;
        parsed.validated()
    }

    pub fn to_json(&self) -> Result<String, ReadingError> {
        let validated = self.clone().validated()?;
        serde_json::to_string(&validated)
            .map_err(|error| ReadingError::Storage(format!("序列化阅读目标失败：{error}")))
    }

    /// 按今日实际累计计算进度；未设的项返回 `None`。
    pub fn progress(&self, today: &DailyReadingTotals) -> GoalProgress {
        let minutes_percent = self.daily_minutes.map(|minutes| {
            percent_floor(today.read_ms.max(0) as i128, i128::from(minutes) * 60_000)
        });
        let words_percent = self
            .daily_words
            .map(|words| percent_floor(today.read_words.max(0) as i128, i128::from(words)));
        GoalProgress {
            minutes_percent,
            words_percent,
        }
    }
}

fn percent_floor(value: i128, target: i128) -> u32 {
    if target <= 0 {
        return 0;
    }
    ((value * 100) / target).clamp(0, 100) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ranges_and_clear_state() {
        assert!(ReadingGoal::new(Some(1), None).validated().is_ok());
        assert!(ReadingGoal::new(Some(1440), Some(1_000_000))
            .validated()
            .is_ok());
        assert!(ReadingGoal::new(None, None).validated().is_ok());
        assert!(ReadingGoal::new(Some(0), None).validated().is_err());
        assert!(ReadingGoal::new(Some(1441), None).validated().is_err());
        assert!(ReadingGoal::new(None, Some(0)).validated().is_err());
        assert!(ReadingGoal::new(None, Some(1_000_001)).validated().is_err());
        assert!(ReadingGoal::default().is_cleared());
    }

    #[test]
    fn json_roundtrip_and_invalid_payload_rejected() {
        let goal = ReadingGoal::new(Some(30), Some(2000));
        let json = goal.to_json().unwrap();
        assert!(json.contains("\"version\":1"));
        assert!(json.contains("\"daily_minutes\":30"));
        assert_eq!(ReadingGoal::from_json(&json).unwrap(), goal);
        assert!(matches!(
            ReadingGoal::from_json(r#"{"version":2}"#),
            Err(ReadingError::InvalidInput(_))
        ));
        assert!(matches!(
            ReadingGoal::from_json(r#"{"daily_words":-5}"#),
            Err(ReadingError::InvalidInput(_))
        ));
    }

    #[test]
    fn progress_floors_and_clamps() {
        let today = DailyReadingTotals {
            stat_date: "2026-12-25".into(),
            read_ms: 5_999,
            read_words: 1_999,
            book_count: 1,
        };
        let goal = ReadingGoal::new(Some(1), Some(1000));
        let progress = goal.progress(&today);
        assert_eq!(progress.minutes_percent, Some(9));
        assert_eq!(progress.words_percent, Some(100));

        let partial = ReadingGoal::new(None, Some(2000)).progress(&today);
        assert_eq!(partial.minutes_percent, None);
        assert_eq!(partial.words_percent, Some(99));
    }
}
