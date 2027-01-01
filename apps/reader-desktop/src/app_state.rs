use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

use xy_reader_app::BookGroup;
use xy_reader_app::ReaderSliceHost;

use crate::async_tasks::{AsyncTasks, RequestGenerations};
use crate::bindings::FontEvent;
use crate::composition::RegistryFontProvider;
use crate::form_state::{
    ExploreFormBaseline, PendingConfirm, RuleFormBaseline, SourceFormBaseline, SourceRuleDraft,
};
use crate::layout::LayoutClass;
use crate::navigation::{DetailOrigin, RouteLayoutState, RouteStack};
use crate::reader_page::ReaderPageGeometry;
use crate::reader_render::ReaderPageRenderer;
use crate::search_lane::{SearchEventInbox, SearchLane};
use crate::shell::OverlayStack;
use crate::source_check_lane::{SourceCheckInbox, SourceCheckLane};
use crate::switch_enrich::{SwitchEnrichInbox, SwitchEnrichPool};

/// 换源「选择书源分组」草稿（打开二级弹层时复制，取消丢弃、确定写回）。
#[derive(Debug, Clone)]
pub struct BookSwitchGroupDraft {
    pub all: bool,
    pub groups: Vec<String>,
    pub sources: Vec<String>,
    pub tab: i32,
    pub query: String,
}

impl Default for BookSwitchGroupDraft {
    fn default() -> Self {
        Self {
            all: true,
            groups: Vec::new(),
            sources: Vec::new(),
            tab: 0,
            query: String::new(),
        }
    }
}

/// 已应用的换源书源分组过滤（会话内 UI 状态）。
#[derive(Debug, Clone)]
pub struct BookSwitchGroupFilter {
    pub all: bool,
    pub groups: Vec<String>,
    pub sources: Vec<String>,
}

impl Default for BookSwitchGroupFilter {
    fn default() -> Self {
        Self {
            all: true,
            groups: Vec::new(),
            sources: Vec::new(),
        }
    }
}

/// 阅读搜索命中项（会话内、仅当前章真实文本匹配结果）。
#[derive(Debug, Clone)]
pub struct ReaderSearchHit {
    pub chapter_index: i64,
    pub chapter_offset: i64,
    pub chapter_title: String,
    pub page_label: String,
    pub snippet: String,
}

/// 阅读日志条目（会话内真实操作记录，不持久化）。
#[derive(Debug, Clone)]
pub struct ReaderLogEntry {
    pub time: String,
    pub tag: String,
    pub message: String,
}

/// 最近网络失败摘要（会话内最多 8 条，供维护页诊断卡片与导出报告展示，不写库）。
#[derive(Debug, Clone)]
pub struct NetworkFailureEntry {
    pub time: String,
    pub stage: String,
    pub source: String,
    pub category: String,
    pub elapsed_ms: u64,
}

impl NetworkFailureEntry {
    pub fn summary_line(&self) -> String {
        format!(
            "{} {} {} {} {}ms",
            self.time, self.stage, self.source, self.category, self.elapsed_ms
        )
    }
}

/// 搜索结果投影缓存（XY-PLAN-035 P0）：仅记录上次结果模型/筛选签名，业务结果仍以 SearchFeature 为准。
pub struct SearchProjectionCache {
    pub query: String,
    pub exact: bool,
    pub group: String,
    /// 原始结果列表签名（长度 + detail_key 哈希）：未变化时复用筛选结果与 Slint 模型。
    pub raw_len: usize,
    pub raw_hash: u64,
    pub keys: Vec<String>,
    pub model: slint::ModelRc<crate::SearchResultItem>,
}

/// 发现页投影缓存（XY-PLAN-035 P0）：按分组/行签名增量更新 Slint 模型，封面完成只刷新对应书行。
pub struct ExploreProjectionCache {
    pub groups_sig: Option<u64>,
    pub entries_keys: Vec<String>,
    pub entries_row_sigs: Vec<u64>,
    pub entries_model: Option<slint::ModelRc<crate::ExploreEntryItem>>,
    pub selected_categories_sig: Option<u64>,
    pub books_keys: Vec<String>,
    pub books_row_sigs: Vec<u64>,
    pub books_model: Option<slint::ModelRc<crate::ExploreBookRow>>,
    /// 当前发现书单行模型使用的列数（Binder 计算；窗口跨断点或切换视图时变化才重分行）。
    pub books_columns: i32,
}

