# 02 UI 改造增量 × 后端闭环矩阵（阶段 0 骨架 + 阅读页/书源管理校准 + VS-04～VS-07 初检）

- 口径：逐项列出 UI 改造新增/变更的页面、浮层、控件或回调，判定它落到「既有业务闭环 / 合法本地预览 / 后端缺口 / 文档证据偏差」。
- 阅读页（VS-01/VS-02）已由 host-b 完成真实 UI 复核（41 张截图）；书源管理（VS-03 阶段 2 首片）初检由主机 A 静态/轻量 + host-b 真实 UI（49 张截图）复核并发现 GAP-005/006/007，后续 `XY-IMPL-059` 修复并经主机 B 25 张截图复核通过，GAP-005/006/007 关闭、判定 A。其余模块列待排查清单，阶段 3 逐项填表。
- 基础事实：`ReaderUi` 74 个回调已 **74/74** 绑定到 Rust（`host-a/ui_callback_inventory_20261227.txt`）；但“回调已绑定”不等于“业务已落库/闭环”，仍需逐项核对。
- 状态同步（2026-12-27）：阶段 0 快照；阅读设置失败回滚 GAP-001 已由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`。书源管理增量见下方 §1.1（初检基于 `main bb9ba88`，GAP-005/006/007 发现后由 `XY-IMPL-059` 按 `XY-PLAN-018` 修复，主机 B 复核通过并合入 `main`；三项已关闭，合法边界与 OBS-003/004② 保留登记）。找书加书架/搜索详情增量见下方 §1.2（主机 A 初检 `7dc118d` + 主机 B 真实 UI 复核 `844fdca`，GAP-008 P1、GAP-009～012 P2 全部确认）；2026-12-27 用户确认：**GAP-012 移交 VS-16**，GAP-008/009/010/011 + OBS-008 方案已整理为 `XY-PLAN-019`（状态：待确认启动，仅规划未改业务代码/UI/schema/依赖），VS-04 暂不判 A；发现页真实源未接仍归 VS-16/C。后续 VS-04 已由 `XY-IMPL-060` 修复关闭并判 A；VS-05 订阅阅读主机 A 初检见 §1.3（基线 `main 2091113`，新增 GAP-013/014/015 与 OBS-009～011，待 host-b 复核）。 VS-06 基础维护主机 A 初检见 §1.4（基线 `task/vs05-audit-a @ 5fa9943`，新增 GAP-016/017 与 OBS-012～014，待 host-b 复核）。VS-07 统计与首页续读主机 A 初检（含 VS-14/VS-20/Phase 1 首页校准）见 §1.5（基线 `task/vs06-audit-a @ daed518`，新增 GAP-018/019/020/021 与 OBS-015～018，待 host-b 复核）。

## 1. 阅读页（校准）

| UI 增量项 | UI 位置 | 回调/Binder → 后端 | 判定 | 说明 |
|---|---|---|---|---|
| 阅读页进入/返回书架 | `ReaderPage.slint`；书架打开入口 | `ShelfUi.open-book` → `bindings/bookshelf.rs:412` → `open_reading_async`；返回 `leave_reader_session` 保存进度 | A（host-b 实测通过） | 对应 VS-01；见 `01_slice_audit_matrix §2` |
| 翻页/切章并保存进度 | `ReaderPage` 底栏/手势/章节按钮 | `ReaderUi` 翻页/章节回调 → `bindings/reader.rs:1439-1460`、`:1388` → `ReaderFeature` + `save_progress` | A（host-b 实测通过） | 12 项集成测试覆盖 Host 语义；host-b 真实翻页/切章/退出/重启通过 |
| 目录、书签入口、三点菜单 | `ReaderPage` 顶栏/目录浮层 | `ReaderUi` 对应回调已绑定；目录章节跳转走 `ReaderOpenTarget::Anchor` | A（本轮仅核对回调绑定，业务细节归 VS-08/阶段 2） | 不把未逐条核对的业务直接判 D；阶段 2 VS-08 复核 |
| 阅读设置抽屉首页 + 主题/字体/排版/简繁/翻页五子页 | `ReaderSettingsSheet.slint`、`ReaderLayoutSettings.slint`、`ReaderFontSettings.slint`、`ReaderScriptSettings.slint` | 回调 → `bindings/settings.rs` → `ReaderSettingsFeature` → `ReaderSettingsRepository` + `ReaderFeature::apply_settings` | A（主链路，host-b 实测通过）/ D-P2（失败回滚 GAP-001，已修复复核合入） | 成功路径闭环且 host-b 逐项实测通过；阶段 0 发现重排失败时持久化/current/字体 provider 未回滚，已由 `XY-IMPL-058` 修复并复核合入 `main 6c6eac7`，见 `03_gap_register.md` |
| 阅读主题（含豆沙）即时重排并保存 | `ReaderSettingsSheet` 主题子页 | `ReadingTheme` → `commit_settings` → `apply_settings_to_window` → `RenderTheme` → 页图刷新 + 设置保存 | A（host-b 实测通过） | 成功路径静态追溯与 host-b 豆沙主题实测通过 |
| 字体选择/字体包详情/导入入口 | `ReaderFontSettings.slint`、字体详情 | `bindings/fonts.rs:96 apply_font_by_id` → 字体 provider + `run_settings_action(set_font_family)` | A（成功路径，host-b 实测通过）/ GAP-001（失败回滚，已修复复核合入） | host-b 实测思源宋体真实下载、落盘、应用并即时变为宋体；失败 active 回滚已由 `XY-IMPL-058` 修复复核并合入 `main 6c6eac7`；缺字回退/导入属 `XY-PLAN-015` 字体方案独立范围 |
| 对齐、页边距 | `ReaderLayoutSettings.slint` | 仅本地状态；无后端字段消费 | C（合法本地预览，已登记） | 底部说明可见；host-b 实测仅本地 UI 变化、不写 DB；`XY-PLAN-016 Phase 6A`/`XY-IMPL-050` 记录为预览 |
| 自动翻页 | `ReaderSettingsSheet.slint` | 仅本地开关；未接入真实自动翻页 | C（合法本地预览，已登记） | 界面明示「尚未接入真实翻页」，host-b 实测 toast 提示且不写 DB |
| 字距/行距/段距/缩进滑杆 | `ReaderLayoutSettings.slint` | 回调 → `set_letter_spacing_em`/`set_line_height`/`set_paragraph_spacing_em`/`set_first_line_indent_em` | A（host-b 实测通过） | 模型范围规整单测通过；host-b 真实调整字距/行距/段距/缩进并即时重排 |
| 简繁转换 | `ReaderScriptSettings.slint` | `set_script_mode`/`set_script_convert` → 设置持久化 → 排版文本层（`XY-PLAN-015`） | A（host-b 实测通过） | host-b 实测简繁开关与繁体模式后正文即时显示繁体；转换算法实现归 PLAN-015 验证 |
| 搜索/缓存/日志浮层（Phase 6B） | `ReaderSearchSheet`、`ReaderCacheSheet`、`ReaderLogSheet` | 搜索当前章/缓存汇总/会话内日志均由既有/新增 Feature 支撑；回调已绑定 | C（已登记边界：搜索仅当前章原文、缓存只读汇总、日志不落库） | 以 `XY-ARCH-008`/`XY-IMPL-051` 已登记边界为准，不判 D；host-b 已实测缓存浮层真实汇总与清理确认；搜索/日志交互细节归阶段 3 复核 |
| 词典查词浮层（VS-21） | `ReaderText` 选区层、`ReaderDictionarySheet` | `DictionaryFeature` 六态；回调已绑定 | A（回调和状态静态通过，业务细节归阶段 2 VS-21） | 本轮不重复下结论；host-b 注册表盘点已确认回调绑定 |
| 滚动模式 | 阅读设置翻页子页 | `XY-PLAN-015 Phase 7`/`XY-IMPL-053` 已接入 | A（历史口径，host-b 实测可用） | host-b 实测滚动模式滚轮/滚动条/进度保存/重启恢复；不按旧 `XY-IMPL-050` 的 toast 记录判缺 |
| `HomeUi.open_home_discover` 未绑定 | `HomePage.slint` 发现入口 | `app.slint:420` 直接调用 `ExploreUi.navigate-discover()`（已绑定） | E-P2（无用户可见断链） | 未使用的 global 声明；清理归文档/UI 卫生项，不判 D |

## 1.1 书源管理（VS-03 阶段 2 校准）

| UI 增量 | 位置 | 绑定/后端链路 | 判定 | 依据/缺口 |
|---|---|---|---|---|
| 双栏书源页、窄屏单列+模态、搜索/全部/已启用/已停用 chips、行内启停开关 | `SourcePage.slint`、`SourcePanels.slint`、`SourceRoute.slint` | `SearchUi.open-sources` → `bindings/source.rs`；列表来自 `BookSourceFeature` 快照；筛选/搜索为 Binder 本地投影（B）；启停走 `update_source` 持久化；脏态复用「放弃修改？」确认；写后按稳定 `source_id` 对齐编辑项 | **A（GAP-005/007 已修复关闭，`XY-IMPL-059`）**；B 合法本地投影 | 初检发现 GAP-005/007；修复后主机 B 25 张截图复核保存/再导入/行内启停重排不串源、窄屏 toast 位于操作行上方且单击一次保存生效、重启保持；OBS-003/004 见登记 |
| 导入书源模态、错误反馈、成功摘要 toast、文件/网络导入说明 | `SourcePanels.slint SourceImportDialog`、`SourcePage.slint` | `SearchUi.import-sources` → `bindings/source.rs on_import_sources` → `BookSourceFeature::import_json` → `ImportBookSources` / `LegadoBookSourceImport` → SQLite；非法 JSON 固定中文，缺规则等具体校验保留；成功清空关闭并 toast 新增/更新/失败数 | **A（GAP-005/006 已修复关闭，`XY-IMPL-059`）**；C（文件/网络导入未接入，底部有说明） | 主机 B 复核合法导入/再导入幂等、重排后详情仍同一源、非法 JSON 显示「JSON 解析失败，请检查书源 JSON 格式」且无 serde 细节；文件/网络导入仍未接入；占位文案见 OBS-003；不需要真实外网书源 |
| 详情基本设置表单、重置、保存修改、发现分类开关、重新校验/更多 | `SourcePanels.slint SourceDetailPane`、`SourcePage.slint` | 表单本地编辑（B）→ `update-source` 保存走 `UpdateBookSource`（名称/URL 非空）→ SQLite；Store 映射唯一键/不存在原因，Feature 输出动作级安全中文；重置恢复已保存基准并清错；重新校验按已保存字段重投影并清错；更多提示无可用操作 | **A（GAP-005/006 已修复关闭，`XY-IMPL-059`）**；C（重新校验/更多边界已登记） | `XY-IMPL-049 §5` 明确校验胶囊仅配置完整性、不联网；主机 B 复核空名称/重复 URL 仅显示安全中文且 DB 原值不变，重置/筛选/搜索/切换/重新校验/关闭导入后旧错不重现；OBS-004 ①未复现、②经用户确认暂停；`XY-IMPL-049` 已加 toast 当前口径注记 |
| 五项规则校验胶囊 | `SourcePanels.slint`/`bindings/source.rs` | 由已保存 `search_url`/`rule_*` 字段推导；不调用网络/规则执行 | C（已登记边界） | 不等于真实抓取成功，界面/实现记录已说明，不判 D |

## 1.2 找书加书架 / 搜索详情（VS-04 阶段 2 初检）

| UI 增量 | 位置 | 绑定/后端链路 | 判定 | 依据/缺口 |
|---|---|---|---|---|
| 书架/发现 → 搜索入口，双栏搜索+详情（宽屏）与窄屏详情路由、返回按钮 | `SearchPage.slint`、`app.slint` Route 2/3、`bindings/search.rs`、`bindings/book_detail.rs` | `open-search` / `ExploreUi.search-submit` → `SearchUi.open-search`；宽屏保留查询与结果列表+右栏详情，窄屏进 `Route::BookDetail` 并逐级返回；`close-search`/`close-detail` 回退 | **A（主机 B 真实 UI 复核通过：宽/窄屏返回与查询保留）** | 验收链路核对通过；`search_back_label` 未被 SearchPage 消费（OBS-006）；窄屏 `close_detail` 未递增详情/目录代次（OBS-007，低风险） |
| 搜索按钮/回车与结果状态（空结果、部分失败、全失败、重试） | `SearchPage` 搜索按钮/回车/结果列表/失败横幅重试 | `run-search` → `on_run_search` → `execute_search` 后台任务 + `generations.search` → `BookSearchFeature` → `CompositeBookDiscovery`（真实源/夹具双轨） | **A（主链路）+ GAP-010（空词，含 OBS-008 计划）/ GAP-011（错误前缀）（方案 `XY-PLAN-019`，待确认启动）** | `u_p3_real_source_host` 2/0 覆盖真实源搜索/部分失败/全失败不回退夹具；空关键词夹具返回全部 3 本、真实源报「搜索词为空」（`host-a/vs04_probe.txt`）；错误直出英文前缀 |
| 搜索结果点击 → 详情加载/失败重试、右栏/窄屏详情内容 | `BookDetailPage.slint`、`bindings/book_detail.rs`、`BookDetailFeature` | `select-result` → `select_search_result` 取 `detail_key` → `load_detail_key` 后台任务 + `generations.detail_load` 代次 → `BookDetailFeature` → `LoadBookDetail`/`NativeBookDiscovery`；失败重试重新 `load_detail`；详情成功投影书名/作者/来源/类型/简介/目录 | **A（主链路）+ GAP-009（加载成功后残留「正在加载详情…」）/ GAP-011（错误文案前缀）（方案 `XY-PLAN-019`，待确认启动）** | `load_detail_key` 写加载消息，`apply_detail_state Ready` 未清空；`u_p3` 真实源详情 2 章通过；`b_find_and_add_book` 夹具详情通过 |
| 详情分组输入 +「加入书架」按钮（可选分组；重复加入幂等） | `BookDetailPage` 分组输入/加入按钮 | `add-to-shelf` → `on_add_to_shelf` → `detail_mut().add_to_shelf_in_group(&group_name, now)` → `AddBookToShelf::execute_with_group`（`replace_book_with_chapters` → `ensure_group`/`assign_book`）→ `refresh_shelf_view` | **A（合法分组/重复加入幂等）+ GAP-008（P1 非法分组半写入）/ GAP-011（方案 `XY-PLAN-019`，待确认启动）** | `b_find_and_add_book` 1/0：书+4 章落库、重复加入幂等、新组「玄幻」筛选通过；但 `ensure_group` 在写书后，保留名「全部」/超 12 字失败时书和目录已落库，页面仍显示未加入；探针实测确认；`u_p3` 真实源写出 2 章 |
| 详情「更新目录」与「开始阅读」按钮及进度保持 | `BookDetailPage` 操作区 | `update-catalog` → `on_update_catalog` 后台任务 + `generations.detail_catalog` 代次 → `UpdateCatalog` → `fetch_chapters`（空目录保留现有）→ `replace_chapters` + `upsert_book`；`read-detail-book` → `open_reading_async`（无 `book_id` 提示先加入）→ `finish_open_success` | **A（主链路）+ GAP-011（空目录/禁用源错误前缀）（方案 `XY-PLAN-019`，待确认启动）** | `b_find_and_add_book` 更新目录保持 `read_progress` URL/index/offset；`u_p3` 真实源目录更新/开读通过；空目录 `invalid input: 目录为空…` 直出前缀 |
| 书架搜索框与分组 chips（书名/作者/来源名过滤，刷新保持） | `BookshelfPage.slint` 搜索框/分组 chips、`bindings/bookshelf.rs` | 搜索框/分组 chip → `load_filter_with_query`/`load_with_query`/`load_group_with_query` → `BookshelfFeature` 本地过滤（B 本地投影，不写库）；`refresh_shelf_view` 按当前条件重载 | **A（主机 A 轻量测试 + 主机 B 真实 UI 复核通过）** | `b_find_and_add_book` 验证组内过滤/关键词「青衫」/不存在关键词 Empty；`bindings/bookshelf.rs` 已有安全中文清洗（GAP-006 口径）；host-b 补真实输入与重启保持截图 |
| 发现页找书入口：来源列表/分类/书单、发现搜索框回车、错误横幅与重试 | `Pages/DiscoverPage.slint`、`ExploreBooksPage.slint`、`components/DiscoverPanels.slint`、`bindings/explore.rs` | 同步调用 `host.explore_mut()` → `ExploreFeature`（当前仅 `FixtureExploreSource`，`fixture://`）；搜索框回车 `ExploreUi.search-submit` → `open_search_from_discover`；真实非夹具 URL 返回「发现源适配器尚未接入」；真实发现源未接为已登记边界 | **C（真实发现源未接入，界面诚实）+ GAP-012（坏源切好源旧错残留，2026-12-27 用户确认移交 VS-16，不在本轮）+ GAP-010（空回车静默）/ GAP-011（前缀）（方案 `XY-PLAN-019`，待确认启动）** | `o_explore` 6/0；探针实测坏源报错后切示例源分类 Ready 仍保留旧错误；未来接真实源须复用 `AsyncTasks`+代次（`XY-IMPL-031/032`）；空搜索 `open_search` 返回 None 无提示 |

