//! 窗口状态持久化与首次 placement 解析（XY-PLAN-026）：v2 状态、v1 迁移、工作区 clamp 与居中。

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use slint::ComponentHandle;

use crate::layout::{
    center_in_work_area, clamp_window_size_to_work_area, initial_window_placement,
    is_legacy_default_window_size, window_position_visible, LayoutClass, WindowWorkArea,
    DESKTOP_DEFAULT_HEIGHT, DESKTOP_DEFAULT_WIDTH, DESKTOP_MAX_HEIGHT, DESKTOP_MAX_WIDTH,
    DESKTOP_MIN_HEIGHT, DESKTOP_MIN_WIDTH, WINDOW_STATE_VERSION,
};
use crate::navigation::{DetailOrigin, Route};
use crate::ReaderSliceWindow;

const WINDOW_STATE_FILE: &str = "window-state.conf";

/// 关闭时持久化、启动时恢复的最小导航描述（XY-DESIGN-005 §3.3；W1-P0-07）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SavedNavigation {
    pub route: i32,
    pub book_id: Option<String>,
    pub detail_key: Option<String>,
    pub detail_book_id: Option<String>,
    pub detail_origin: Option<DetailOrigin>,
    pub sub_source_id: Option<String>,
    pub sub_article_id: Option<String>,
    pub explore_source_id: Option<String>,
    pub explore_category_key: Option<String>,
    pub shelf_group_code: Option<String>,
}

#[derive(Debug, Clone)]
pub(super) struct WindowMemoryState {
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) maximized: bool,
    pub(super) last_normal_width: f32,
    pub(super) last_normal_height: f32,
    /// 最近一次普通窗口的物理坐标（仅平台提供工作区并成功居中/校验时存在）。
    pub(super) position: Option<(i32, i32)>,
    /// 保存位置时窗口的显示器缩放。
    pub(super) scale_factor: f32,
    pub(super) saved_navigation: SavedNavigation,
}

/// 窗口尺寸/最大化/位置状态的可共享句柄；只由 Shell 读写。
#[derive(Debug, Clone)]
pub(crate) struct WindowMemory {
    pub(super) inner: Rc<RefCell<WindowMemoryState>>,
}

impl WindowMemory {
    pub(crate) fn width(&self) -> f32 {
        self.inner.borrow().width
    }

    pub(crate) fn height(&self) -> f32 {
        self.inner.borrow().height
    }

    pub(crate) fn is_maximized(&self) -> bool {
        self.inner.borrow().maximized
    }

    pub(crate) fn saved_navigation(&self) -> SavedNavigation {
        self.inner.borrow().saved_navigation.clone()
    }

    pub(crate) fn position(&self) -> Option<(i32, i32)> {
        self.inner.borrow().position
    }
}

/// 启动时解析出的 `window-state.conf` 原始值（v1 无版本/位置，v2 增加位置与缩放）。
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct ParsedWindowMemory {
    pub(super) saved_navigation: SavedNavigation,
    version: Option<i32>,
    width: Option<f32>,
    height: Option<f32>,
    x: Option<i32>,
    y: Option<i32>,
    scale_factor: Option<f32>,
    maximized: bool,
}

pub(super) fn parse_window_memory(content: &str) -> ParsedWindowMemory {
    let mut parsed = ParsedWindowMemory {
        saved_navigation: SavedNavigation {
            route: Route::Shelf.code(),
            ..Default::default()
        },
        ..Default::default()
    };
    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "version" => parsed.version = value.parse::<i32>().ok(),
            "width" => parsed.width = value.parse::<f32>().ok(),
            "height" => parsed.height = value.parse::<f32>().ok(),
            "x" => parsed.x = value.parse::<i32>().ok(),
            "y" => parsed.y = value.parse::<i32>().ok(),
            "scale_factor" => parsed.scale_factor = value.parse::<f32>().ok(),
            "maximized" => parsed.maximized = value == "true",
            "route" => {
                if let Ok(code) = value.parse::<i32>() {
                    if Route::from_code(code).is_some() {
                        parsed.saved_navigation.route = code;
                    }
                }
            }
            "book_id" if !value.is_empty() => {
                parsed.saved_navigation.book_id = Some(value.to_string());
            }
            "detail_key" if !value.is_empty() => {
                parsed.saved_navigation.detail_key = Some(value.to_string());
            }
            "detail_book_id" if !value.is_empty() => {
                parsed.saved_navigation.detail_book_id = Some(value.to_string());
            }
            "detail_origin" => {
                parsed.saved_navigation.detail_origin = match value {
                    "0" => Some(DetailOrigin::Search),
                    "1" => Some(DetailOrigin::Home),
                    "2" => Some(DetailOrigin::Other),
                    "3" => Some(DetailOrigin::Bookshelf),
                    "4" => Some(DetailOrigin::Discover),
                    _ => None,
                };
            }
            "sub_source_id" if !value.is_empty() => {
                parsed.saved_navigation.sub_source_id = Some(value.to_string());
            }
            "sub_article_id" if !value.is_empty() => {
                parsed.saved_navigation.sub_article_id = Some(value.to_string());
            }
            "explore_source_id" if !value.is_empty() => {
                parsed.saved_navigation.explore_source_id = Some(value.to_string());
            }
            "explore_category_key" if !value.is_empty() => {
                parsed.saved_navigation.explore_category_key = Some(value.to_string());
            }
            "shelf_group_code" if !value.is_empty() => {
                parsed.saved_navigation.shelf_group_code = Some(value.to_string());
            }
            _ => {}
        }
    }
    parsed
}