impl ExploreProjectionCache {
    pub fn new() -> Self {
        Self {
            groups_sig: None,
            entries_keys: Vec::new(),
            entries_row_sigs: Vec::new(),
            entries_model: None,
            selected_categories_sig: None,
            books_keys: Vec::new(),
            books_row_sigs: Vec::new(),
            books_model: None,
            books_columns: 0,
        }
    }
}

pub struct AppState {
    pub host: ReaderSliceHost,
    pub tasks: AsyncTasks,
    /// 下载/更新协调线程池（桌面 2 / 低配 1，per-host 1 + 400ms 令牌桶）。
    pub downloads: Arc<crate::composition::downloads::DownloadCoordinator>,
    pub generations: RequestGenerations,
    pub layout_class: LayoutClass,
    /// 发现书单视图模式（false=列表，true=网格）；由 Binder 持有并通过回调切换，切源时复位为列表。
    pub explore_grid_view: bool,
    pub import_busy: bool,
    pub source_import_busy: bool,
    pub source_import_status: String,
    pub source_import_selected_file: String,
    pub cover_cache: crate::bindings::cover_memory::CoverMemoryCache,
    /// 封面基键 → 含文件长度/mtime 的版本化内存缓存键（由后台探测结果登记）。
    pub cover_versions: HashMap<String, String>,
    pub cover_cache_dir: PathBuf,
    /// 当前在后台排队/执行中的封面任务数（P1 并发限额，桌面 4 / 低配 2）。
    pub cover_inflight: usize,
    pub cover_http: Arc<xy_reader_net::NetHttpFetcher>,
    pub image_assets: Arc<dyn xy_reader_app::ImageAssetPort>,
    pub reader_images: HashMap<String, xy_reader_render::RgbaImageAsset>,
    pub reader_image_chapter: Option<String>,
    pub reader_image_cancel: xy_reader_app::SourceCancel,
    pub reader_image_generation: u64,
    pub reader_image_errors: Vec<String>,
    /// XY-PLAN-023 Wave 4：全部生产网络 fetcher 共享的全局代理句柄。
    pub proxy: xy_reader_net::ProxyHandle,
    /// XY-PLAN-023 Wave 5D：可选浏览器验证组件开关（默认关闭，仅挑战时临时启动 sidecar）。
    pub browser_assist: crate::composition::browser_assist::BrowserAssistHandle,
    pub reader_search_text: Option<(String, String, usize, Arc<str>)>,
    pub shelf_ids: Vec<String>,
    pub shelf_pinned: Vec<bool>,
    pub search_detail_keys: Vec<String>,
    pub search_all_results: Vec<xy_reader_app::BookSearchResult>,
    /// 发现页增量投影缓存（XY-PLAN-035 P0）；首次投影时创建。
    pub explore_projection: ExploreProjectionCache,
    /// 搜索结果增量投影缓存（XY-PLAN-035 P0）；为空时首次投影重建模型。
    pub search_projection: Option<SearchProjectionCache>,
    /// 书源分组映射缓存（书源列表签名 → source_url→group_names），避免每次筛选重建。
    pub search_group_map_cache: Option<(u64, HashMap<String, Vec<String>>)>,
    /// 搜索历史/分组选项模型签名：相同则跳过 Slint 模型重设。
    pub search_history_sig: Option<u64>,
    pub search_groups_sig: Option<u64>,
    pub search_history: Vec<String>,
    pub search_exact: bool,
    pub search_group: String,
    /// 搜索 lane（单会话）与 16ms drain 事件收件箱；业务状态仍归 BookSearchFeature。
    pub search_lane: SearchLane,
    pub search_events: SearchEventInbox,
    pub search_started_at: Option<Instant>,
    /// 书源校验 lane / 事件收件箱与代次（单会话；软截止暂停后释放 lane）。
    pub source_check_lane: SourceCheckLane,
    pub source_check_events: SourceCheckInbox,
    pub source_check_generation: u64,
    /// 书源列表按行合并缓存（索引序列不变时 set_row_data，不整表重建）。
    pub source_model: Option<(Vec<i32>, slint::ModelRc<crate::SourceItem>)>,
    /// 换源候选详情补齐许可池（并发 8，不占搜索 lane）。
    pub switch_enrich_pool: SwitchEnrichPool,
    pub switch_enrich_events: SwitchEnrichInbox,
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
    // 换源页会话内 UI 状态（XY-DESIGN-006 §4.1–§4.6；不落库）。
    pub book_switch_menu_options: i32,
    pub book_switch_options: i32,
    pub book_switch_verify_running: bool,
    pub book_switch_verify_inflight: bool,
    pub book_switch_verify_done: usize,
    /// 换源候选持久行模型：键顺序不变时按行合并（set_row_data），不整表重建。
    pub switch_candidate_model: Option<(Vec<String>, slint::ModelRc<crate::SwitchCandidateItem>)>,
    pub book_switch_verify_ok: usize,
    pub book_switch_verify_status: HashMap<String, u8>,
    pub book_switch_group_draft: Option<BookSwitchGroupDraft>,
    pub book_switch_group_filter: BookSwitchGroupFilter,
    pub sub_source_ids: Vec<String>,
    pub sub_article_ids: Vec<String>,
    pub sub_active_source_name: String,
    pub sub_active_article_id: Option<String>,
    pub sub_images: crate::SubscriptionImageState,
    // Phase 4 订阅列表本地交互状态（源筛选/动态分类/视图/分批 limit；不落库）。
    pub sub_source_filter: i32,
    pub sub_source_query: String,
    pub sub_active_category: String,
    pub sub_grid_view: bool,
    pub sub_resource_limit: i32,
    pub home_book_ids: Vec<String>,
    pub home_record_book_ids: Vec<Option<String>>,
    pub home_recommendation_keys: Vec<String>,
    pub routes: RouteStack,
    pub overlays: OverlayStack,
    pub toc_reversed: bool,
    // VS-21 阅读选词/词典：当前页选区几何取自后端页场景（anchor/focus 为页内字符索引）
    pub reader_page_renderer: ReaderPageRenderer,
    /// 分页缩略占位帧展示后，在下一事件循环轮次升级原图的单次定时器（弱引用闭包）。
    pub reader_page_upgrade_timer: Option<slint::Timer>,
    /// 最近一次已提交的相邻章预排去重键（XY-PLAN-025 §7.1）；清缓存/退出阅读页时清空。
    pub prelayout_key: Option<String>,
    pub reader_page_geometry: ReaderPageGeometry,
    /// 双页视图右页选区几何（单页/无右页时为默认空几何）；坐标均为各自页内坐标。
    pub reader_page_geometry_right: ReaderPageGeometry,
    pub reader_selection: Option<(usize, usize)>,
    pub reader_selection_anchor: usize,
    /// 当前选区所在页：0=左页/单页，1=右页；首版仅允许同页选择。
    pub reader_selection_side: u8,
    /// 最近一次送入排版器的视口（逻辑宽高），用于窗口/设置变化时避免无效重排。
    pub reader_layout_viewport: (f32, f32),
    // XY-PLAN-015 Phase 7 滚动模式：视口偏移与锚点同步（仅会话内；持久化仍走章节字符偏移）。
    pub reader_scroll_y: f32,
    pub reader_scroll_max: f32,
    pub reader_scroll_total_height: f32,
    pub reader_scroll_viewport_height: f32,
    pub reader_scroll_active: bool,
    pub reader_scroll_chapter: Option<String>,
    /// 当前滚动章节索引；用于区分同名章节（仅标题相等不能判定未换章）。
    pub reader_scroll_chapter_index: Option<usize>,
    /// 当前滚动视口对应的整章连续布局指纹；布局因宽度/设置/字体变化而改变时强制重锚。
    pub reader_scroll_layout_fp: u64,
    pub reader_scroll_synced_offset: i64,
    pub reader_scroll_last_save_ms: i64,
    /// 滚动模式高频输入合帧（XY-IMPL-089）：16ms 单次定时器 + 待渲染标记，每帧最多合成一次视口。
    pub reader_scroll_render_timer: Option<slint::Timer>,
    pub reader_scroll_render_pending: bool,
    // XY-PLAN-015 Phase 6：字体管理（后台下载/导入/删除结果回到 UI 线程）+ 预算进度。
    pub font_provider: Arc<RegistryFontProvider>,
    pub font_progress: HashMap<String, (u64, u64)>,
    pub font_event_tx: Sender<FontEvent>,
    pub font_event_rx: Receiver<FontEvent>,
    // W1-R 阅读页/Shell 统一状态
    pub reader_chrome_visible: bool,
    /// 阅读设置抽屉当前子页（0 首页 / 1 主题 / 2 字体 / 3 排版 / 4 简繁 / 5 翻页）；仅会话内状态。
    pub reader_settings_page: i32,