## 1.3 订阅阅读（VS-05 阶段 2 初检）

| UI 增量 | 位置 | 绑定/后端链路 | 判定 | 依据/缺口 |
|---|---|---|---|---|
| 双栏订阅首页/窄屏源列表、源筛选（全部/失败）、源徽标/未读、10 个回调绑定 | `SubscriptionPage.slint`、`SubscriptionSourcesPage/ArticlesPage.slint`、`SubscriptionWorkspace.slint`、`SubscriptionPanels.slint`、`app.slint` | `open-subscriptions`/`select-subscription-source`/`set-subscription-filter`/`refresh-subscription`/`open-add-subscription`/`close-add-subscription`/`add-subscription`/`close-subscription-resource`/`close-subscription-stage` 等由 `bindings/subscription.rs` 绑定；源列表/计数来自 `SubscriptionFeature::load_sources`，分类来自当前源条目去重，筛选/列表/网格/limit 为 Binder 本地投影 | **A（主链路）+ C（跨源未读总数取不到显示未读 — 并禁用筛选）+ OBS-011（源行 state 仅 accessible-label）** | `d_subscription` 1/0、`u_p4` 2/0；源筛选/分类/列表网格/加载更多为合法本地投影；`XY-IMPL-048 §4.1/§6` 已登记跨源未读边界 |
| 添加订阅弹窗（URL/名称/分组/类型）与成功/失败消息 | `SubscriptionAddDialog.slint`、`SubscriptionWorkspace.slint` | `add-subscription` → `on_add_subscription` → `AddSubscriptionSource` → `upsert_subscription_source`（同 URL 幂等保留状态/分组去重/空名回落 URL）；失败写 `sub_message`；成功仅清空表单、刷新源、写消息 | **GAP-014（空 URL/错误英文前缀，P2）+ GAP-015（成功不关闭弹窗/不选中新源/筛选失败时新源隐藏，P2 待 host-b 确认）+ OBS-009（「站点标题」「媒体页」文案不符）** | 原型 `submitAddSubscription()` 要求关闭弹窗+选中新源+筛选复位全部+toast；`d_subscription` 幂等/去重通过；探针空 URL 返回 `invalid input: 订阅地址不能为空`；`XY-IMPL-005/048` 旧路径映射随 GAP-004 暂停 |
| 刷新订阅（异步+代次）与失败保留旧条目/持久化错误 | 刷新按钮、`SubscriptionWorkspace` 消息条、`bindings/subscription.rs`、`AsyncTasks`、`generations.subscription_refresh` | `refresh-subscription` → `prepare_refresh_source` 后台任务 → `RefreshSubscription` → `CompositeFeedFetch`（fixture 走夹具；http(s) 走 `RealFeedFetch` RSS/Atom/RDF 无回退）→ 单事务 upsert 或 `record_refresh_failure`；回调按代次丢弃过期结果并重载列表 | **A（核心行为/真实回环抓取）+ GAP-014（错误串直出英文前缀+fixture URL 并写入 last_update_error）** | `d_subscription` 3 条→4 条（新增 1/更新 3）保留已读偏移；`u_p4_dictionary_feed_host` 2/0 覆盖本地回环 500/坏 XML 保留旧条目；`feed_fetch` 4/0；Phase 4 截图 `refresh-failed-1280x800.png` 见原始错误串；真实外网未验证（受限） |
| 动态分类、资源列表/网格、加载更多、资源详情（10 个回调之一） | `SubscriptionArticlesPage.slint`、`SubscriptionResourcePage.slint`、`SubscriptionPanels.slint`、`bindings/subscription.rs` | 分类由当前源 `group_name` 去重（全部+动态）；`set-subscription-view`/`load-more` 本地投影；`open-subscription-resource` 查当前源条目投影标题/分类/类型/来源·时间/摘要/主按钮；`open-subscription-stage` 进舞台 | **A（主链路静态/测试核对，视觉与详情待 host-b 真实 UI 确认）** | `XY-IMPL-048 §4` 动态分类/资源直达；`d_subscription` 断言分类/预读/网格切换；无硬编码分类 |
| 内容舞台：文章分页进度/末页已读，音频/视频/漫画/图片占位与进度保存/标记已读 | `SubscriptionStagePage.slint`、`SubscriptionReaderPage.slint`、`bindings/subscription.rs`、`SubscriptionFeature`/`media.rs` | `open-subscription-stage` → `open_article`（`LoadSubscriptionArticle` 分页/恢复）→ `apply_subscription_reader`；`prev/next` 文章走页，末页自动已读；媒体本地步进/保存 `save_media_progress`；`save-reader-progress`/`mark-read` 持久化 | **A（文章分页/媒体进度）+ GAP-013（文章「标记已读」无效且虚假成功，单页文章不可达）+ C（媒体占位无真实播放/漫画图片）** | 探针 `article_manual_mark_read save_ok=true / is_read_after=false / progress_after=0`；单页 `next_ok=false` 且手动保存仍 false；`d_subscription` 覆盖文章末页自动已读、音频/漫画进度与重启保持；`XY-IMPL-048 §6` 媒体占位已登记 |
| 宽/窄屏路由 5/6/7/16/17、逐级返回、重启恢复与前进恢复 | `SubscriptionWorkspace.slint`、`SubscriptionRoutes.slint`、`bindings/restore.rs`、`shell/window.rs`、`navigation.rs` | 宽屏选源留双栏，窄屏 `push` 路由 6；资源/舞台 `push` 16/17；`close-*` 回退并重载当前源；`restore_navigation` 用 `sub_source_id`/`sub_article_id` 恢复；`navigate_forward` 先打开订阅清空 article_id（OBS-010） | **A（主链路/逐级返回/重启恢复）+ OBS-010（Alt+Right 前进恢复 16/17 掉回订阅首页）** | `d_subscription` 重开 DB 保持；静态核对 `restore.rs`；OBS-010 待 host-b 动态确认 |
| 已知能力边界：源编辑/停用/删除/置顶、搜索源/条目、收藏/阅读记录、OPML 导入导出、真实媒体播放 | 界面「更多」提示暂无操作；OPML 无入口；媒体舞台占位说明 | 不伪造菜单；`XY-IMPL-005 §5`、`XY-IMPL-048 §6`、`XY-DESIGN-004 §3.3/§5`、`XY-SPEC-007` P1 | **C（已登记，不判 D）** | 与 `03_gap_register.md` 一致；OPML 库存在但无 UI 不判断链 |

