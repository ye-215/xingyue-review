//! Platform 本地日期实现：按系统本地时区把时间戳归到 `YYYY-MM-DD`。

use chrono::{Local, TimeZone};
use xy_reader_model::LocalDateProvider;

/// 默认本地日期提供者：读取系统本地时区，运行中不主动监听时区/午夜事件。
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultLocalDateProvider;

impl DefaultLocalDateProvider {
    pub fn new() -> Self {
        Self
    }
}

impl LocalDateProvider for DefaultLocalDateProvider {
    fn local_date(&self, at_ms: i64) -> String {
        match Local.timestamp_millis_opt(at_ms) {
            chrono::LocalResult::Single(value) => value.format("%Y-%m-%d").to_string(),
            chrono::LocalResult::Ambiguous(earliest, _) => earliest.format("%Y-%m-%d").to_string(),
            chrono::LocalResult::None => chrono::DateTime::from_timestamp_millis(at_ms)
                .map(|value| value.with_timezone(&Local).format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "1970-01-01".to_string()),
        }
    }

    fn current_offset_minutes(&self) -> i32 {
        Local::now().offset().local_minus_utc() / 60
    }
}
