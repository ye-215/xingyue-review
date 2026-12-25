/// 媒体类条目进度规整：进度不为负，已读状态只增不减。
pub(super) fn normalize_media_progress(
    progress: i64,
    current_read: bool,
    is_read: bool,
) -> (i64, bool) {
    (progress.max(0), current_read || is_read)
}
