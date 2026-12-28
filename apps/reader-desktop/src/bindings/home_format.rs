//! 首页时长格式化（OBS-018）：统一秒/分/小时口径，避免记录行直接拼秒数。
pub(crate) fn format_duration(ms: i64) -> String {
    if ms <= 0 {
        return "0 秒".to_string();
    }
    let seconds = ms / 1000;
    if seconds < 60 {
        format!("{seconds} 秒")
    } else if seconds < 3600 {
        format!("{} 分钟 {} 秒", seconds / 60, seconds % 60)
    } else {
        format!("{} 小时 {} 分", seconds / 3600, (seconds % 3600) / 60)
    }
}
