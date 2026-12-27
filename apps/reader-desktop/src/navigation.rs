//! 平台路由、返回/前进栈与布局归一化（XY-ARCH-008 §4）。
//!
//! 全部业务域 Route 与 RouteStack 集中在平台 Shell；页面不做路由数字计算。
//! `reconcile_layout_route` 是跨断点状态归一化的唯一纯函数入口（W1-R1 `R1-01`）。

/// 平台页面路由；不进入共享 Feature/Host。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Route {
    #[default]
    Shelf,
    Reader,
    Search,
    BookDetail,
    Source,
    SubscriptionSources,
    SubscriptionArticles,
    SubscriptionReader,
    Home,
    Bookmarks,
    Rules,
    Maintenance,
    Import,
    Discover,
    ExploreBooks,
    BookGroups,
    SubscriptionResource,
    SubscriptionStage,
}

impl Route {
    /// 对应 `XY-ARCH-008` 附表登记的页面 ID（合并/临时页在字符串中注明）。
    #[allow(dead_code)]
    pub(crate) fn page_id(self) -> &'static str {
        match self {
            Self::Shelf => "P1",
            Self::Reader => "S4",
            Self::Search => "S1",
            Self::BookDetail => "S3",
            Self::Source => "S5/S6",
            Self::SubscriptionSources => "P3",
            Self::SubscriptionArticles => "S7",
            Self::SubscriptionReader => "S8",
            Self::SubscriptionResource => "S7a",
            Self::SubscriptionStage => "S7b",
            Self::Home => "P4",
            Self::Bookmarks => "M10（临时独立页）",
            Self::Rules => "S11/S12/S13/S22",
            Self::Maintenance => "—（E2 临时页）",
            Self::Import => "—（导入临时页）",
            Self::Discover => "P2",
            Self::ExploreBooks => "S2",
            Self::BookGroups => "S10",
        }
    }

    /// 传给 Slint 根属性 `current-route` 的路由编号。
    pub(crate) fn code(self) -> i32 {
        match self {
            Self::Shelf => 0,
            Self::Reader => 1,
            Self::Search => 2,
            Self::BookDetail => 3,
            Self::Source => 4,
            Self::SubscriptionSources => 5,
            Self::SubscriptionArticles => 6,
            Self::SubscriptionReader => 7,
            Self::Home => 8,
            Self::Bookmarks => 9,
            Self::Rules => 10,
            Self::Maintenance => 11,
            Self::Import => 12,
            Self::Discover => 13,
            Self::ExploreBooks => 14,
            Self::BookGroups => 15,
            Self::SubscriptionResource => 16,
            Self::SubscriptionStage => 17,
        }
    }

    pub(crate) fn from_code(code: i32) -> Option<Self> {
        Some(match code {
            0 => Self::Shelf,
            1 => Self::Reader,
            2 => Self::Search,
            3 => Self::BookDetail,
            4 => Self::Source,
            5 => Self::SubscriptionSources,
            6 => Self::SubscriptionArticles,
            7 => Self::SubscriptionReader,
            8 => Self::Home,
            9 => Self::Bookmarks,
            10 => Self::Rules,
            11 => Self::Maintenance,
            12 => Self::Import,
            13 => Self::Discover,
            14 => Self::ExploreBooks,
            15 => Self::BookGroups,
            16 => Self::SubscriptionResource,
            17 => Self::SubscriptionStage,
            _ => return None,
        })
    }
}

/// 当前页面属于哪个主导航目的地（避免 `.slint` 手算路由数字，`W1-P1-01`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TopDestination {
    Shelf,
    Discover,
    Subscriptions,
    Home,
    Settings,
}

impl TopDestination {
    pub(crate) fn code(self) -> i32 {
        match self {
            Self::Shelf => 0,
            Self::Discover => 1,
            Self::Subscriptions => 2,
            Self::Home => 3,
            Self::Settings => 4,
        }
    }
}

/// 书籍详情来源；决定窄屏返回目标与宽屏是否回到搜索双栏。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DetailOrigin {
    Search,
    Home,
    Bookshelf,
    Discover,
    Other,
}

