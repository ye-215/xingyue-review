//! 窗口创建、尺寸记忆、快捷键与生命周期（XY-ARCH-007 §2.6 / XY-DESIGN-005 §1、§3）。
//!
//! 尺寸类别由 Shell 依据窗口有效宽度计算；窗口状态写入数据目录，业务 Feature 不感知窗口。

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use slint::ComponentHandle;

use crate::layout::{
    reader_viewport_size, LayoutClass, DESKTOP_DEFAULT_HEIGHT, DESKTOP_DEFAULT_WIDTH,
    DESKTOP_MAX_HEIGHT, DESKTOP_MAX_WIDTH, DESKTOP_MIN_HEIGHT, DESKTOP_MIN_WIDTH,
};
use crate::navigation::{DetailOrigin, Route};
use crate::ui_model::WindowUiExt;
use crate::{AppState, ExploreUi, ReaderSliceWindow};

const WINDOW_STATE_FILE: &str = "window-state.conf";
const OBSERVER_INTERVAL_MS: u64 = 100;
const STABLE_TICKS_BEFORE_REFLOW: u32 = 3;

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
struct WindowMemoryState {
    width: f32,
    height: f32,
    maximized: bool,
    last_normal_width: f32,
    last_normal_height: f32,
    applied_viewport: (f32, f32),
    saved_navigation: SavedNavigation,
}

/// 窗口尺寸/最大化状态的可共享句柄；只由 Shell 读写。
#[derive(Debug, Clone)]
pub(crate) struct WindowMemory {
    inner: Rc<RefCell<WindowMemoryState>>,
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
}

pub(crate) fn load_window_memory(data_dir: &Path) -> WindowMemory {
    let mut width = DESKTOP_DEFAULT_WIDTH;
    let mut height = DESKTOP_DEFAULT_HEIGHT;
    let mut maximized = false;
    let mut saved_navigation = SavedNavigation {
        route: Route::Shelf.code(),
        ..Default::default()
    };
    let path = data_dir.join(WINDOW_STATE_FILE);
    if let Ok(content) = std::fs::read_to_string(&path) {
        for line in content.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "width" => {
                    if let Ok(parsed) = value.parse::<f32>() {
                        width = parsed;
                    }
                }
                "height" => {
                    if let Ok(parsed) = value.parse::<f32>() {
                        height = parsed;
                    }
                }
                "maximized" => maximized = value == "true",
                "route" => {
                    if let Ok(code) = value.parse::<i32>() {
                        if Route::from_code(code).is_some() {
                            saved_navigation.route = code;
                        }
                    }
                }
                "book_id" if !value.is_empty() => {
                    saved_navigation.book_id = Some(value.to_string());
                }
                "detail_key" if !value.is_empty() => {
                    saved_navigation.detail_key = Some(value.to_string());
                }
                "detail_book_id" if !value.is_empty() => {
                    saved_navigation.detail_book_id = Some(value.to_string());
                }
                "detail_origin" => {
                    saved_navigation.detail_origin = match value {
                        "0" => Some(DetailOrigin::Search),
                        "1" => Some(DetailOrigin::Home),
                        "2" => Some(DetailOrigin::Other),
                        "3" => Some(DetailOrigin::Bookshelf),
                        "4" => Some(DetailOrigin::Discover),
                        _ => None,
                    };
                }
                "sub_source_id" if !value.is_empty() => {
                    saved_navigation.sub_source_id = Some(value.to_string());
                }
                "sub_article_id" if !value.is_empty() => {
                    saved_navigation.sub_article_id = Some(value.to_string());
                }
                "explore_source_id" if !value.is_empty() => {
                    saved_navigation.explore_source_id = Some(value.to_string());
                }
                "explore_category_key" if !value.is_empty() => {
                    saved_navigation.explore_category_key = Some(value.to_string());
                }
                "shelf_group_code" if !value.is_empty() => {
                    saved_navigation.shelf_group_code = Some(value.to_string());
                }
                _ => {}
            }
        }
    }
    let (width, height) = clamp_window_size(width, height);
    WindowMemory {
        inner: Rc::new(RefCell::new(WindowMemoryState {
            width,
            height,
            maximized,
            last_normal_width: width,
            last_normal_height: height,
            applied_viewport: (0.0, 0.0),
            saved_navigation,
        })),
    }
}

