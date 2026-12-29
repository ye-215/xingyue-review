//! 窗口尺寸类别、窗口工作区适配与阅读视口常量（XY-DESIGN-005 §1、§8；XY-PLAN-026 §3/§5）。
//!
//! LayoutClass 只在平台 Shell 计算并作为根属性传入 Slint；不进入共享 Feature。
//! 这里的窗口/视口计算均为纯函数，平台工作区由 `xy-reader-platform` 查询后传入。

pub(crate) const DESKTOP_DEFAULT_WIDTH: f32 = 1050.0;
pub(crate) const DESKTOP_DEFAULT_HEIGHT: f32 = 660.0;
pub(crate) const DESKTOP_MIN_WIDTH: f32 = 720.0;
pub(crate) const DESKTOP_MIN_HEIGHT: f32 = 520.0;
pub(crate) const DESKTOP_MAX_WIDTH: f32 = 7680.0;
pub(crate) const DESKTOP_MAX_HEIGHT: f32 = 4320.0;

/// 首次/恢复窗口不超过当前显示器工作区的比例（扣除任务栏后）。
pub(crate) const WINDOW_WORK_AREA_RATIO: f32 = 0.90;
/// 保存位置至少需与某显示器工作区相交的物理像素，避免窗口完全在屏外。
pub(crate) const WINDOW_VISIBLE_MIN_WIDTH: i32 = 120;
pub(crate) const WINDOW_VISIBLE_MIN_HEIGHT: i32 = 48;
/// `window-state.conf` 版本；v1 无版本字段。
pub(crate) const WINDOW_STATE_VERSION: i32 = 2;

#[allow(dead_code)]
pub(crate) const RAIL_WIDTH: f32 = 80.0;
#[allow(dead_code)]
pub(crate) const SIDEBAR_WIDTH: f32 = 248.0;
#[allow(dead_code)]
pub(crate) const BOTTOM_NAV_HEIGHT: f32 = 64.0;
pub(crate) const READER_MAX_WIDTH: f32 = 720.0;
/// 双页每页视口宽上限（含排版边距）。
pub(crate) const READER_DOUBLE_PAGE_MAX_WIDTH: f32 = 620.0;
/// 双页对开总宽上限：2*620 + 28。
pub(crate) const READER_SPREAD_MAX_WIDTH: f32 = 1268.0;
/// 双页页缝/间距（逻辑像素）。
pub(crate) const READER_SPREAD_GAP: f32 = 28.0;
/// 双页左右外边距（逻辑像素）。
pub(crate) const READER_SPREAD_SIDE_MARGIN: f32 = 24.0;
/// 低于此窗口宽时双页临时按单页显示（保存偏好不改）。
pub(crate) const READER_DOUBLE_MIN_WINDOW_WIDTH: f32 = 840.0;

/// 当前设置与窗口宽下是否实际以双页显示（视图模式=双页、非滚动、窗口宽≥840）。
pub(crate) fn reader_double_active(
    window_width: f32,
    view_mode: xy_reader_model::ReaderViewMode,
    page_turn_mode: xy_reader_model::PageTurnMode,
) -> bool {
    view_mode == xy_reader_model::ReaderViewMode::Double
        && page_turn_mode != xy_reader_model::PageTurnMode::Scroll
        && window_width >= READER_DOUBLE_MIN_WINDOW_WIDTH
}

/// 按 ReaderSettings 的视图/翻页模式计算排版视口与是否实际双页。
pub(crate) fn reader_viewport_for_settings(
    window_width: f32,
    window_height: f32,
    view_mode: xy_reader_model::ReaderViewMode,
    page_turn_mode: xy_reader_model::PageTurnMode,
) -> ((f32, f32), bool) {
    let double_active = reader_double_active(window_width, view_mode, page_turn_mode);
    (
        reader_viewport_for_view(double_active, window_width, window_height),
        double_active,
    )
}

/// 平台工作区转逻辑坐标后的表示；`scale_factor` 用于逻辑↔物理居中换算。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WindowWorkArea {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub scale_factor: f32,
}

impl WindowWorkArea {
    pub(crate) fn from_metrics(x: f32, y: f32, width: f32, height: f32, scale_factor: f32) -> Self {
        let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
        Self {
            x,
            y,
            width,
            height,
            scale_factor: scale,
        }
    }
}

/// 首次启动或旧默认迁移后的窗口 placement：逻辑宽高 + 可选物理坐标（仅平台提供工作区时居中）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WindowPlacement {
    pub width: f32,
    pub height: f32,
    pub position: Option<(i32, i32)>,
}

/// M3 Window Size Class；按窗口有效宽度判定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LayoutClass {
    Compact,
    Medium,
    Expanded,
    Large,
    ExtraLarge,
}

impl LayoutClass {
    pub(crate) fn from_width(width: f32) -> Self {
        if width < 600.0 {
            Self::Compact
        } else if width < 840.0 {
            Self::Medium
        } else if width < 1200.0 {
            Self::Expanded
        } else if width < 1600.0 {
            Self::Large
        } else {
            Self::ExtraLarge
        }
    }

    pub(crate) fn code(self) -> i32 {
        match self {
            Self::Compact => 0,
            Self::Medium => 1,
            Self::Expanded => 2,
            Self::Large => 3,
            Self::ExtraLarge => 4,
        }
    }
}

/// 阅读页正文列的最大视口宽（含左右边距）；与 ReaderPage 的 720px 内容列对齐。
pub(crate) fn reader_viewport_size(window_width: f32, window_height: f32) -> (f32, f32) {
    let viewport_width = window_width.clamp(320.0, READER_MAX_WIDTH + 48.0);
    let viewport_height = (window_height - 84.0).max(220.0);
    (viewport_width, viewport_height)
}

