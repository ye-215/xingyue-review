//! 跨端共享的轻量时间与格式化工具。

pub(crate) fn format_epoch_ms(ms: i64) -> String {
    if ms <= 0 {
        return "时间未知".to_string();
    }
    let shifted = ms + 8 * 3600 * 1000;
    let days = shifted.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}")
}


pub(crate) fn now_unix_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_ms_formats_beijing_date() {
        assert_eq!(format_epoch_ms(0), "时间未知");
        // 2026-12-23 00:00:00 UTC = 2026-12-23 08:00 北京时间
        assert_eq!(format_epoch_ms(1_798_000_000_000), "2026-12-23");
    }
}