fn clamp_window_size(width: f32, height: f32) -> (f32, f32) {
    (
        width.clamp(DESKTOP_MIN_WIDTH, DESKTOP_MAX_WIDTH),
        height.clamp(DESKTOP_MIN_HEIGHT, DESKTOP_MAX_HEIGHT),
    )
}

fn logical_window_size(window: &ReaderSliceWindow) -> (f32, f32) {
    let physical = window.window().size();
    let scale_factor = window.window().scale_factor().max(0.1);
    let logical = physical.to_logical(scale_factor);
    clamp_window_size(logical.width, logical.height)
}

fn window_state_path(data_dir: &Path) -> PathBuf {
    data_dir.join(WINDOW_STATE_FILE)
}

fn persist_window_memory(
    window: &ReaderSliceWindow,
    memory: &WindowMemory,
    data_dir: &Path,
    navigation: Option<&SavedNavigation>,
) {
    let maximized = window.window().is_maximized();
    let (width, height) = logical_window_size(window);
    let (saved_width, saved_height) = {
        let mut state = memory.inner.borrow_mut();
        state.maximized = maximized;
        if maximized {
            (state.last_normal_width, state.last_normal_height)
        } else {
            state.width = width;
            state.height = height;
            state.last_normal_width = width;
            state.last_normal_height = height;
            (width, height)
        }
    };
    let mut content =
        format!("width={saved_width:.0}\nheight={saved_height:.0}\nmaximized={maximized}\n");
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
        eprintln!("保存窗口状态失败：{error}");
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
    Ok(window)
}

/// 观察窗口尺寸：更新 LayoutClass、尺寸/最大化记忆，并在尺寸稳定后重排阅读视口。
pub(crate) fn install_window_observer(
    state: Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    memory: &WindowMemory,
) -> slint::Timer {
    let timer = slint::Timer::default();
    let weak = window.as_weak();
    let memory = memory.clone();
    let mut last_size = logical_window_size(window);
    let mut stable_ticks = 0u32;
    // Slint 在窗口显示前的 set_maximized 不生效，需在事件循环首帧后向窗口管理器申请最大化。
    let mut pending_restore_maximized = memory.is_maximized();

    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(OBSERVER_INTERVAL_MS),
        move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if pending_restore_maximized {
                window.window().set_maximized(true);
                pending_restore_maximized = false;
                return;
            }
            let (width, height) = logical_window_size(&window);
            if (width - last_size.0).abs() > 0.5 || (height - last_size.1).abs() > 0.5 {
                last_size = (width, height);
                stable_ticks = 0;
            } else {
                stable_ticks = stable_ticks.saturating_add(1);
            }

            let maximized = window.window().is_maximized();
            {
                let mut inner = memory.inner.borrow_mut();
                inner.maximized = maximized;
                if !maximized {
                    inner.width = width;
                    inner.height = height;
                    inner.last_normal_width = width;
                    inner.last_normal_height = height;
                }
            }

            let layout_class = LayoutClass::from_width(width);
            if window.get_layout_class() != layout_class.code() {
                window.set_layout_class(layout_class.code());
                state.borrow_mut().layout_class = layout_class;
                crate::bindings::reconcile_route_for_layout(&state, &window);
            }

            if stable_ticks < STABLE_TICKS_BEFORE_REFLOW {
                return;
            }
            let viewport = reader_viewport_size(width, height);
            let should_reflow = {
                let inner = memory.inner.borrow();
                (inner.applied_viewport.0 - viewport.0).abs() > 1.0
                    || (inner.applied_viewport.1 - viewport.1).abs() > 1.0
            };
            if !should_reflow {
                return;
            }
            let updated = state
                .borrow_mut()
                .host
                .update_reader_viewport(viewport.0, viewport.1);
            memory.inner.borrow_mut().applied_viewport = viewport;
            if updated && window.get_current_route() == Route::Reader.code() {
                crate::bindings::refresh_after_action_reanchor(&state, &window);
            }
        },
    );
    timer
}