## 1.4 基础维护 / 缓存 / 备份恢复 / 诊断 / 应用外观（VS-06 阶段 2 初检，叠加 VS-15/18/19 增量）

| UI 增量 | 位置 | 绑定/后端链路 | 判定 | 依据/缺口 |
|---|---|---|---|---|
| 维护页统一入口与分区（应用外观/缓存概览/分 kind 行/诊断/备份与恢复/功能入口）、返回书架 | `MaintenancePage.slint`（527 行）、`page_ui.slint`（`MaintenanceUi` 18 属性/15 回调）、`app.slint`（路由 11、账户菜单/侧栏入口，742≤760）、`bindings/maintenance.rs`（436 行）、`navigation.rs`/`restore.rs`/`shell/window.rs` | `open-maintenance`/`close-maintenance`/`refresh-cache`/`request-clear-cache`/`request-clear-all-cache`/`export-backup`/`export-diagnostics`/`restore-backup`/`cancel-restore`/`open-maintenance-entry` → `MaintenanceFeature` + 用例；从阅读页进入先 `leave_reader_session` 保存进度再推路由；启动恢复 Route::Maintenance；`open-entry` 0→书签、1→首页、2..=4→规则中心真实页 | **A（主链路静态/轻量）+ GAP-016（失败文案）+ GAP-017（关闭重进虚假「已取消恢复」）；主链路真实 UI 待 host-b** | `e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0；`XY-IMPL-007/024` 旧路径映射；原型账户菜单设置/备份/外观/缓存/诊断说明由维护页对应分区承接 |
| 缓存概览 6 类（章节/图片/音频/视频/文章/其他）、分 kind 行清理、清理全部、刷新、二次确认 | `MaintenancePage.slint` 缓存区与 kind 行、`bindings/confirm.rs`、`bindings/maintenance.rs` | 概览/清理/全量确认 → `PendingConfirm::ClearCache` → `MaintenanceFeature::{load,refresh_cache_overview,clear_cache}` → `DefaultCacheRepository::{overview,clear}`（Blob 先删、失败保留行）；`Other` 行仅展示；空态禁用清理全部 | **A（核心行为/二次确认/不变量）+ GAP-016（清理失败直出 `storage error:`+key+绝对路径）+ C（`cache_entries` 不统计/不清理、无配额/LRU/TTL）** | `q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0；旧截图 `vs-18/13_clear_audio_failed_720.png` 含 `storage error:`；探针 `clear_cache_snapshot_error` 含 key/路径/os error |
| 备份与恢复：最近备份摘要、导出备份、两段确认恢复、取消、恢复后提示/降级警告 | `MaintenancePage.slint` 备份卡、`bindings/maintenance.rs`、`bindings/restore.rs` | `export-backup` → `MaintenanceFeature::export_backup` → `CreateBackup` → `DefaultBackupRepository::create_backup` → `FileBackupArchive::write`（manifest/schema/版本/18 数据集，排除缓存与正文）；`restore-backup` → `request_restore`（只读 pending）→ 确认态 → `confirm_restore` → `RestoreBackup`（单事务、拒绝不兼容/未知列/FK 失败、重建汇总、恢复后清章节缓存失败降级）；`cancel_restore`；`load` 读最近备份 | **A（核心行为/事务/拒绝保留）+ GAP-016（不兼容/损坏/导出失败文案）+ GAP-017（无 pending 关闭也写「已取消恢复」）+ OBS-014（备份累积/进页全量解析）** | `e_basic_maintenance` 7/0（roundtrip/版本拒绝/latest 跳过损坏/未知列拒绝/缓存清理失败降级）；探针 `initial_backup_message=None`→关闭重进 `Some("已取消恢复")`；`invalid input: 备份格式版本不兼容`；`chapter content unavailable: Not a directory (os error 20)` |
| 诊断导出：生成报告并提示路径，不修改业务数据 | `MaintenancePage.slint` 诊断卡、`bindings/maintenance.rs` | `export-diagnostics` → `MaintenanceFeature::export_diagnostics` → `ExportDiagnosticReport` → `DiagnosticService::{collect_snapshot,write_report}`（版本/schema/12 项计数/最近备份摘要，不含正文/规则/书签）；`latest_backup` 失败不阻断；Binder 失败时又用 `error.to_string()` 覆盖安全投影 | **A（报告内容/写入）+ GAP-016（导出失败 `storage error:`+OS 错误）+ OBS-012（成功消息绝对路径、单行省略易截断）+ OBS-013（诊断卡高度偏紧待 host-b）** | `n_export_diagnostics` 3/0；探针 `diagnostics_message=诊断报告已导出：/tmp/.tmpDJWOff/cache/diagnostics/xingyue-diagnostic-2000.txt`、`diagnostics_message_contains_abs_path=true`；`export_diagnostics_error_display=storage error: 创建诊断目录失败：File exists (os error 17)` |
| 应用外观基础设置（主题/字体缩放/封面/书架密度）即时生效、持久化、与阅读设置隔离、恢复重载 | `MaintenancePage.slint` 顶部外观区、`bindings/appearance.rs`（159 行）、`features/settings/appearance.rs` | 4 组 setter → `AppearanceFeature` → `DefaultSettingsRepository`（`appearance.settings`，不写 `reader.settings`）→ 壳层主题/字号/封面/密度投影；保存失败保留旧值并显示 `appearance.error`（`clean_error_text` 去前缀仍可能含细节，归 GAP-016 同口径）；恢复后重载 | **A（主链路/隔离/持久化）+ GAP-016 同口径（错误细节）+ OBS-013（错误态高度待 host-b）** | `r_appearance` 5/0（默认/隔离/损坏保留存储/备份恢复/封面透传）；`ui/page_ui.slint` 4 回调绑定；`XY-IMPL-024` 验收；历史 `vs-19` 20 张截图覆盖主题/缩放/密度/深浅 |
| 功能入口真实跳转：书签/阅读记录/替换净化/TXT 目录/词典；未知索引不崩 | `MaintenancePage.slint` 功能入口卡、`bindings/maintenance.rs`、`MaintenanceFeature::open_entry` | `open-entry(index)` → 0 书签页、1 首页、2..=4 规则中心对应子页；`e_basic_maintenance::...entries_are_honest` 覆盖 0..4/99 | **A（静态/轻量）+ E 文档漂移（`XY-IMPL-007 §4` 旧“仅提示保留”，归 GAP-004 暂停类）** | 无假入口；未知索引返回提示不崩 |
| 布局/原型与状态生命周期（宽窄屏/滚动、关闭重进、确认态、诊断卡高度） | `MaintenancePage.slint`（ScrollView、卡片/确认态高度）、`app.slint`、`bindings/maintenance.rs` | 路由/状态投影；`on_close_maintenance` 无条件 `cancel_restore()`；`MaintenancePage` 固定高度诊断卡 104px（内容 preferred 约 120/148px）；`Theme.*` token | **GAP-017（D/UI-P2）+ OBS-013（待 host-b 真实 UI 确认按钮压缩/贴底）+ OBS-014（备份文件累积）** | 探针与代码行测量；既有 `vs-18` 截图仅见历史按钮贴底，合并后需 host-b 宽 1280×800/窄 720×520/960×700 重拍 |
| 已知能力边界（C，不判 D） | 维护页说明/原型对应区域 | 完整书架导出/导入、WebDAV、日志中心（`XY-IMPL-016 §5` P2）；备份多份选择/删除/文件选择 UI（`XY-IMPL-007 §6` P1）；`cache_entries` 不统计清理、无配额/LRU/TTL、生产仅写章节缓存（`XY-IMPL-023 §7`） | **C（已登记边界）** | 界面如实说明；不伪造菜单；`XY-IMPL-007/016/023/024` 旧路径/12 数据集/入口描述历史漂移同 GAP-004 |

