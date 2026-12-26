use xy_reader_app::BookGroup;
use xy_reader_app::ReaderSliceHost;

use crate::async_tasks::{AsyncTasks, RequestGenerations};
use crate::form_state::{
    ExploreFormBaseline, PendingConfirm, RuleFormBaseline, SourceFormBaseline,
};
use crate::layout::LayoutClass;
use crate::navigation::{DetailOrigin, RouteLayoutState, RouteStack};
use crate::reader_page::ReaderPageGeometry;
use crate::reader_render::ReaderPageRenderer;
use crate::shell::OverlayStack;

pub struct AppState {
    pub host: ReaderSliceHost,
    pub tasks: AsyncTasks,
    pub generations: RequestGenerations,
    pub layout_class: LayoutClass,
    pub shelf_ids: Vec<String>,
    pub shelf_pinned: Vec<bool>,
    pub search_detail_keys: Vec<String>,
    pub detail_key: Option<String>,
    pub detail_book_id: Option<String>,
    pub detail_from_home: bool,
    pub detail_origin: Option<DetailOrigin>,
    pub search_detail: bool,
    pub sub_has_articles: bool,
    pub sub_has_reader: bool,
    pub shelf_groups: Vec<BookGroup>,
    pub active_group_code: String,
    pub shelf_info_book_id: Option<String>,
    pub shelf_switch_keys: Vec<String>,
    pub sub_source_ids: Vec<String>,
    pub sub_article_ids: Vec<String>,
    pub sub_active_source_name: String,
    pub sub_active_article_id: Option<String>,
    pub home_book_ids: Vec<String>,
    pub home_recommendation_keys: Vec<String>,
    pub routes: RouteStack,
    pub overlays: OverlayStack,
    pub toc_reversed: bool,
    // VS-21 阅读选词/词典：当前页选区几何取自后端页场景（anchor/focus 为页内字符索引）
    pub reader_page_renderer: ReaderPageRenderer,
    pub reader_page_geometry: ReaderPageGeometry,
    pub reader_selection: Option<(usize, usize)>,
    pub reader_selection_anchor: usize,
    // W1-R 阅读页/Shell 统一状态
    pub reader_chrome_visible: bool,
    pub reader_exit_armed_until: Option<i64>,
    pub last_reader_book_id: Option<String>,
    // W1-R1 编辑/确认状态
    pub source_baseline: Option<SourceFormBaseline>,
    pub rule_baseline: Option<RuleFormBaseline>,
    pub explore_form_baseline: Option<ExploreFormBaseline>,
    pub explore_editing_source_id: Option<String>,
    pub pending_confirm: Option<PendingConfirm>,
}

impl AppState {
    pub(crate) fn route_layout(&self) -> RouteLayoutState {
        RouteLayoutState {
            route: self.routes.current(),
            search_detail: self.search_detail,
            detail_origin: self.detail_origin,
            sub_has_articles: self.sub_has_articles,
            sub_has_reader: self.sub_has_reader,
        }
    }
}