pub(crate) fn install_close_handler(
    state: Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    memory: WindowMemory,
    data_dir: PathBuf,
) {
    let weak = window.as_weak();
    window.window().on_close_requested(move || {
        let navigation = {
            let borrowed = state.borrow();
            let route = borrowed.routes.current();
            let (detail_key, detail_book_id, detail_origin) = if route == Route::BookDetail {
                (
                    borrowed.detail_key.clone(),
                    borrowed.detail_book_id.clone(),
                    borrowed.detail_origin,
                )
            } else {
                (None, None, None)
            };
            let (sub_source_id, sub_article_id) = match route {
                Route::SubscriptionSources
                | Route::SubscriptionArticles
                | Route::SubscriptionReader
                | Route::SubscriptionResource
                | Route::SubscriptionStage => (
                    borrowed
                        .host
                        .subscription()
                        .active_source_id()
                        .map(str::to_string),
                    borrowed.sub_active_article_id.clone(),
                ),
                _ => (None, None),
            };
            let (explore_source_id, explore_category_key) = (
                borrowed.host.explore().state().selected_source_id.clone(),
                borrowed
                    .host
                    .explore()
                    .state()
                    .selected_category_key
                    .clone(),
            );
            SavedNavigation {
                route: route.code(),
                book_id: borrowed.last_reader_book_id.clone(),
                detail_key,
                detail_book_id,
                detail_origin,
                sub_source_id,
                sub_article_id,
                explore_source_id,
                explore_category_key,
                shelf_group_code: if borrowed.active_group_code == "all" {
                    None
                } else {
                    Some(borrowed.active_group_code.clone())
                },
            }
        };
        if let Some(window) = weak.upgrade() {
            persist_window_memory(&window, &memory, &data_dir, Some(&navigation));
        }
        let result = {
            let mut borrowed = state.borrow_mut();
            let now = borrowed.host.now_ms();
            if matches!(
                borrowed.host.reader().status(),
                xy_reader_app::ReaderStatus::Ready
            ) {
                borrowed
                    .host
                    .reader_mut()
                    .on_app_background(now)
                    .map(|_| ())
            } else {
                borrowed.host.reader_mut().finish_session(now).map(|_| ())
            }
        };
        if let Err(error) = result {
            eprintln!("关闭前保存阅读状态失败：{error}");
        }
        slint::CloseRequestResponse::HideWindow
    });
}

fn navigate_back(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    if window.get_confirm_visible() {
        window.invoke_confirm_cancel();
        return;
    }
    let route = window.get_current_route();
    match route {
        0 => {
            if window.global::<crate::ShelfUi>().get_shelf_more_open() {
                window.global::<crate::ShelfUi>().set_shelf_more_open(false);
            } else if window.global::<crate::ShelfUi>().get_shelf_move_menu_open() {
                window.invoke_close_shelf_move_menu();
            } else if window.global::<crate::ShelfUi>().get_shelf_info_visible() {
                window.invoke_close_shelf_info();
            } else if window.global::<crate::ShelfUi>().get_shelf_selection_mode() {
                window.invoke_exit_shelf_selection();
            }
        }
        1 => {
            if window
                .global::<crate::ReaderUi>()
                .get_reader_source_pop_open()
            {
                window
                    .global::<crate::ReaderUi>()
                    .set_reader_source_pop_open(false);
            } else {
                window.invoke_reader_back();
            }
        }
        2 => {
            if window.get_search_detail() {
                window.invoke_close_detail();
            } else {
                window.invoke_close_search();
            }
        }
        3 => window.invoke_close_detail(),
        4 => {
            if window.get_show_source_editor() {
                window.invoke_cancel_source_edit();
            } else {
                window.invoke_close_sources();
            }
        }
        5 => {
            if window.global::<crate::SubscriptionUi>().get_sub_add_open() {
                window
                    .global::<crate::SubscriptionUi>()
                    .set_sub_add_open(false);
            } else {
                window.invoke_close_subscriptions();
            }
        }
        6 => window.invoke_back_to_subscriptions(),
        7 => window.invoke_close_subscription_reader(),
        16 => window
            .global::<crate::SubscriptionUi>()
            .invoke_close_subscription_resource(),
        17 => window
            .global::<crate::SubscriptionUi>()
            .invoke_close_subscription_stage(),
        8 => crate::bindings::back_home_view(state, window),
        9 => crate::bindings::back_bookmarks_view(state, window),
        10 => {
            if window.get_show_rule_editor() {
                window.invoke_cancel_rule_edit();
            } else {
                window.invoke_close_rules();
            }
        }
        11 => window.invoke_close_maintenance(),
        12 => window.invoke_close_import(),
        13 => {
            if window.global::<ExploreUi>().get_edit_visible() {
                window.global::<ExploreUi>().invoke_cancel_source_edit();
            } else {
                crate::bindings::close_discover_view(state, window);
            }
        }
        14 => window.global::<ExploreUi>().invoke_close_explore_books(),
        15 => {
            if !window
                .global::<crate::ShelfUi>()
                .get_book_groups_renaming_id()
                .is_empty()
            {
                window.invoke_cancel_rename_book_group();
            } else {
                window.invoke_back_to_book_groups();
            }
        }
        _ => {}
    }
}