## 1.5 统计与首页续读 / 首页补全 / 首页补缺 / UI Phase 1 首页校准（VS-07 综合初检，叠加 VS-14/VS-20 增量）

| UI 增量 | 位置 | 绑定/后端链路 | 判定 | 依据/缺口 |
|---|---|---|---|---|
| 首页六区块与纸墨视觉校准（继续阅读/三统计卡/最近阅读/阅读记录/本地读者/今日一句/编辑推荐；双栏≥900、滚动/空态） | `HomePage.slint`（596 行）、`page_ui.slint`（`HomeUi` 13 属性/12 回调）、`app.slint`（路由 8/侧栏/回调，742≤760）、`theme.slint` token | `open-home` → `bindings/home.rs open_home_view` → `HomeFeature::prepare_refresh/apply_refresh_result`；`HomeUi` 回调转 `open-home-book`/`open-home-book-detail`/`open-home-detail`/`open-home-discover`/`refresh-home`/源切换/目标编辑/`close-home`；`open_home_discover` 全局声明未用但 `app.slint` 直连 `ExploreUi.navigate-discover()`（既有 E） | **A（六区块布局/投影与回调绑定静态/轻量）+ GAP-020（今日一句写死原型引文与《山河入卷》第二章）+ OBS-018（默认文案等小口径）** | `ui_gate` 742 0/0；`phase1-shell/home-1280x800.png` 空库仍展示今日一句；`XY-PLAN-016` Phase 1 六区块范围；书签区块/本周/累计读完/连续天数/进度% 属 C 后续数据切片 |
| 继续阅读/最近阅读续读与打开失败留首页 | `HomePage.slint` 继续阅读大卡/最近阅读行（`open-home-book(index)`）、空态「去发现」 | `bindings/home.rs {home_book_ids(仅 recent), open_home_book}` → `ReaderOpenTarget::Resume(book_id)` → `open_reading_async`（阅读页/进度/会话）；失败回调 `set_home_error`/`set_error_text` 保持 Home 路由 | **A（续读命中最近 recent 列表、失败停留首页）+ GAP-019（打开失败前缀 `打开书籍失败：chapter content unavailable: ...`）** | `s_vs20_home_goal`、`f_home_statistics` 删除书不进 recent；探针缺章书 `last_error` 原样 |
| 阅读记录行/“全部记录 ›”/“查看书架”导航 | `HomePage.slint` 记录行 `open-home-book-detail(item.index)`、`:452`「全部记录」`open-home-book-detail(0)`、继续卡/空态「查看书架」`close-home` | `bindings/home.rs` `home_book_ids` 只来自 `snapshot.recent`，records 投影丢弃 `session.book_id`，回调按 record 下标查 recent；`open_home_view` 从 `Maintenance` 进入保留栈 `[Shelf,Maintenance,Home]`，`close_home` 走 `routes.back()` 回维护页 | **GAP-018（D/UI-P2，探针+静态确认）** | 探针 recent=[A,B,C]/records=[A,A,B,C] → 记录 1 A→B、记录 3 C 越界无响应；全部记录实际打开 recent[0] 非 records[0]；维护页入口「查看书架」回维护页；`XY-IMPL-042 §4.5` 仅登记暂映射待独立记录页，记录行与查看书架属未登记错绑/错路由 |
| 三统计卡（今日阅读/阅读目标/数据概览）+ 目标编辑（时长/字数/保存/清除/取消）+ 进度条 | `HomePage.slint` 三卡与 `goal-editing` 内联输入、目标卡点击展开 | `bindings/home.rs` 目标回调 → `HomeFeature::{open_goal_editor,save_reading_goal,clear_reading_goal,cancel_goal_editor}` → `SaveReadingGoal`/`LoadReadingGoal` 校验 1..=1440 分、1..=1_000_000 字 → `DefaultSettingsRepository`（`app_settings.reading.goal`）；`GoalProgress` 向下取整 clamp 0..=100；`LoadReadingHome` 聚合今日/累计/最近/记录/目标 | **A（校验/持久化/进度/清除/跨重启/备份保留）+ OBS-015（取消后校验错误残留）+ GAP-019（存储错误原文）+ GAP-021（损坏 goal 阻断本地聚合、部分失败 stale 误清）** | `s_vs20_home_goal` 7/0；探针 `goal_invalid_error` 中文正确、`goal_cancel_after_invalid error_still=...`；损坏 goal 错串与空首页见 `host-a/vs07_probe.txt` |
| 本地日期汇总（今日统计/跨午夜/时区偏移标记/备份恢复重建） | 首页今日阅读卡、三统计/最近/记录数据；无独立 UI 控件 | `LocalDateProvider`（chrono，仅 Platform）注入 Store/用例；`open_home_view/refresh_home_async`、启动、恢复后调 `Host::ensure_local_date_summaries` → `stats.local_date_offset_min` 比对/全量重建；`reading_sessions.start_at` 按本地日期归日；备份恢复重建派生汇总 | **A（归日/偏移重算/持久化/恢复重建）+ OBS-016（首页只 stderr、Host `.ok().flatten()` 吞标记读错，与 `XY-IMPL-025 §4` 偏差）** | `s_vs20_home_goal::{local_date_cross_midnight_and_offset_change_rebuilds_today_totals,backup_restore_rebuilds_summaries_and_rechecks_offset_marker}` 5/0 中覆盖；不监听运行中午夜/时区变更为 C 边界 |
| 编辑推荐：按源汇总/源切换/刷新/推荐卡进详情/去发现 | `HomePage.slint` 右列编辑推荐（`2×2`、源标签、切换/刷新、空态、去发现）+ 推荐卡 | `refresh-home`/`cycle-source-home`/`open-home-detail(idx)`/`open-home-discover` → `HomeFeature::{prepare_refresh,apply_refresh_result,cycle_source,open_recommendation_detail}` → `SearchBooks::execute("")` → `BookDiscoveryPort::search_books`；推荐成功按 `source_name/source_key` 分组筛选；失败保留上次成功并 `stale=true`（首次空态）；推荐详情走 `LoadBookDetailForBook`（`detail_key=shelf:{id}`）/`detail_from_home` 返回 `open_home_view` | **A（推荐加载/源切换/刷新保旧/详情返回）+ GAP-019（全源失败直出 `测试源（search）：...` 等内部串；Storage 前缀）+ GAP-021（推荐成功清 stale 掩盖本地失败）+ OBS-017（推荐 `SearchBooks("")` 夹具口径/真实源空词与部分源失败）** | `m_home_completion` 3/0、`s_vs20_home_goal` 刷新保旧/同名源筛选通过；探针 `refresh_storage_error`/`refresh_all_sources_failed`；真实源推荐未接为 `XY-IMPL-025 §8` C 边界 |
| 本地读者卡/今日一句卡 | `HomePage.slint` 本地读者（连续阅读标识、累计小时/最近本数/推荐本数/本地数据胶囊）；今日一句（引文+书名/章节署名） | 本地读者数字由 `overview`/`recent`/`recommendations` 实际长度投影，无假数字；今日一句无任何绑定，静态写死 `“书页翻过去的声音，像小雨落在旧瓦上。”—《山河入卷》第二章` | **A（本地读者真实投影）+ GAP-020（今日一句写死原型引文，空白库仍展示，与 `XY-PLAN-016` 不写死演示数据、`XY-IMPL-052 §5` 冲突）** | 空白库截图 `phase1-shell/home-1280x800.png` 已读/最近 0 本仍展示；`HomePage.slint:557-558`；需产品定夺真实摘录/隐藏空态/固定文案去署名 |
| 首页错误条与状态投影（home-error/错误样式/目标校验） | `HomePage.slint` 顶部 `StatusBanner`、编辑输入行（`root.error` 与输入占位） | `HomeFeature` 将本地聚合错误 `error.user_message()`、推荐错误 `SourceFailure::Display`/`ReadingError::user_message()` 拼 `；`，Binder 投影 `home_error`；`stale` 仅来源推荐失败；目标保存/清除/打开书失败错误均直出 | **GAP-019（D/E-P2 文案直出英文前缀/内部细节）+ GAP-021（本地聚合失败被推荐成功覆盖 stale）+ OBS-015（取消编辑残留错误）** | 探针 4 类原文与 `host-a/vs07_probe.txt`；需复用 `safe_error_text`，不动全局 `ReadingError::user_message()` |
| 首页书签区块 / 本周阅读 / 累计读完 / 连续天数 / 进度百分比 / 独立阅读记录页 / 真实推荐源 | 最新整合原型首页右/左列与“全部记录”；当前六区块实现范围 | 当前 `XY-PLAN-016` Phase 1 明确只回归校准六区块，不新增结构/数据切片；`XY-IMPL-042 §4.3` 登记缺失指标数据切片；全局书签仓储存在但未接首页；独立记录页/真实推荐发现归后续切片/VS-16；`XY-IMPL-025 §8` 已知边界 | **C（已登记边界，不判 D）** | 不伪造缺失指标；当前用「今日阅读/阅读目标/数据概览」真实数据替代原型未落地指标，记录「全部记录」暂映射待替换；真实 UI 增量待后续 UI 计划，不在本轮补后台 |

