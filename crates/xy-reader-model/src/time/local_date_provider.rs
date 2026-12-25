//! 统计按日归属用的本地日期端口（VS-20）。

/// 本地日期端口：把毫秒时间戳映射为设备本地日历日 `YYYY-MM-DD`，并给出当前本地时区偏移。
///
/// 日汇总归属不做 UTC 归日，也不在 SQL 里使用 SQLite `localtime`；由 Platform 实现后注入。
pub trait LocalDateProvider: Send + Sync {
    /// 返回 `at_ms` 对应的本地日期 `YYYY-MM-DD`。
    fn local_date(&self, at_ms: i64) -> String;

    /// 当前本地时区相对 UTC 的偏移（分钟，东八区为 480）。
    fn current_offset_minutes(&self) -> i32;
}

/// 确定性测试用本地日期实现：固定偏移、纯算术归日，不读取系统时区。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedOffsetLocalDateProvider {
    offset_minutes: i32,
}

impl FixedOffsetLocalDateProvider {
    pub fn new(offset_minutes: i32) -> Self {
        Self { offset_minutes }
    }
}

impl LocalDateProvider for FixedOffsetLocalDateProvider {
    fn local_date(&self, at_ms: i64) -> String {
        let offset_ms = i64::from(self.offset_minutes) * 60_000;
        let local_ms = at_ms.saturating_add(offset_ms);
        let days = local_ms.div_euclid(86_400_000);
        let (year, month, day) = civil_from_days(days);
        format!("{year:04}-{month:02}-{day:02}")
    }

    fn current_offset_minutes(&self) -> i32 {
        self.offset_minutes
    }
}

/// 由 Unix epoch 起的天数换算公历日期（Howard Hinnant civil_from_days）。
fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_offset_crosses_midnight_by_local_date() {
        let utc8 = FixedOffsetLocalDateProvider::new(480);
        // 2026-12-25T15:59:00Z = 本地 23:59；16:01Z = 本地次日 00:01。
        assert_eq!(utc8.local_date(1_798_214_340_000), "2026-12-25");
        assert_eq!(utc8.local_date(1_798_214_460_000), "2026-12-26");
        assert_eq!(utc8.current_offset_minutes(), 480);
    }

    #[test]
    fn negative_offset_uses_previous_local_day() {
        let utc_minus5 = FixedOffsetLocalDateProvider::new(-300);
        // 2026-12-26T02:00:00Z = 本地 2026-12-25 21:00。
        assert_eq!(utc_minus5.local_date(1_798_250_400_000), "2026-12-25");
    }
}