/// 跨断点归一化输入/输出状态（与窗口投影字段一一对应）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct RouteLayoutState {
    pub route: Route,
    pub search_detail: bool,
    pub detail_origin: Option<DetailOrigin>,
    pub sub_has_articles: bool,
    pub sub_has_reader: bool,
}

/// 归一化结果：目标状态与（如需）重写后的页面栈。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReconcileResult {
    pub state: RouteLayoutState,
    pub routes: Option<Vec<Route>>,
}

/// 布局断点判断（与 `LayoutClass::code()` 口径一致：>=2 为 Expanded 及以上）。
pub(crate) fn is_wide_layout(layout_code: i32) -> bool {
    layout_code >= 2
}

/// 按 `XY-AUDIT-002 R1-01` 表归一化跨断点路由/双栏状态。
///
/// 纯函数，不接触窗口与 Host；调用方负责把结果投影到 RouteStack/窗口属性。
pub(crate) fn reconcile_layout_route(
    mut state: RouteLayoutState,
    layout_code: i32,
) -> ReconcileResult {
    let wide = is_wide_layout(layout_code);
    if wide {
        match state.route {
            Route::ExploreBooks => {
                // 窄屏书单页进入 Expanded+：并回 Discover 双栏，右栏沿用已选分类与书单。
                state.route = Route::Discover;
                return ReconcileResult {
                    state,
                    routes: Some(vec![Route::Shelf, Route::Discover]),
                };
            }
            Route::SubscriptionArticles => {
                // 路由 6（订阅文章）进入 Expanded+：并回订阅双栏并保留选中源。
                state.route = Route::SubscriptionSources;
                state.sub_has_articles = true;
                state.sub_has_reader = false;
                return ReconcileResult {
                    state,
                    routes: Some(vec![Route::Shelf, Route::SubscriptionSources]),
                };
            }
            Route::SubscriptionReader => {
                // 路由 7（订阅阅读）进入 Expanded+：三栏/并回双栏并保留文章与阅读状态。
                state.route = Route::SubscriptionSources;
                state.sub_has_articles = true;
                state.sub_has_reader = true;
                return ReconcileResult {
                    state,
                    routes: Some(vec![Route::Shelf, Route::SubscriptionSources]),
                };
            }
            Route::BookDetail if state.detail_origin == Some(DetailOrigin::Search) => {
                // 搜索来源详情进入 Expanded+：回到搜索双栏并恢复右栏详情。
                state.route = Route::Search;
                state.search_detail = true;
                return ReconcileResult {
                    state,
                    routes: Some(vec![Route::Shelf, Route::Search]),
                };
            }
            _ => {}
        }
    } else {
        match state.route {
            Route::SubscriptionSources if state.sub_has_reader => {
                // 路由 5 在 Medium/Compact 且有阅读：回到独立阅读页，下层保留文章与源。
                state.route = Route::SubscriptionReader;
                state.sub_has_articles = true;
                state.sub_has_reader = true;
                return ReconcileResult {
                    state,
                    routes: Some(vec![
                        Route::Shelf,
                        Route::SubscriptionSources,
                        Route::SubscriptionArticles,
                        Route::SubscriptionReader,
                    ]),
                };
            }
            Route::SubscriptionSources if state.sub_has_articles => {
                state.route = Route::SubscriptionArticles;
                state.sub_has_reader = false;
                return ReconcileResult {
                    state,
                    routes: Some(vec![
                        Route::Shelf,
                        Route::SubscriptionSources,
                        Route::SubscriptionArticles,
                    ]),
                };
            }
            Route::SubscriptionSources => {
                // 路由 5 在窄屏且未选中源：保持单栏源列表。
                state.sub_has_articles = false;
                state.sub_has_reader = false;
                return ReconcileResult {
                    state,
                    routes: None,
                };
            }
            Route::Search if state.search_detail => {
                // 搜索右栏详情进入窄屏：转为独立详情页，保留 Search 来源与搜索栈。
                state.route = Route::BookDetail;
                state.search_detail = false;
                state.detail_origin = Some(DetailOrigin::Search);
                return ReconcileResult {
                    state,
                    routes: Some(vec![Route::Shelf, Route::Search, Route::BookDetail]),
                };
            }
            _ => {}
        }
    }
    ReconcileResult {
        state,
        routes: None,
    }
}