## 1.6 书签（VS-08 阶段 2 初检，叠加独立书签页/阅读抽屉/三点菜单 UI 增量）

| UI 增量 | 位置 | 绑定/后端链路 | 判定 | 依据/缺口 |
|---|---|---|---|---|
| 阅读页三点菜单第 4 项「添加书签/移除书签」 | `ReaderPage.slint:913` `ReaderMenuItem`；`ReaderUi` `bookmarked-current`/`toggle-bookmark` | `on_toggle_bookmark` → 当前书/章/`reader.offset()`/摘录 → `BookmarkFeature::toggle`（同锚点存在则删否则插）→ 关闭三点菜单 → `refresh_after_action`/`refresh_reader_meta` 同步状态 → 阅读日志 + toast「已添加/已移除书签」；失败 `error.to_string()` | **A（幂等/状态同步/日志/toast）+ GAP-024（失败直出英文前缀）** | `g_bookmarks` 3/0；探针 `toggle_same_anchor_outcome=Ok(true)` 二次移除；旧构建辅助截图菜单/ toast；`XY-DESIGN-006 §2.2` |
| 阅读页左侧抽屉「目录/书签」页签（数量徽标、副标题、当前位置、空态、直接删除） | `ReaderPage.slint:920,1033-1070`；`page_ui.slint` `ReaderBookmarkItem`/`reader-bookmark-*`；`BookmarkUi` 仅独立页 | `refresh_reader_meta` → `BookmarkFeature::load_for_book(book_id)`（按 `chapter_index ASC, chapter_offset ASC`）+ `refresh_current` 匹配当前书/章/偏移 → 投影 `display_title=第N章·章名[·当前位置]`、`display_subtitle=偏移 N · 摘录`、副标题 `N 个书签 · 按章节与偏移排序`、徽标 `书签 · N`；点击主体 `on_open_reader_bookmark` → `ReaderOpenTarget::Anchor`；右侧删除 `on_remove_reader_bookmark` 直接 `remove` 无确认 → `refresh_reader_meta` + toast；错误 `跳转书签失败：{error}` / `error.to_string()` | **A（排序/数量/当前位置/跳转/直删/同步）+ GAP-024（失败文案）；“偏移 N/按章节与偏移排序”而非原型“第 N 屏/按章节与屏排序”为 `XY-IMPL-020 §7.2` 已登记 C 边界** | 探针 `per_book_order=[书A ch0 off10, 书A ch1 off20]`；`g_bookmarks` 跳转断言；旧构建辅助截图抽屉页签；`XY-IMPL-020 §7.2`、`XY-DESIGN-006 §2.1/补充7` |
| 独立书签页（维护页功能入口进入）：标题/说明/空态/列表行/删除/返回 | `BookmarksPage.slint`（202 行）、`page_ui.slint` `BookmarkUi`、`app.slint` 路由 9、`MaintenancePage.slint:503` 功能入口「书签」 | `maintenance.rs:412-413` `open_bookmarks_view` → `BookmarkFeature::load_all`（全局 `updated_at DESC`）→ `apply_bookmark_snapshot`（完整条目标题 `书 · 章 · 偏移 N`、摘录、删除按钮）+ 清空界面消息 → `routes.push(Bookmarks)`；`close-bookmarks` → `routes.back()`；行点击 `on_open_bookmark` → Anchor 跳转，失败 `跳转书签失败：{error}`；删除 `on_remove_bookmark` → `PendingConfirm::DeleteBookmark(index)`（「确认删除？」「删除后该书签不可恢复。」）→ `remove_bookmark_confirmed` → `remove` + `load_all` 刷新，失败 `删除书签失败：{error}` | **A（入口/空态/列表/跳转/二次确认删除/刷新布局）+ GAP-022（固定「← 书架」实际返回设置与维护）+ GAP-023（说明“按书籍与阅读位置排序”与实际最近更新排序相反）+ GAP-024（加载/跳转/删除错误直出）+ OBS-020（旧成功条残留）** | 探针 `global_order` 跨书交错且 `global_matches_recent_update_order=true`；`XY-IMPL-009` 最近更新口径；旧构建辅助截图独立页+点「← 书架」落回维护页；`BookmarksPage.slint:44/58`、`open_bookmarks_view` 注释“返回回到维护页”；`XY-SPEC-004 M12` |
| 书签错误提示（`bookmark-error`/`status_banner`/阅读页错误条） | `BookmarksPage` 错误占位、`ReaderPage` 错误条、`reader_toast` | `BookmarkFeature` 5 处 `error.user_message()`、Binder 3 处直出、阅读抽屉 2 处直出；探针实测 `storage error: SQLITE_BUSY: database is locked`、`chapter content unavailable: content source error: ... <uuid>` | **GAP-024（D/E-P2，与 GAP-019/016/014 同族）** | `host-a/vs08_probe.txt` 原文；应统一复用 `safe_error_text`，内部错误仅日志 |
| 书签入口/回退路由语义 | `bindings/bookmark.rs` `open_bookmarks_view`/`on_close_bookmarks`；`restore.rs:334`；`navigation.rs` 路由 9；`app.slint` | 维护页入口栈 `[Shelf,Maintenance,Bookmarks]` → `routes.back()` 回 Maintenance；启动恢复 `Route::Bookmarks` 栈 `[Shelf,Bookmarks]` → 回 Shelf；页面按钮固定「← 书架」只匹配恢复路径 | **GAP-022（D/UI-P2，与 GAP-018(c) 同类）** | 修复需产品确认是改文案（动态/「← 返回」）还是改动作显式回书架并同步规范；补两条入口路径 UI 回归 |
| 书签入口边界：首页书签区块 / 高亮笔记 / 备注编辑 / 搜索 / 云同步 | 整合原型首页书签区块；`bookmarks.note` 字段 | 当前 `XY-PLAN-016 Phase 1` 只回归首页六区块、`XY-IMPL-042 §4.3` 列后续数据切片；`XY-IMPL-009` 明确 `book_marks` 高亮/笔记、`note` 编辑、搜索、云同步暂不做；`bookmarks` 表无 `book_marks` | **C（已登记边界，不判 D）** | 首页书签区块已随 VS-07 边界登记，不重复建缺口；抽屉直删无确认符合 `XY-DESIGN-006 §2.1`；滚动/重排按原文偏移定位（`XY-DESIGN-006` 补充 7/`XY-IMPL-053`） |