    /// Phase 6B：阅读搜索查询与命中结果（仅会话内；首版只匹配当前章正文）。
    pub reader_search_query: String,
    pub reader_search_results: Vec<ReaderSearchHit>,
    /// Phase 6B：阅读日志（会话内倒序，最多 30 条；不持久化）。
    pub reader_log_entries: Vec<ReaderLogEntry>,
    // XY-PLAN-025 Phase 6B：离线缓存范围选择与任务错误（仅会话内；计数来自 Host 真实投影）。
    pub reader_cache_book_id: Option<String>,
    pub reader_cache_range_mode: i32,
    pub reader_cache_start_index: Option<i64>,
    pub reader_cache_end_index: Option<i64>,
    pub reader_cache_task_error: Option<String>,
    pub reader_cache_task_was_busy: bool,
    // XY-PLAN-025 Phase 6C：设置「数据与存储」分类与数据位置会话状态。
    pub maintenance_category: i32,
    pub storage_location: std::path::PathBuf,
    pub storage_env_locked: bool,
    pub storage_is_default: bool,
    pub storage_error: Option<String>,
    pub storage_message: Option<String>,
    pub reader_exit_armed_until: Option<i64>,
    pub last_reader_book_id: Option<String>,
    // W1-R1 编辑/确认状态
    pub source_baseline: Option<SourceFormBaseline>,
    pub source_rules: Option<SourceRuleDraft>,
    pub rule_baseline: Option<RuleFormBaseline>,
    pub explore_form_baseline: Option<ExploreFormBaseline>,
    pub explore_editing_source_id: Option<String>,
    pub pending_confirm: Option<PendingConfirm>,
}

