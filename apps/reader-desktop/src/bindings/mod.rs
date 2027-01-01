use std::cell::RefCell;
use std::rc::Rc;

use crate::navigation::{reconcile_layout_route, DetailOrigin, Route};
use crate::ui_model::WindowUiExt;
use crate::{AppState, ExploreUi, ReaderSliceWindow};
use slint::ComponentHandle;

mod appearance;
pub(crate) use appearance::*;
mod book_detail;
mod detail_message;
mod home_format;
pub(crate) use book_detail::*;
mod bookmark;
pub(crate) use bookmark::*;
mod bookshelf;
pub(crate) use bookshelf::*;
mod book_switch;
pub(crate) mod shelf_covers;
mod spawn_fallbacks;
mod switch_lane;
mod switch_ui;
pub(crate) use book_switch::*;
mod confirm;
mod cover_decode;
pub(crate) mod cover_memory;
mod cover_surface;
pub(crate) use confirm::*;
mod explore;
mod explore_cover;
mod explore_projection;
pub(crate) mod row_grid;
mod row_layout;
pub(crate) use explore::*;
pub(crate) use row_layout::*;
mod font_catalog;
mod font_tasks;
mod fonts;
pub(crate) use fonts::*;
mod home;
mod home_actions;
pub(crate) use home::*;
mod import_book;
pub(crate) use import_book::*;
mod maintenance;
mod maintenance_cache_rows;
mod maintenance_tasks;
mod network_settings;
pub(crate) use maintenance::*;
pub(crate) use network_settings::*;
pub(crate) mod reader;
mod reader_cache_settings;
mod reader_cache_task;
pub(crate) mod reader_cache_task_projection;
pub(crate) mod reader_external;
mod reader_purify;
mod reader_rebuild;
mod reader_scroll_render;
mod reader_search;
mod reader_spread;
mod reader_view_settings;
pub(crate) use reader::*;
pub(crate) use reader_cache_settings::*;
pub(crate) use reader_cache_task::*;
pub(crate) use reader_search::run_reader_search;
pub(crate) use storage_settings::*;
mod restore;
pub(crate) use restore::*;
mod rule;
pub(crate) use rule::*;
mod search;
mod search_callbacks;
mod search_projection;
mod search_projection_util;
pub(crate) use search::*;
pub(crate) use search_callbacks::*;
mod settings;
pub(crate) use settings::*;
mod source;
mod source_check;
mod source_import;
mod source_projection;
mod source_rule_fields;
mod source_rules;
mod source_selection;
mod storage_settings;
pub(crate) use source::*;
pub(crate) use source_check::*;
mod subscription;
mod subscription_add;
pub(crate) use subscription::*;

/// 把所有路由/跨断点字段从 AppState 投影到 Slint 窗口（唯一写入口）。
pub(crate) fn sync_route_projection(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let borrowed = state.borrow();
    let current = borrowed.routes.current();
    let destination = borrowed.routes.active_destination();
    window.set_current_route(current.code());
    window.set_search_detail(borrowed.search_detail);
    window.set_sub_has_articles(borrowed.sub_has_articles);
    window.set_sub_has_reader(borrowed.sub_has_reader);
    window.set_active_destination(destination.code());
    window.set_detail_back_label(
        match borrowed.detail_origin {
            Some(DetailOrigin::Search) => "← 搜索",
            Some(DetailOrigin::Home) => "← 首页",
            Some(DetailOrigin::Discover) => "← 发现",
            Some(DetailOrigin::Bookshelf) | Some(DetailOrigin::Other) | None => "← 书架",
        }
        .into(),
    );
    let explore_ui = window.global::<ExploreUi>();
    explore_ui.set_layout_class(borrowed.layout_class.code());
}

/// 布局断点变化时调用：由纯函数归一化路由/双栏状态并重写页面栈。
pub(crate) fn reconcile_route_for_layout(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let changed = {
        let mut borrowed = state.borrow_mut();
        let current = borrowed.route_layout();
        let result = reconcile_layout_route(current, borrowed.layout_class.code());
        let changed = result.state != current;
        if changed {
            borrowed.search_detail = result.state.search_detail;
            borrowed.detail_origin = result.state.detail_origin;
            borrowed.sub_has_articles = result.state.sub_has_articles;
            borrowed.sub_has_reader = result.state.sub_has_reader;
            if let Some(routes) = result.routes {
                borrowed.routes.replace_all(routes);
            }
        }
        changed
    };
    if changed {
        sync_route_projection(state, window);
    } else {
        sync_explore_ui_layout(state, window);
    }
}

/// 重置到书架根路由（供页面返回书架与入口重置返回栈）。
pub(crate) fn reset_route_to_shelf(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.routes.clear_to(Route::Shelf);
        borrowed.search_detail = false;
        borrowed.detail_origin = None;
        borrowed.sub_has_articles = false;
        borrowed.sub_has_reader = false;
    }
    sync_route_projection(state, window);
}