## 2. 阅读页观察项（host-b 实测后判定，不改代码）

| 观察项 | 实测现象 | 判定/依据 |
|---|---|---|
| 顶栏返回箭头单击行为 | chrome 可见时单击箭头与返回键共用 `reader_back`：先收起 chrome，箭头随之不可见；之后需 Esc/返回键两次（toast 确认）回书架 | **符合现行文档，不判 D**：`XY-ARCH-008` §返回语义第 5 条明确「阅读页先关工具栏，再按再按一次返回书架规则处理」；`bindings/reader.rs:1353-1385`、`1562`。如产品希望桌面箭头单击直接回书架，属于交互口径调整，需另行确认，本轮不改 |
| 滚动模式 400ms 节流保存 | 滚轮/拖动按 400ms 节流保存；最后停住后若不再滚动/释放滚动条/切章/退出，最后一次偏移不会立即落盘；退出阅读前会立即保存 | **已登记实现边界，不判 D**：`XY-IMPL-053 §3` 明确「滚轮/拖动按 400ms 节流保存，滚动条释放、翻屏/切章前、退出阅读前立即保存」；host-b 重启前最后滚动已落盘（offset 981）。若需增加 trailing save 可列为后续体验优化，非本轮缺陷 |

## 3. 其余 UI 模块待排查清单（阶段 3）

> 以下各模块仅列出待核对范围，本轮**未**做业务闭环判定；由阶段 3 逐项落到五层追溯表。

- 书架/分组/编辑态/批量操作/更新目录/书源入口（VS-12/17）
- 发现页（VS-16，待排查；找书加书架/搜索与详情增量已见 §1.2，GAP-012 已按用户 2026-12-27 决定移交 VS-16）
- 订阅源、分类动态拉取、资源直达（VS-05）：主机 A 初检完成，见 §1.3；GAP-013/014/015 与 OBS-009～011 待 host-b 复核与用户确认（暂不判 A）。
- 规则管理、替换净化、换源（VS-09/10/11；书源管理已随 VS-03 校准，见 §1.1）
- 本地导入、添加 URL、导出与诊断（VS-13/15）
- 目录/书签/三点菜单（VS-08）：主机 A 初检完成，见 §1.6；GAP-022/023/024 与 OBS-019/020 待 host-b 复核与用户确认（暂不判 A）；统计与首页续读已见 §1.5，含 VS-14/VS-20 首页增量
- 维护页/缓存/备份恢复/诊断（VS-06/15/18）与应用外观（VS-19）：主机 A VS-06 初检见 §1.4（基础维护+VS-15/18/19 维护页增量）；日志中心（P2 边界）与真实 UI 待阶段 3/host-b 复核
- 应用外观基础设置与账户菜单（VS-19；桌面 4 项侧栏 + 头像菜单、窄屏 5 项的响应式断点关系）
- 词典查词业务闭环（VS-21）
- 所有 Slint 本地状态专项审计（区分 B 合法预览 / D 假闭环 / E 文案缺失）