/// 页面返回/前进栈；浮层由 `shell::overlay` 管理。
#[derive(Debug)]
pub(crate) struct RouteStack {
    stack: Vec<Route>,
    forward: Vec<Route>,
}

impl Default for RouteStack {
    fn default() -> Self {
        Self {
            stack: vec![Route::Shelf],
            forward: Vec::new(),
        }
    }
}

impl RouteStack {
    pub(crate) fn current(&self) -> Route {
        self.stack.last().copied().unwrap_or_default()
    }

    pub(crate) fn push(&mut self, route: Route) {
        if self.current() != route || self.stack.is_empty() {
            self.stack.push(route);
        }
        self.forward.clear();
    }

    /// 替换栈顶（用于打开阅读页）；清空前进栈。
    pub(crate) fn replace(&mut self, route: Route) {
        if let Some(last) = self.stack.last_mut() {
            *last = route;
        } else {
            self.stack.push(route);
        }
        self.forward.clear();
    }

    /// 替换栈顶但保留前进栈（供 Alt+Right 恢复阅读页使用）。
    pub(crate) fn replace_preserve_forward(&mut self, route: Route) {
        if let Some(last) = self.stack.last_mut() {
            *last = route;
        } else {
            self.stack.push(route);
        }
    }

    /// 返回上一页；当前页进入前进栈。
    pub(crate) fn back(&mut self) -> Route {
        if self.stack.len() > 1 {
            let current = self.stack.pop().unwrap_or_default();
            if self.current() != current {
                self.forward.push(current);
            }
        }
        self.current()
    }

    /// 前进；把目标重新压入页面栈。无前进项时 no-op。
    #[allow(dead_code)]
    pub(crate) fn forward(&mut self) -> Route {
        if let Some(next) = self.forward.pop() {
            if self.current() != next {
                self.stack.push(next);
            }
            next
        } else {
            self.current()
        }
    }

    #[allow(dead_code)]
    pub(crate) fn has_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    /// 前进过程中记录尚未消费的前进项；调用方通过 `restore_forward` 写回。
    pub(crate) fn forward_snapshot(&self) -> Vec<Route> {
        self.forward.clone()
    }

    pub(crate) fn restore_forward(&mut self, forward: Vec<Route>) {
        self.forward = forward;
    }

    /// 取出前进目标（调用方自行打开页面并管理栈）。
    pub(crate) fn take_forward(&mut self) -> Option<Route> {
        self.forward.pop()
    }

    pub(crate) fn clear_to(&mut self, route: Route) {
        self.stack.clear();
        self.stack.push(route);
        self.forward.clear();
    }

    pub(crate) fn replace_all(&mut self, routes: Vec<Route>) {
        self.stack = if routes.is_empty() {
            vec![Route::Shelf]
        } else {
            routes
        };
        self.forward.clear();
    }

    #[allow(dead_code)]
    pub(crate) fn snapshot(&self) -> Vec<Route> {
        self.stack.clone()
    }

