//! 窗口尺寸类别与布局常量（XY-DESIGN-005 §1）。
//!
//! LayoutClass 只在平台 Shell 计算并作为根属性传入 Slint；不进入共享 Feature。

pub(crate) const DESKTOP_DEFAULT_WIDTH: f32 = 1280.0;
pub(crate) const DESKTOP_DEFAULT_HEIGHT: f32 = 800.0;
pub(crate) const DESKTOP_MIN_WIDTH: f32 = 720.0;
pub(crate) const DESKTOP_MIN_HEIGHT: f32 = 520.0;
pub(crate) const DESKTOP_MAX_WIDTH: f32 = 7680.0;
pub(crate) const DESKTOP_MAX_HEIGHT: f32 = 4320.0;

#[allow(dead_code)]
pub(crate) const RAIL_WIDTH: f32 = 80.0;
#[allow(dead_code)]
pub(crate) const SIDEBAR_WIDTH: f32 = 248.0;
#[allow(dead_code)]
pub(crate) const BOTTOM_NAV_HEIGHT: f32 = 64.0;
pub(crate) const READER_MAX_WIDTH: f32 = 720.0;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoints_match_design_doc() {
        assert_eq!(LayoutClass::from_width(599.0), LayoutClass::Compact);
        assert_eq!(LayoutClass::from_width(600.0), LayoutClass::Medium);
        assert_eq!(LayoutClass::from_width(839.0), LayoutClass::Medium);
        assert_eq!(LayoutClass::from_width(840.0), LayoutClass::Expanded);
        assert_eq!(LayoutClass::from_width(1199.0), LayoutClass::Expanded);
        assert_eq!(LayoutClass::from_width(1200.0), LayoutClass::Large);
        assert_eq!(LayoutClass::from_width(1599.0), LayoutClass::Large);
        assert_eq!(LayoutClass::from_width(1600.0), LayoutClass::ExtraLarge);
    }

    #[test]
    fn reader_viewport_caps_desktop_content_width() {
        assert_eq!(reader_viewport_size(420.0, 760.0), (420.0, 676.0));
        assert_eq!(reader_viewport_size(1280.0, 800.0), (768.0, 716.0));
        assert_eq!(reader_viewport_size(1280.0, 800.0), (768.0, 716.0));
        assert_eq!(reader_viewport_size(300.0, 100.0), (320.0, 220.0));
    }
}