## 4. 机械盘点补充

- 根窗口 6/6 callback 已由 Rust `on_*` 绑定。
- `export global` 总 226 个 callback（去重 221），Rust handler 229；唯一未绑定 `HomeUi.open_home_discover` 已核对为未使用声明。
- 后续阶段 3 需把“回调已绑定”进一步细化为“有真实 Feature/用例/仓储/证据”或“合法本地预览”，避免以绑定数代替闭环结论。

## 4. 状态同步补充（2026-12-27 GAP-005～007 修复完成）

- 书源管理 §1.1 三项缺口已由 `XY-IMPL-059` 修复并经主机 B 复核关闭，判定由 D-P2/A- 更新为 A；证据 `docs/test/evidence/vs03-gap-fix-20261227/`（主机 B 25 张截图覆盖重排、错误文案/清错、窄屏 toast 避让与一次点击、重启）。
- 保留项：文件/网络导入未接入（C）、规则校验胶囊不联网（C）、OBS-003/OBS-004② 经用户确认三项一起暂停（保留登记）；`XY-IMPL-049` 的旧 toast 点击关闭口径已加注由 GAP-007 取代。

## 5. 状态同步补充（2026-12-27 VS-04 主机 A 初检）

- 找书加书架 §1.2 主链路（搜索/详情只读、加入书架、更新目录保进度、书架搜索分组过滤）轻量测试通过，但发现 GAP-008（P1 非法分组半写入）与 GAP-009～012（P2），主机 B 真实 UI 复核（`task/vs04-audit-b` @ `844fdca`，37 张截图）确认 GAP-008/009/010/011/012，主链路/重启保持通过，补充 OBS-008（真实源全失败与空结果占位并存）；初检不判 A，暂不判 A；2026-12-27 用户决定 GAP-012 移交 VS-16，GAP-008/009/010/011 + OBS-008 方案 `XY-PLAN-019` 已整理·待确认启动（仅规划，未改业务代码/UI/schema/依赖）。
- 证据 `docs/test/evidence/ui-backend-audit-20261227/06_vs04_audit.md`、`host-a/vs04_*`、`remote-vs04-b.md`、`remote-vs04-b-*`（37 张截图/日志/DB 快照）；主机 A 独立干净集成工作树复核并快进合入 `main`。

## 6. 状态同步补充（2026-12-27 VS-04 修复方案落库）

- 用户决定：**GAP-012 移交 VS-16**（不纳入 VS-04 本批修复）；GAP-008/009/010/011 + OBS-008 纳入 `docs/plan/XY-PLAN-019_VS04找书加书架缺口GAP-008至011修复方案_v1.0.md`（状态：已整理·待确认启动；仅规划，未改业务代码/UI/schema/依赖）。
- 规划中的 UI 状态调整（尚未实施）：`SearchUi`/`SearchPage` 增加搜索状态投影以在错误态隐藏「换个关键词再试试」空占位并控制重试按钮（OBS-008）；发现页新增 `ExploreUi.discover-search-error` 投影显示空搜索提示「请输入搜索关键词」；保持纸墨视觉 token 与最新整合原型结构，`BookDetailPage.slint` 不改，`app.slint` 当前 741 行须 ≤760。
- VS-04 当前状态：初检 + 主机 B 真实 UI 复核完成；修复方案待确认启动；暂不判 A；OBS-005 随 GAP-004 暂停，OBS-006/OBS-007 默认不纳入本轮。

## 7. 状态同步补充（2026-12-27 VS-04 实施/复核与 N1～N3）

- 搜索/详情/发现增量（§1.2）：`XY-PLAN-019` 的 GAP-008～011 + OBS-008 已由主机 A 实现、主机 B 复核生效；UI 状态调整（`SearchUi.search-state`、`ExploreUi.discover-search-error` 提示与错误态隐藏空占位）均已落地并经真实 UI 验证；搜索/详情/发现错误文案为安全中文。
- 主机 B 复核新增 UI 问题：**N1** 搜索错误态隐藏占位后错误横幅/重试被推到底部（`SearchPage.slint` 补错误态透明 `vertical-stretch` 占位）；**N2** 宽屏发现空源态新增提示后分组 chips 下坠（`DiscoverPanels.slint` 提示与 chips 固定非拉伸并补空源态透明弹性占位）；**N3** 空白关键词输入框未清空（`bindings/search.rs` 空词分支 `set_search_query("")`）。用户已确认 N1/N3/N2 一起修，方案 `XY-PLAN-020`（已确认启动·主机 A 实施中，主机 B 复核待执行）；不改 GAP-012 移交 VS-16；保持纸墨 token、窄屏/宽屏结构与最新整合原型，不改 `BookDetailPage.slint`、`app.slint` 仍 742 行（≤760）。
- 当前状态：VS-04 暂不判 A，待 N1～N3 修复、主机 B 复验与 `XY-IMPL-060` 收口；证据 `docs/test/evidence/ui-backend-audit-20261227/`、`docs/test/evidence/vs04-gap-fix-20261227/`。

## 8. 状态同步补充（2026-12-27 VS-04 修复关闭并判 A）

- **找书加书架 §1.2 判定：A（`XY-IMPL-060`）**：GAP-008～011 + OBS-008 与复核新增 N1（搜索错误态横幅贴底）/N3（空词未清输入框）/N2（宽屏发现空源提示后 chips 下坠）全部经主机 A 修复、主机 B 两轮复核关闭；无遗留 D 级缺口。
- UI 落地结果：`SearchUi.search-state` 与错误态隐藏空占位 + N1 透明弹性占位（`SearchPage.slint=158`）；`ExploreUi.discover-search-error` 就地提示 + N2 提示/chips 非拉伸与空源态透明占位（`DiscoverPanels.slint=663`）；详情成功清理加载消息（`book_detail.rs` + `detail_message.rs`）；`app.slint` 保持 742 行（≤760），未改 `BookDetailPage.slint`，沿用纸墨 `Theme.*` token 与最新整合原型，无硬编码 token；`bindings/search.rs=296`、`bindings/explore.rs=779`（≤795）、`features/explore/feature.rs=478`（棘轮不增长）。
- 主机 B 二轮真实 UI（22 张截图）确认 N1 宽 56/窄 54、N3 20/27/55 与 trim 21/22、N2 03/02/05/10/11 及 GAP 回归 18/26/30/43 通过；`GAP-012` 移交 VS-16；`OBS-003`/`OBS-004②`/`GAP-004` 暂停，`OBS-005/006/007` 不纳入。
- 证据：`docs/test/evidence/vs04-gap-fix-20261227/`（`host-a/`、`remote-b*`、`remote-b-n1n3n2*`）；集成合并 `b4d840a`、`f6de6f0` 并推送 `main`。

## 9. 状态同步补充（2026-12-27 VS-05 主机 A 初检）

- 订阅阅读 §1.3 完成主机 A 静态/轻量初检（基线 `main 2091113`，分支 `task/vs05-audit-a`；`07_vs05_audit.md`、`host-a/vs05_*`）：主链路（幂等添加、刷新 upsert 保留进度、动态分类、列表/网格/加载更多、资源详情、文章分页/媒体占位/进度/重启）通过；新增 **GAP-013（D-P1 文章手动标记已读无效/单页不可达 + 虚假成功）**、**GAP-014（D/E-P2 错误文案英文前缀/内部细节并持久化）**、**GAP-015（D/UI-P2 添加成功弹窗/选中/筛选偏离整合原型，待 host-b 确认）**，观察 OBS-009～011；媒体占位、跨源未读总数等维持 C 边界。
- UI 修复预期（尚未实施，待用户确认）：`SubscriptionAddDialog` 文案（OBS-009）、成功关闭/筛选复位/稳定 id 选中（GAP-015）、错误安全中文（GAP-014）；文章手动标记已读显式 Feature 方法（GAP-013）；保持纸墨 `Theme.*` token 与最新整合原型结构，不动 `app.slint` 行数棘轮（742/≤760）和 `bindings/subscription.rs` 既有 1472 行棘轮（修复时优先新增 ≤400 行模块，不继续膨胀大文件）。
- VS-05 暂不判 A，待主机 B 真实 UI/自动化复核提示词（`07_vs05_audit.md §7`）与用户确认修复批次；下一片 VS-06 待排查。

