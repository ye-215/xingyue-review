//! 桌面显示器工作区（XY-PLAN-026 §3.2）。
//!
//! `cfg(target_os)` 仅在本平台层出现；桌面壳只消费平台无关的 `WorkArea` 数据。
//! 坐标与宽高为物理像素，`scale_factor` 为该显示器 DPI/96；非 Windows 或查询失败返回空/None。

/// 单个显示器工作区（排除任务栏），物理像素坐标 + 显示器缩放。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
}

impl WorkArea {
    /// 逻辑像素坐标与尺寸（供桌面壳做布局/居中计算）。
    pub fn logical(&self) -> (f32, f32, f32, f32) {
        let scale = if self.scale_factor.is_finite() && self.scale_factor > 0.0 {
            self.scale_factor
        } else {
            1.0
        };
        (
            self.x as f32 / scale,
            self.y as f32 / scale,
            self.width as f32 / scale,
            self.height as f32 / scale,
        )
    }
}

/// 主显示器工作区；查询失败或非 Windows 返回 `None`（上层降级默认窗口尺寸）。
pub fn primary_work_area() -> Option<WorkArea> {
    #[cfg(windows)]
    {
        windows_impl::primary_work_area()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// 所有显示器工作区；查询失败或非 Windows 返回空列表。
pub fn work_areas() -> Vec<WorkArea> {
    #[cfg(windows)]
    {
        windows_impl::work_areas()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// 由 `GetMonitorInfoW` 得到的物理矩形与 DPI 构造工作区；便于在非 Windows 单测验证换算规则。
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn work_area_from_rect(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    dpi: u32,
) -> Option<WorkArea> {
    let width = right.checked_sub(left)?;
    let height = bottom.checked_sub(top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let dpi = if dpi == 0 { 96 } else { dpi };
    Some(WorkArea {
        x: left,
        y: top,
        width: width as u32,
        height: height as u32,
        scale_factor: dpi as f32 / 96.0,
    })
}

#[cfg(windows)]
mod windows_impl {
    use super::{work_area_from_rect, WorkArea};
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{LPARAM, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint, HDC, HMONITOR, MONITORINFO,
        MONITOR_DEFAULTTOPRIMARY,
    };
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

    fn query_work_area(hmonitor: HMONITOR) -> Option<WorkArea> {
        if hmonitor.is_null() {
            return None;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` 为有效的 MONITORINFO 且 cbSize 已初始化；hmonitor 由 Win32 返回。
        if unsafe { GetMonitorInfoW(hmonitor, &mut info) } == 0 {
            return None;
        }
        let mut dpi_x: u32 = 0;
        let mut dpi_y: u32 = 0;
        // SAFETY: 输出指针有效；失败时以 96 DPI（缩放 1.0）降级。
        let status =
            unsafe { GetDpiForMonitor(hmonitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
        let dpi = if status >= 0 && dpi_x > 0 { dpi_x } else { 96 };
        work_area_from_rect(
            info.rcWork.left,
            info.rcWork.top,
            info.rcWork.right,
            info.rcWork.bottom,
            dpi,
        )
    }

    pub(super) fn primary_work_area() -> Option<WorkArea> {
        let point = POINT { x: 0, y: 0 };
        // SAFETY: 纯查询 Win32 显示器句柄。
        let hmonitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTOPRIMARY) };
        query_work_area(hmonitor)
    }

    unsafe extern "system" fn collect_monitor(
        hmonitor: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        // SAFETY: lparam 来自下面的 `&mut Vec<HMONITOR>`，在调用期间有效。
        let monitors = &mut *(lparam as *mut Vec<HMONITOR>);
        if !hmonitor.is_null() {
            monitors.push(hmonitor);
        }
        1
    }

    pub(super) fn work_areas() -> Vec<WorkArea> {
        let mut monitors: Vec<HMONITOR> = Vec::new();
        // SAFETY: 回调与 lparam 生命周期覆盖整个 EnumDisplayMonitors 调用。
        unsafe {
            EnumDisplayMonitors(
                std::ptr::null_mut(),
                std::ptr::null(),
                Some(collect_monitor),
                (&mut monitors as *mut Vec<HMONITOR>) as LPARAM,
            );
        }
        monitors.into_iter().filter_map(query_work_area).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_area_from_rect_validates_and_converts_dpi() {
        let area = work_area_from_rect(0, 0, 1920, 1032, 120).expect("valid rect");
        assert_eq!(area.width, 1920);
        assert_eq!(area.height, 1032);
        assert!((area.scale_factor - 1.25).abs() < f32::EPSILON);
        assert_eq!(area.logical(), (0.0, 0.0, 1536.0, 825.6));
        assert!(work_area_from_rect(10, 10, 10, 20, 96).is_none());
        assert_eq!(
            work_area_from_rect(0, 0, 100, 100, 0).unwrap().scale_factor,
            1.0
        );
    }
}