/// Alt+Right：从前进栈恢复目标路由；恢复完成后保留尚未消费的前进项。
fn navigate_forward(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let target = state.borrow_mut().routes.take_forward();
    let Some(target) = target else {
        return;
    };
    // 多数打开动作会清空前进栈；这里先快照剩余前进项，动作结束后写回。
    let remaining = state.borrow().routes.forward_snapshot();
    let restore = |state: &Rc<RefCell<AppState>>| {
        state.borrow_mut().routes.restore_forward(remaining.clone());
    };
    match target {
        Route::Shelf => {
            let query = window.get_shelf_query().to_string();
            crate::bindings::refresh_shelf_view(state, window, &query);
            {
                let mut borrowed = state.borrow_mut();
                borrowed.routes.clear_to(Route::Shelf);
                borrowed.routes.restore_forward(remaining.clone());
            }
            crate::bindings::sync_route_projection(state, window);
        }
        Route::Reader => {
            let book_id = state.borrow().last_reader_book_id.clone();
            let Some(book_id) = book_id else {
                restore(state);
                window.set_shelf_error("无法恢复阅读页：缺少书籍标识".into());
                return;
            };
            crate::bindings::open_reading_async(
                state,
                window,
                crate::bindings::ReaderOpenTarget::Resume(&book_id),
                true,
                move |result, _state, window| {
                    if let Err(error) = result {
                        window.set_shelf_error(format!("恢复阅读页失败：{error}").into());
                    }
                },
            );
            restore(state);
        }
        Route::Search => {
            window.invoke_open_search();
            restore(state);
        }
        Route::BookDetail => {
            let (origin, detail_key, detail_book_id) = {
                let borrowed = state.borrow();
                (
                    borrowed
                        .detail_origin
                        .unwrap_or(crate::navigation::DetailOrigin::Other),
                    borrowed.detail_key.clone(),
                    borrowed.detail_book_id.clone(),
                )
            };
            if let Some(detail_key) = detail_key.as_deref() {
                crate::bindings::load_detail_key(state, window, detail_key, origin);
            } else if let Some(book_id) = detail_book_id.as_deref() {
                crate::bindings::load_detail_for_book(state, window, book_id, origin);
            } else {
                restore(state);
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                borrowed.search_detail = false;
                let mut stack = vec![Route::Shelf];
                if origin == crate::navigation::DetailOrigin::Search {
                    stack.push(Route::Search);
                } else if origin == crate::navigation::DetailOrigin::Home {
                    stack.push(Route::Home);
                }
                stack.push(Route::BookDetail);
                borrowed.routes.replace_all(stack);
                borrowed.routes.restore_forward(remaining.clone());
            }
            crate::bindings::sync_route_projection(state, window);
        }
        Route::Source => {
            window.invoke_open_sources();
            restore(state);
        }
        Route::SubscriptionSources | Route::SubscriptionArticles | Route::SubscriptionReader => {
            window.invoke_open_subscriptions();
            let source_index = {
                let borrowed = state.borrow();
                borrowed
                    .host
                    .subscription()
                    .active_source_id()
                    .and_then(|id| borrowed.sub_source_ids.iter().position(|item| item == id))
            };
            if let Some(source_index) = source_index {
                window.invoke_select_subscription_source(source_index as i32);
                if target == Route::SubscriptionReader {
                    let article_index = {
                        let borrowed = state.borrow();
                        borrowed.sub_active_article_id.as_ref().and_then(|id| {
                            borrowed.sub_article_ids.iter().position(|item| item == id)
                        })
                    };
                    if let Some(article_index) = article_index {
                        window.invoke_open_subscription_article(article_index as i32);
                    }
                }
            }
            restore(state);
        }
        Route::SubscriptionResource | Route::SubscriptionStage => {
            window.invoke_open_subscriptions();
            let source_index = {
                let borrowed = state.borrow();
                borrowed
                    .host
                    .subscription()
                    .active_source_id()
                    .and_then(|id| borrowed.sub_source_ids.iter().position(|item| item == id))
            };
            if let Some(source_index) = source_index {
                window.invoke_select_subscription_source(source_index as i32);
            }
            if let Some(article_id) = state.borrow().sub_active_article_id.clone() {
                window
                    .global::<crate::SubscriptionUi>()
                    .invoke_open_subscription_resource(article_id.into());
                if target == Route::SubscriptionStage {
                    window
                        .global::<crate::SubscriptionUi>()
                        .invoke_open_subscription_stage();
                }
            }
            restore(state);
        }
        Route::Home => {
            crate::bindings::open_home_view(state, window);
            restore(state);
        }
        Route::Bookmarks => {
            window.invoke_open_bookmarks();
            restore(state);
        }
        Route::Rules => {
            crate::bindings::open_rules_view(state, window, 0);
            restore(state);
        }
        Route::Maintenance => {
            window.invoke_open_maintenance();
            restore(state);
        }
        Route::Import => {
            window.invoke_open_import();
            restore(state);
        }
        Route::Discover => {
            crate::bindings::open_discover_view(state, window);
            restore(state);
        }
        Route::ExploreBooks => {
            crate::bindings::open_discover_view(state, window);
            let (source_id, category_key) = {
                let borrowed = state.borrow();
                (
                    borrowed.host.explore().state().selected_source_id.clone(),
                    borrowed
                        .host
                        .explore()
                        .state()
                        .selected_category_key
                        .clone(),
                )
            };
            if let (Some(source_id), Some(category_key)) = (source_id, category_key) {
                crate::bindings::open_explore_books(state, window, &source_id, &category_key);
            }
            restore(state);
        }
        Route::BookGroups => {
            crate::bindings::open_book_groups_view(state, window);
            restore(state);
        }
    }
}