impl AppState {
    /// 记录最近网络失败摘要：源/阶段/错误类别/耗时，自动截断脱敏，最多保留 8 条。
    pub(crate) fn record_network_failure(
        &mut self,
        stage: &str,
        source: &str,
        category: &str,
        elapsed_ms: u64,
    ) {
        let now = self.host.now_ms();
        let secs = now.div_euclid(1000) + 8 * 3600;
        let sod = secs.rem_euclid(86400);
        let time = format!("{:02}:{:02}:{:02}", sod / 3600, (sod % 3600) / 60, sod % 60);
        let clean_source: String = source
            .split('?')
            .next()
            .unwrap_or(source)
            .chars()
            .filter(|c| !c.is_control())
            .take(48)
            .collect();
        let entry = NetworkFailureEntry {
            time,
            stage: stage.chars().take(24).collect(),
            source: if clean_source.trim().is_empty() {
                "未知来源".into()
            } else {
                clean_source
            },
            category: category.chars().take(24).collect(),
            elapsed_ms,
        };
        self.host
            .maintenance_mut()
            .record_network_failure_line(entry.summary_line());
    }

    pub(crate) fn record_reading_error(
        &mut self,
        stage: &str,
        source: &str,
        error: &xy_reader_app::ReadingError,
        elapsed_ms: u64,
    ) {
        let category = match error {
            xy_reader_app::ReadingError::SourceFailed { failure } => failure.kind.as_str(),
            xy_reader_app::ReadingError::ContentUnavailable(_) => "content_unavailable",
            xy_reader_app::ReadingError::LayoutFailed(_) => "layout_failed",
            xy_reader_app::ReadingError::InvalidInput(_) => "invalid_input",
            _ => "other",
        };
        self.record_network_failure(stage, source, category, elapsed_ms);
    }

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
