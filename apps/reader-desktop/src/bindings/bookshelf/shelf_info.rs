use super::*;

/// 前端分组名称统一截断到 12 字（Slint LineEdit 1.19 无 max-length，提交时回写限长结果，后端仍做最终校验）。
pub(super) fn clamp_group_name(name: &str) -> String {
    name.chars().take(12).collect()
}

/// 将最新书架书籍信息统一投影到信息弹层，供首次打开与换源成功共用（GAP-066）。
pub(super) fn apply_shelf_info(window: &ReaderSliceWindow, info: &xy_reader_app::ShelfBookInfo) {
    window.set_shelf_info_title(info.name.clone().into());
    window.set_shelf_info_author(info.author.clone().into());
    window.set_shelf_info_source(info.source_name.clone().into());
    window.set_shelf_info_chapters(info.chapter_count.to_string().into());
    let progress = match (&info.progress_chapter_title, info.progress_percent) {
        (Some(title), Some(percent)) => format!("{title} · {percent}%"),
        (Some(title), None) => title.clone(),
        _ => "—（尚未开始阅读）".to_string(),
    };
    window.set_shelf_info_progress(progress.into());
    window.set_shelf_info_added(super::format_added_at(info.added_at).into());
}