/// 注册桌面快捷键语义（XY-DESIGN-005 §3.2）：由 Shell 统一分发，业务逻辑仍走 Binder。
pub(crate) fn install_shortcut_handlers(state: Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let state = state.clone();
        let weak = window.as_weak();
        window.on_shell_back(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            navigate_back(&state, &window);
        });
    }
    {
        let state = state.clone();
        let weak = window.as_weak();
        window.on_shell_escape(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            navigate_back(&state, &window);
        });
    }
    {
        let state = state.clone();
        let weak = window.as_weak();
        window.on_shell_forward(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            navigate_forward(&state, &window);
        });
    }
    {
        let weak = window.as_weak();
        window.on_shell_save(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if window.get_current_route() == Route::Reader.code() {
                window.invoke_save_now();
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_shell_settings(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if window.get_current_route() != Route::Maintenance.code() {
                window.invoke_open_maintenance();
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_shell_find(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            match window.get_current_route() {
                0 => {
                    // 书架：聚焦书架搜索框，而不是进入搜索页。
                    let next = window.get_shelf_focus_tick().saturating_add(1);
                    window.set_shelf_focus_tick(next);
                }
                2 => {
                    let next = window.get_search_focus_tick().saturating_add(1);
                    window.set_search_focus_tick(next);
                }
                _ => {}
            }
        });
    }
}