## 10. 状态同步补充（2026-12-27 VS-06 主机 A 初检）

- 基础维护 §1.4 完成主机 A 静态/轻量初检（因主机 B 暂不可用，基于 `task/vs05-audit-a @ 5fa9943` 建 `task/vs06-audit-a`；`08_vs06_audit.md`、`host-a/vs06_*`）：主链路（缓存概览/分类清理/全量清理/二次确认、备份导出/两段确认恢复/版本与未知列拒绝/单事务/缓存清理失败降级、诊断报告无正文、应用外观持久化隔离、功能入口真实跳转、`MaintenanceUi` 18 属性/15 回调均绑定）静态/轻量通过；新增 **GAP-016（D/E-P2 维护页错误文案直出 `storage error:`/`invalid input:`/`chapter content unavailable:`/缓存 key/绝对路径）** 与 **GAP-017（D/UI-P2 关闭维护页无条件写「已取消恢复」致重进虚假提示且瞬态消息残留）**，观察 OBS-012（诊断成功消息绝对路径）、OBS-013（诊断卡 104px 高度偏紧，待 host-b 真实 UI 确认按钮压缩/贴底）、OBS-014（备份无清理、每次进页同步解析全部备份）。
- UI 修复预期（尚未实施，待用户确认）：维护页维护类错误统一复用 `safe_error_text` 动作级中文兜底，Binder 导出回调不再用 `error.to_string()` 覆盖安全投影；`cancel_restore` 仅在有 pending 时写取消提示，进页/`load` 清空瞬态消息；诊断成功提示按设计取舍（OBS-012）；保持纸墨 `Theme.*` token 与最新整合原型结构，不动 `app.slint` 742 行棘轮和 `bindings/maintenance.rs` 436 行既有大文件（修复优先新增 ≤400 行模块/拆分），schema 保持 v11 无 `0012+`。
- VS-06 暂不判 A，待主机 B 真实 UI/自动化复核（提示词 `08_vs06_audit.md §7`）与用户确认修复批次；VS-05 暂不判 A，VS-05 host-b 复核仍待另一台主机恢复后执行；其余模块状态不变。

## 11. 状态同步补充（2026-12-27 VS-07 主机 A 初检）

- 统计与首页续读 §1.5（合并核对 VS-14 首页补全、VS-20 首页补缺与 UI Phase 1 首页校准）完成主机 A 静态/轻量初检（因另一台主机暂不可用，基于 `task/vs06-audit-a @ daed518` 建 `task/vs07-audit-a`；`09_vs07_audit.md`、`host-a/vs07_*`）：会话开始/结束/后台结束/同事务汇总、删除书保留历史不进最近、最近 3 本/记录 20 条、目标校验/持久化/进度/清除、本地日期与偏移重算、备份恢复重建、推荐源切换/刷新保旧/推荐进详情、最近续读与失败停留均静态/轻量通过（`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、fmt/两门禁 0/0，探针 1/0）。新增 **GAP-018（D/UI-P2 阅读记录行错绑 recent 索引→错书/无响应；「全部记录」绑 recent[0] 非 records[0]；维护页阅读记录入口进首页后「查看书架」回维护页）**、**GAP-019（D/E-P2 首页错误文案直出 `storage error:`/`invalid input:`/`chapter content unavailable:` 与源失败 `（search）`/token 细节，未走 `safe_error_text`）**、**GAP-020（D/E-P2 今日一句写死原型引文与《山河入卷》第二章，空白库仍展示，背离 `XY-PLAN-016`/`XY-IMPL-052 §5`）**、**GAP-021（D/UI-P2 单条损坏 `reading.goal` 阻断全部本地聚合、清除后不自动重载、本地失败+推荐成功 stale 误清）**；观察 OBS-015（取消目标编辑后校验错误残留）、OBS-016（本地日期汇总失败/标记读错吞错仅 stderr）、OBS-017（推荐 `SearchBooks("")` 真源空词/部分源失败边界）、OBS-018（记录时长秒数/第 0 章/默认文案小口径）。书签区块/本周等指标为 `XY-PLAN-016` Phase 1 范围外 C 边界（`XY-IMPL-042 §4.3` 已登记数据切片）。
- UI 修复预期（尚未实施，待用户确认）：记录行保留每条 `book_id`/已删书禁用逻辑、全部记录改绑记录首项或独立页、查看书架与返回拆回调；首页错误统一 `safe_error_text` 并避免 `SourceFailure::Display` 进 UI；今日一句隐藏/诚实空态或接真实书签摘录，不伪造书名著；目标读取失败与统计/最近/记录解耦并修正 stale 语义；保持纸墨 `Theme.*` token 与最新整合原型结构，不动 `app.slint` 742 行棘轮和 `bindings/home.rs` 413 行、`HomePage.slint` 596 行既有规模（修复优先新增/拆分 ≤400 行模块），schema 保持 v11 无 `0012+`。
- VS-07 暂不判 A（VS-14/VS-20 随此综合初检暂不判 A），待主机 B 真实 UI/自动化复核（提示词 `09_vs07_audit.md §7`）与用户确认修复批次；VS-05/VS-06 初检保持暂不判 A 待 host-b；其余模块状态不变。

## 12. 状态同步补充（2026-12-27 VS-08 主机 A 初检）

- 书签 §1.6（阅读页三点菜单/抽屉 + 独立书签页）完成主机 A 静态/轻量初检（因另一台主机暂不可用，基于 `task/vs07-audit-a @ 6d344e9` 建 `task/vs08-audit-a`；`10_vs08_audit.md`、`host-a/vs08_*`）：主链路（添加/移除幂等、当前屏联动、按书章/偏移排序、跳转、抽屉直删与独立页二次确认、重启持久化、删书级联、清缓存保留、备份往返、换源/重导入重定位）静态/轻量通过（`g_bookmarks` 3/0、相关集成 j2/k2/l6/p5/q3/t2 全 0 failed、`app lib` 30/0、fmt/两门禁 0/0，探针 1/0）。新增 **GAP-022（D/UI-P2 独立页「← 书架」实际返回设置与维护页）**、**GAP-023（D/UI-P2 独立页说明称按书籍与阅读位置排序、实际全局按最近更新排序）**、**GAP-024（D/E-P2 书签错误文案直出英文前缀/内部细节/URL/UUID）**；观察 OBS-019（`XY-SPEC-001 §3` excerpt 模糊恢复未实现、偏移超长仅 clamp）、OBS-020（独立页删除失败时可能残留旧成功条）。
- UI 修复预期（尚未实施，待用户确认）：独立页返回按钮与返回路由语义二选一统一（动态文案/「← 返回」或显式回书架并同步 `XY-DESIGN-006`）；独立页排序说明改为真实最近更新或改查询分组；书签 Feature/Binder/阅读抽屉统一 `safe_error_text` 动作级中文兜底（与 GAP-019/016/014 同批）；`BookmarkFeature` 成功消息清理（OBS-020）；保持纸墨 `Theme.*` token 与最新整合原型结构（`偏移 N` 按 `XY-IMPL-020 §7.2` 已登记 C 边界，不伪造第 N 屏），不动 `app.slint` 742 行棘轮和 `bindings/bookmark.rs` 259 行、`BookmarksPage.slint` 202 行、`ReaderPage.slint` 1489 行既有规模（新增模块 ≤400 行），schema 保持 v11 无 `0012+`。
- VS-08 暂不判 A，待主机 B 真实 UI/自动化复核（提示词 `10_vs08_audit.md §7`）与用户确认修复批次；VS-05/VS-06/VS-07 初检保持暂不判 A 待 host-b；其余模块状态不变。