    /// 由页面栈/来源栈计算唯一高亮的主导航项目的地。
    pub(crate) fn active_destination(&self) -> TopDestination {
        let current = self.current();
        match current {
            Route::Shelf | Route::Reader | Route::BookGroups => TopDestination::Shelf,
            Route::Discover | Route::ExploreBooks | Route::Search => TopDestination::Discover,
            Route::BookDetail => {
                if self.stack.contains(&Route::Discover)
                    || self.stack.contains(&Route::ExploreBooks)
                    || self.stack.contains(&Route::Search)
                {
                    TopDestination::Discover
                } else if self.stack.contains(&Route::Home) {
                    TopDestination::Home
                } else {
                    TopDestination::Shelf
                }
            }
            Route::Source
            | Route::Bookmarks
            | Route::Rules
            | Route::Maintenance
            | Route::Import => TopDestination::Settings,
            Route::SubscriptionSources
            | Route::SubscriptionArticles
            | Route::SubscriptionReader
            | Route::SubscriptionResource
            | Route::SubscriptionStage => TopDestination::Subscriptions,
            Route::Home => TopDestination::Home,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_tracks_reader_and_back_to_shelf() {
        let mut stack = RouteStack::default();
        assert_eq!(stack.current(), Route::Shelf);
        stack.push(Route::Search);
        stack.push(Route::BookDetail);
        stack.replace(Route::Reader);
        assert_eq!(stack.current(), Route::Reader);
        assert_eq!(stack.back(), Route::Search);
        assert_eq!(stack.forward(), Route::Reader);
        assert_eq!(stack.back(), Route::Search);
        assert_eq!(stack.back(), Route::Shelf);
        assert_eq!(Route::Reader.page_id(), "S4");
    }

    #[test]
    fn stack_forward_preserves_remaining_targets() {
        let mut stack = RouteStack::default();
        stack.push(Route::Search);
        stack.push(Route::BookDetail);
        assert_eq!(stack.back(), Route::Search);
        assert_eq!(stack.back(), Route::Shelf);
        // 后退顺序：BookDetail 入栈，再 Search 入栈；前进先取 Search，再取 BookDetail。
        assert_eq!(
            stack.forward_snapshot(),
            vec![Route::BookDetail, Route::Search]
        );
        assert_eq!(stack.take_forward(), Some(Route::Search));
        assert_eq!(stack.forward_snapshot(), vec![Route::BookDetail]);
        assert_eq!(stack.take_forward(), Some(Route::BookDetail));
        assert!(!stack.has_forward());
    }

    #[test]
    fn page_ids_are_unique_for_existing_routes() {
        let routes = [
            Route::Shelf,
            Route::Reader,
            Route::Search,
            Route::BookDetail,
            Route::Source,
            Route::SubscriptionSources,
            Route::SubscriptionArticles,
            Route::SubscriptionReader,
            Route::Home,
            Route::Bookmarks,
            Route::Rules,
            Route::Maintenance,
            Route::Import,
            Route::Discover,
            Route::ExploreBooks,
            Route::BookGroups,
            Route::SubscriptionResource,
            Route::SubscriptionStage,
        ];
        let mut ids: Vec<&str> = routes.iter().map(|route| route.page_id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), routes.len(), "每个 Route 必须有唯一 page_id");
    }

    #[test]
    fn top_destination_has_no_unmapped_page() {
        for code in 0..=17 {
            let route = Route::from_code(code).expect("18 个 Route 编号连续");
            let mut stack = RouteStack::default();
            stack.clear_to(route);
            let dest = stack.active_destination().code();
            assert!((0..=4).contains(&dest), "route {route:?} 必须有主导航归属");
        }
        let mut source = RouteStack::default();
        source.push(Route::Source);
        assert_eq!(source.active_destination(), TopDestination::Settings);
        let mut search_detail = RouteStack::default();
        search_detail.push(Route::Search);
        search_detail.push(Route::BookDetail);
        assert_eq!(search_detail.active_destination(), TopDestination::Discover);
        let mut discover_detail = RouteStack::default();
        discover_detail.push(Route::Discover);
        discover_detail.push(Route::ExploreBooks);
        discover_detail.push(Route::BookDetail);
        assert_eq!(
            discover_detail.active_destination(),
            TopDestination::Discover
        );
        let mut home_detail = RouteStack::default();
        home_detail.push(Route::Home);
        home_detail.push(Route::BookDetail);
        assert_eq!(home_detail.active_destination(), TopDestination::Home);
    }

    #[test]
    fn discover_explore_books_reconciles_to_wide_pane() {
        let narrow = RouteLayoutState {
            route: Route::ExploreBooks,
            ..Default::default()
        };
        let wide = reconcile_layout_route(narrow, 2);
        assert_eq!(wide.state.route, Route::Discover);
        assert_eq!(wide.routes, Some(vec![Route::Shelf, Route::Discover]));
        // 窄屏 Discover 本身不被改写（左栏/单列由组件按断点渲染）。
        let narrow_stay = reconcile_layout_route(
            RouteLayoutState {
                route: Route::Discover,
                ..Default::default()
            },
            1,
        );
        assert_eq!(narrow_stay.state.route, Route::Discover);
        assert_eq!(narrow_stay.routes, None);
    }

    #[test]
    fn subscription_reconciles_both_directions() {
        let narrow = RouteLayoutState {
            route: Route::SubscriptionArticles,
            sub_has_articles: true,
            ..Default::default()
        };
        let wide = reconcile_layout_route(narrow, 2);
        assert_eq!(wide.state.route, Route::SubscriptionSources);
        assert!(wide.state.sub_has_articles);
        assert!(!wide.state.sub_has_reader);
        assert_eq!(
            wide.routes,
            Some(vec![Route::Shelf, Route::SubscriptionSources])
        );

        let reader_wide = reconcile_layout_route(
            RouteLayoutState {
                route: Route::SubscriptionReader,
                sub_has_articles: true,
                sub_has_reader: true,
                ..Default::default()
            },
            2,
        );
        assert_eq!(reader_wide.state.route, Route::SubscriptionSources);
        assert!(reader_wide.state.sub_has_articles);
        assert!(reader_wide.state.sub_has_reader);

        let back_narrow = reconcile_layout_route(
            RouteLayoutState {
                route: Route::SubscriptionSources,
                sub_has_articles: true,
                sub_has_reader: true,
                ..Default::default()
            },
            1,
        );
        assert_eq!(back_narrow.state.route, Route::SubscriptionReader);
        assert_eq!(
            back_narrow.routes,
            Some(vec![
                Route::Shelf,
                Route::SubscriptionSources,
                Route::SubscriptionArticles,
                Route::SubscriptionReader
            ])
        );

        let article_narrow = reconcile_layout_route(
            RouteLayoutState {
                route: Route::SubscriptionSources,
                sub_has_articles: true,
                ..Default::default()
            },
            1,
        );
        assert_eq!(article_narrow.state.route, Route::SubscriptionArticles);
        assert_eq!(
            article_narrow.routes,
            Some(vec![
                Route::Shelf,
                Route::SubscriptionSources,
                Route::SubscriptionArticles
            ])
        );

        let plain = reconcile_layout_route(
            RouteLayoutState {
                route: Route::SubscriptionSources,
                ..Default::default()
            },
            1,
        );
        assert_eq!(plain.state.route, Route::SubscriptionSources);
        assert!(plain.routes.is_none());

        // 资源详情/内容舞台是独立二级页，跨断点保持原路由，由返回栈逐级回退。
        for route in [Route::SubscriptionResource, Route::SubscriptionStage] {
            for layout_code in [1, 2] {
                let result = reconcile_layout_route(
                    RouteLayoutState {
                        route,
                        sub_has_articles: true,
                        ..Default::default()
                    },
                    layout_code,
                );
                assert_eq!(result.state.route, route);
                assert!(result.routes.is_none());
            }
        }
    }

    #[test]
    fn search_detail_reconciles_with_origin() {
        let narrow = reconcile_layout_route(
            RouteLayoutState {
                route: Route::Search,
                search_detail: true,
                detail_origin: Some(DetailOrigin::Search),
                ..Default::default()
            },
            1,
        );
        assert_eq!(narrow.state.route, Route::BookDetail);
        assert!(!narrow.state.search_detail);
        assert_eq!(narrow.state.detail_origin, Some(DetailOrigin::Search));
        assert_eq!(
            narrow.routes,
            Some(vec![Route::Shelf, Route::Search, Route::BookDetail])
        );

        let wide = reconcile_layout_route(
            RouteLayoutState {
                route: Route::BookDetail,
                detail_origin: Some(DetailOrigin::Search),
                ..Default::default()
            },
            2,
        );
        assert_eq!(wide.state.route, Route::Search);
        assert!(wide.state.search_detail);
        assert_eq!(wide.routes, Some(vec![Route::Shelf, Route::Search]));

        let home_detail = reconcile_layout_route(
            RouteLayoutState {
                route: Route::BookDetail,
                detail_origin: Some(DetailOrigin::Home),
                ..Default::default()
            },
            2,
        );
        assert_eq!(home_detail.state.route, Route::BookDetail);
        assert!(home_detail.routes.is_none());
    }
}
