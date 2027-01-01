//! 数据位置更改/恢复默认的桌面组合根封装（XY-PLAN-025 Phase 6C）。
//! Binder 不直接依赖平台路径/文件选择细节，只拿到安全中文结果。

use std::path::{Path, PathBuf};

use xy_reader_platform::{
    clear_data_root_pointer, pick_directory, platform_pointer_path, write_data_root_pointer_to,
    FileDialogOptions,
};

pub(crate) fn pick_new_data_dir() -> Result<Option<PathBuf>, String> {
    let options = FileDialogOptions {
        title: "选择新的数据目录（必须是空目录）".into(),
        filters: Vec::new(),
        start_dir: None,
    };
    pick_directory(&options).map_err(|error| error.user_message())
}

pub(crate) fn change_supported() -> bool {
    xy_reader_platform::storage_location_change_supported()
}

pub(crate) fn pointer_available() -> bool {
    platform_pointer_path().is_some()
}

/// 仅允许选择与当前目录不同、已存在且为空的目录；写入指针后需重启生效。
pub(crate) fn change_location(current: &Path, target: &Path) -> Result<(), String> {
    if target == current {
        return Err("所选目录就是当前数据目录，请选择新的空目录".into());
    }
    if !target.is_absolute() {
        return Err("请选择绝对路径的空目录".into());
    }
    let meta =
        std::fs::metadata(target).map_err(|_| "所选数据目录无法访问，请重新选择".to_string())?;
    if !meta.is_dir() {
        return Err("所选路径不是目录，请选择空目录".into());
    }
    let mut entries =
        std::fs::read_dir(target).map_err(|_| "无法读取所选目录，请检查访问权限".to_string())?;
    if entries.next().is_some() {
        return Err("所选目录不是空目录；为避免覆盖已有数据，仅支持选择新的空目录".into());
    }
    let pointer =
        platform_pointer_path().ok_or_else(|| "无法确定数据位置配置文件路径".to_string())?;
    write_data_root_pointer_to(&pointer, target).map_err(|error| error.user_message())
}

pub(crate) fn reset_default_location() -> Result<(), String> {
    let pointer =
        platform_pointer_path().ok_or_else(|| "无法确定数据位置配置文件路径".to_string())?;
    clear_data_root_pointer(&pointer).map_err(|error| error.user_message())
}