/// 双页视图单页排版视口（含左右边距）；公式见 XY-PLAN-026 §5.3.2。
pub(crate) fn reader_spread_viewport_size(window_width: f32, window_height: f32) -> (f32, f32) {
    let total_avail = (window_width - 2.0 * READER_SPREAD_SIDE_MARGIN).min(READER_SPREAD_MAX_WIDTH);
    let page_width = ((total_avail - READER_SPREAD_GAP) / 2.0)
        .floor()
        .clamp(320.0, READER_DOUBLE_PAGE_MAX_WIDTH);
    let page_height = (window_height - 84.0).max(220.0);
    (page_width, page_height)
}

/// 按视图模式与实际窗口宽选择排版视口；`double_active` 需包含窄宽回退判定。
pub(crate) fn reader_viewport_for_view(
    double_active: bool,
    window_width: f32,
    window_height: f32,
) -> (f32, f32) {
    if double_active && window_width >= READER_DOUBLE_MIN_WINDOW_WIDTH {
        reader_spread_viewport_size(window_width, window_height)
    } else {
        reader_viewport_size(window_width, window_height)
    }
}

fn work_limited_size(work: WindowWorkArea) -> (f32, f32) {
    let max_w = (work.width * WINDOW_WORK_AREA_RATIO).floor().max(1.0);
    let max_h = (work.height * WINDOW_WORK_AREA_RATIO).floor().max(1.0);
    let min_w = DESKTOP_MIN_WIDTH.min(work.width);
    let min_h = DESKTOP_MIN_HEIGHT.min(work.height);
    let w = if max_w >= min_w {
        DESKTOP_DEFAULT_WIDTH.min(max_w).max(min_w)
    } else {
        max_w
    };
    let h = if max_h >= min_h {
        DESKTOP_DEFAULT_HEIGHT.min(max_h).max(min_h)
    } else {
        max_h
    };
    (w, h)
}

pub(crate) fn center_in_work_area(work: WindowWorkArea, width: f32, height: f32) -> (i32, i32) {
    let scale = work.scale_factor.max(0.1);
    let phys_x = (work.x * scale).round() as i32;
    let phys_y = (work.y * scale).round() as i32;
    let phys_w = (work.width * scale).round() as i32;
    let phys_h = (work.height * scale).round() as i32;
    let window_w = (width * scale).round() as i32;
    let window_h = (height * scale).round() as i32;
    (
        phys_x + (phys_w - window_w) / 2,
        phys_y + (phys_h - window_h) / 2,
    )
}

/// 首次启动 placement：默认 1050×660，按工作区 90% 收缩并居中；无工作区时降级默认尺寸不居中。
pub(crate) fn initial_window_placement(work: Option<WindowWorkArea>) -> WindowPlacement {
    if let Some(work) = work {
        let (width, height) = work_limited_size(work);
        let position = Some(center_in_work_area(work, width, height));
        WindowPlacement {
            width,
            height,
            position,
        }
    } else {
        WindowPlacement {
            width: DESKTOP_DEFAULT_WIDTH,
            height: DESKTOP_DEFAULT_HEIGHT,
            position: None,
        }
    }
}

/// 恢复用户保存尺寸时按工作区 90% 收缩并维持最小尺寸（极小屏允许低于常规最小以不出屏）。
pub(crate) fn clamp_window_size_to_work_area(
    width: f32,
    height: f32,
    work: Option<WindowWorkArea>,
) -> (f32, f32) {
    if let Some(work) = work {
        let max_w = (work.width * WINDOW_WORK_AREA_RATIO).floor().max(1.0);
        let max_h = (work.height * WINDOW_WORK_AREA_RATIO).floor().max(1.0);
        let min_w = DESKTOP_MIN_WIDTH.min(work.width).min(max_w);
        let min_h = DESKTOP_MIN_HEIGHT.min(work.height).min(max_h);
        (width.clamp(min_w, max_w), height.clamp(min_h, max_h))
    } else {
        (
            width.clamp(DESKTOP_MIN_WIDTH, DESKTOP_MAX_WIDTH),
            height.clamp(DESKTOP_MIN_HEIGHT, DESKTOP_MAX_HEIGHT),
        )
    }
}

/// v1 旧默认尺寸（1280×800）±2% 判定；用于判断是否属于“未自定义的旧默认”。
pub(crate) fn is_legacy_default_window_size(width: f32, height: f32) -> bool {
    let tolerance_w = 1280.0 * 0.02;
    let tolerance_h = 800.0 * 0.02;
    (width - 1280.0).abs() <= tolerance_w && (height - 800.0).abs() <= tolerance_h
}

/// 保存的物理窗口矩形是否至少有一部分（≥120×48 物理像素）落在任一显示器工作区内。
pub(crate) fn window_position_visible(
    position: (i32, i32),
    width_logical: f32,
    height_logical: f32,
    scale_factor: f32,
    work_areas: &[(i32, i32, u32, u32)],
) -> bool {
    if work_areas.is_empty() {
        return false;
    }
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    let w = (width_logical * scale).round().max(1.0) as i32;
    let h = (height_logical * scale).round().max(1.0) as i32;
    let (x1, y1) = position;
    let x2 = x1.saturating_add(w);
    let y2 = y1.saturating_add(h);
    work_areas.iter().any(|&(ax, ay, aw, ah)| {
        let aw = aw as i32;
        let ah = ah as i32;
        let ix = (x2.min(ax.saturating_add(aw)) - x1.max(ax)).max(0);
        let iy = (y2.min(ay.saturating_add(ah)) - y1.max(ay)).max(0);
        ix >= WINDOW_VISIBLE_MIN_WIDTH.min(aw) && iy >= WINDOW_VISIBLE_MIN_HEIGHT.min(ah)
    })
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