/// 根据解析值、主显示器工作区与全部工作区物理矩形解析最终启动状态（纯逻辑，便于测试）。
fn resolve_startup_memory(
    parsed: ParsedWindowMemory,
    primary_work: Option<WindowWorkArea>,
    all_work_areas: &[(i32, i32, u32, u32)],
) -> (f32, f32, Option<(i32, i32)>, f32) {
    let primary_scale = primary_work.map(|work| work.scale_factor).unwrap_or(1.0);
    let centered = |width: f32, height: f32, scale: f32| {
        let position = primary_work.map(|work| center_in_work_area(work, width, height));
        (position, scale)
    };
    let has_saved_size = parsed.width.is_some() && parsed.height.is_some();
    if !has_saved_size {
        let placement = initial_window_placement(primary_work);
        return (
            placement.width,
            placement.height,
            placement.position,
            primary_scale,
        );
    }
    let raw_width = parsed.width.unwrap_or(DESKTOP_DEFAULT_WIDTH);
    let raw_height = parsed.height.unwrap_or(DESKTOP_DEFAULT_HEIGHT);
    let legacy = parsed.version.unwrap_or(1) < WINDOW_STATE_VERSION;

    // v1 旧默认（1280×800 ±2%）视为未自定义，迁移到新默认并居中。
    if legacy && is_legacy_default_window_size(raw_width, raw_height) {
        let placement = initial_window_placement(primary_work);
        return (
            placement.width,
            placement.height,
            placement.position,
            primary_scale,
        );
    }

    let (width, height) = clamp_window_size_to_work_area(raw_width, raw_height, primary_work);
    let saved_scale = parsed
        .scale_factor
        .filter(|scale| scale.is_finite() && *scale > 0.0)
        .unwrap_or(primary_scale);

    // 仅 v2 恢复位置；v1 自定义尺寸无位置，居中即可。
    let position = match (legacy, parsed.x, parsed.y) {
        (false, Some(x), Some(y)) => {
            if window_position_visible((x, y), width, height, saved_scale, all_work_areas) {
                Some((x, y))
            } else {
                centered(width, height, primary_scale).0
            }
        }
        _ => centered(width, height, primary_scale).0,
    };
    (width, height, position, saved_scale)
}

pub(crate) fn load_window_memory(data_dir: &Path) -> WindowMemory {
    let path = data_dir.join(WINDOW_STATE_FILE);
    let parsed = std::fs::read_to_string(&path)
        .map(|content| parse_window_memory(&content))
        .unwrap_or_default();
    let primary_work = crate::composition::primary_work_area();
    let all_work_areas = crate::composition::work_areas();
    let (width, height, position, scale_factor) =
        resolve_startup_memory(parsed.clone(), primary_work, &all_work_areas);
    let maximized = parsed.maximized;
    WindowMemory {
        inner: Rc::new(RefCell::new(WindowMemoryState {
            width,
            height,
            maximized,
            last_normal_width: width,
            last_normal_height: height,
            position,
            scale_factor,
            saved_navigation: parsed.saved_navigation,
        })),
    }
}

fn clamp_window_size(width: f32, height: f32) -> (f32, f32) {
    (
        width.clamp(DESKTOP_MIN_WIDTH, DESKTOP_MAX_WIDTH),
        height.clamp(DESKTOP_MIN_HEIGHT, DESKTOP_MAX_HEIGHT),
    )
}

pub(crate) fn logical_window_size(window: &ReaderSliceWindow) -> (f32, f32) {
    let physical = window.window().size();
    let scale_factor = window.window().scale_factor().max(0.1);
    let logical = physical.to_logical(scale_factor);
    // 观察器记录用户实际尺寸；clamp 只保留安全上限/下限，不改变已按工作区收缩的结果。
    clamp_window_size(logical.width, logical.height)
}

