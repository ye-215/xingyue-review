//! 平台工作区适配：只有组合根可以认识 `xy_reader_platform`，壳层只消费逻辑坐标结果。

use crate::layout::WindowWorkArea;

/// 主显示器工作区（逻辑坐标 + 缩放）；平台未提供时返回 None，由布局层退回默认居中策略。
pub(crate) fn primary_work_area() -> Option<WindowWorkArea> {
    xy_reader_platform::primary_work_area().map(to_window_work_area)
}

/// 全部显示器物理工作区矩形，用于启动位置可见性校验。
pub(crate) fn work_areas() -> Vec<(i32, i32, u32, u32)> {
    xy_reader_platform::work_areas()
        .into_iter()
        .map(|area| (area.x, area.y, area.width, area.height))
        .collect()
}

fn to_window_work_area(area: xy_reader_platform::WorkArea) -> WindowWorkArea {
    let (x, y, width, height) = area.logical();
    WindowWorkArea::from_metrics(x, y, width, height, area.scale_factor)
}