fn window_state_path(data_dir: &Path) -> PathBuf {
    data_dir.join(WINDOW_STATE_FILE)
}

pub(super) fn persist_window_memory(
    window: &ReaderSliceWindow,
    memory: &WindowMemory,
    data_dir: &Path,
    navigation: Option<&SavedNavigation>,
) {
    let maximized = window.window().is_maximized();
    let (width, height) = logical_window_size(window);
    let position = window.window().position();
    let scale_factor = window.window().scale_factor().max(0.1);
    let (saved_width, saved_height, saved_position, saved_scale) = {
        let mut state = memory.inner.borrow_mut();
        state.maximized = maximized;
        if maximized {
            (
                state.last_normal_width,
                state.last_normal_height,
                state.position,
                state.scale_factor,
            )
        } else {
            state.width = width;
            state.height = height;
            state.last_normal_width = width;
            state.last_normal_height = height;
            let position = Some((position.x, position.y));
            state.position = position;
            state.scale_factor = scale_factor;
            (width, height, position, scale_factor)
        }
    };
    let mut content = format!(
        "version={WINDOW_STATE_VERSION}\nwidth={saved_width:.0}\nheight={saved_height:.0}\n"
    );
    if let Some((x, y)) = saved_position {
        content.push_str(&format!("x={x}\ny={y}\n"));
    }
    content.push_str(&format!(
        "scale_factor={saved_scale:.2}\nmaximized={maximized}\n"
    ));
    if let Some(navigation) = navigation {
        content.push_str(&format!("route={}\n", navigation.route));
        if let Some(book_id) = navigation.book_id.as_deref() {
            content.push_str(&format!("book_id={book_id}\n"));
        }
        if let Some(detail_key) = navigation.detail_key.as_deref() {
            content.push_str(&format!("detail_key={detail_key}\n"));
        }
        if let Some(detail_book_id) = navigation.detail_book_id.as_deref() {
            content.push_str(&format!("detail_book_id={detail_book_id}\n"));
        }
        if let Some(origin) = navigation.detail_origin {
            let code = match origin {
                DetailOrigin::Search => 0,
                DetailOrigin::Home => 1,
                DetailOrigin::Other => 2,
                DetailOrigin::Bookshelf => 3,
                DetailOrigin::Discover => 4,
            };
            content.push_str(&format!("detail_origin={code}\n"));
        }
        if let Some(source_id) = navigation.sub_source_id.as_deref() {
            content.push_str(&format!("sub_source_id={source_id}\n"));
        }
        if let Some(article_id) = navigation.sub_article_id.as_deref() {
            content.push_str(&format!("sub_article_id={article_id}\n"));
        }
        if let Some(source_id) = navigation.explore_source_id.as_deref() {
            content.push_str(&format!("explore_source_id={source_id}\n"));
        }
        if let Some(category_key) = navigation.explore_category_key.as_deref() {
            content.push_str(&format!("explore_category_key={category_key}\n"));
        }
        if let Some(group_code) = navigation.shelf_group_code.as_deref() {
            content.push_str(&format!("shelf_group_code={group_code}\n"));
        }
        memory.inner.borrow_mut().saved_navigation = navigation.clone();
    }
    if let Err(error) = std::fs::write(window_state_path(data_dir), content) {
        crate::log_warn!("保存窗口状态失败：{error}");
    }
}

pub(crate) fn create_window(
    layout_class: LayoutClass,
    memory: &WindowMemory,
) -> Result<ReaderSliceWindow, String> {
    let window = ReaderSliceWindow::new().map_err(|error| error.to_string())?;
    window.set_layout_class(layout_class.code());
    let (width, height) = clamp_window_size(memory.width(), memory.height());
    window
        .window()
        .set_size(slint::LogicalSize::new(width, height));
    if let Some((x, y)) = memory.position() {
        window
            .window()
            .set_position(slint::WindowPosition::Physical(
                slint::PhysicalPosition::new(x, y),
            ));
    }
    Ok(window)
}

/// 测试辅助：解析启动状态（不触碰平台/窗口）。
#[cfg(test)]
pub(super) fn resolve_startup_from_content(
    content: &str,
    primary_work: Option<WindowWorkArea>,
    all_work_areas: &[(i32, i32, u32, u32)],
) -> (f32, f32, Option<(i32, i32)>, f32, bool) {
    let parsed = parse_window_memory(content);
    let maximized = parsed.maximized;
    let (w, h, pos, scale) = resolve_startup_memory(parsed, primary_work, all_work_areas);
    (w, h, pos, scale, maximized)
}
