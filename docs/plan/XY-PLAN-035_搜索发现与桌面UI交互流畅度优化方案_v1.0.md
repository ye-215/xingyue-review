# XY-PLAN-035：搜索、发现与桌面 UI 交互流畅度优化方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-035 |
| 版本 | v1.0 |
| 日期 | 2027-01-01 |
| 状态 | P0-1/P0-2/P0-3 已实施（2027-01-01，`XY-IMPL-099`）；P1 已补（封面限额 4/2、后台解码与元数据落库、失败负缓存 TTL=300s、LRU/可见区优先、发现加载更多增量追加、发现既有缓存核验、慢投影日志埋点、书架封面行级刷新、无新依赖后台降采样最大边 720）；P2 搜索页结果列表已改 Slint `ListView`（`4c2a880`/`8923e79`）；2027-01-01 P2 发现书单/书架按行虚拟化已实施并 Linux GUI 实测通过（`XY-SPEC-003 v2.3`、`XY-IMPL-101`，提交 `ad80af3`/`c7b0ecb`，CI #127 与 linux-build `53113826795` 成功）；性能阈值实测未冻结；Linux GUI 已有虚拟化实测；**2027-01-02 WP4 核对**：Windows 10 真机 `discover-shelf`/`search-switch`/`low-memory` 与 `-Perf -Repeat 5` 通过（`XY-IMPL-106 §8`）；`discover-shelf` 可见窗口卡片/列表切换交互补验已实施并经 `build-win-wp4-discover-shelf-20270102a` Windows 10 真机默认 `all` 复验通过（`report-0.1.0-20270102-181641.zip`，`discover-shelf-ui/*` 9 项全通过，证据 `docs/test/evidence/windows-real-test-wp4-discover-shelf-20270102/`，`XY-IMPL-112`）；搜索页 ListView 78px 行高自动断言与真实搜索结果专属截图已按 `XY-PLAN-034 §17` 实施，并经 `build-win-wp4-search-results-20270102c` Windows 10 真机默认 `all` 复验通过（`report-0.1.0-20270102-195635.zip`，`search-results-ui/*` 7 项全通过，16/16 基线比较 `pass`、`diff_count=0`；证据 `docs/test/evidence/windows-real-test-wp4-search-results-20270102/`，`XY-IMPL-113`；已登记更正 1 张 `reader/720x520` 缺陷基线）；520×480 最小宽度口径偏差、高 DPI/字体人工确认、`external-*` 与性能阈值冻结仍保留，标 `partial` |
| 基线 | 分支 `task/adr0020-search-session-20261231`，提交 `93c906f`（`build-linux-018` 对应功能提交 `26f48a3`） |
| 上位依据 | `XY-ARCH-005 v1.2`（主路径边界）、`XY-ARCH-008 v1.0 §5.2/§5.3`（Slint 只做属性/回调/纯展示、列表避免无意义全量重建）、`XY-ARCH-011 v1.2 §6`（UI 单次事件 ≤16ms、列表分页/增量、封面缓存与大小限制、先测再定阈值）、`XY-ARCH-010 v1.2`（搜索/发现数据链路）、`XY-DESIGN-005 v1.0`（桌面视觉与交互基线）、`XY-ENG-001 v1.1`/`XY-ENG-002 v1.1`（代码与门禁）、`XY-SPEC-003 v2.3`（UI 契约，含 §2.13.4 行模型补充） |
| 关联记录 | `XY-IMPL-089`（阅读页 UI 卡顿修复）、`XY-PLAN-030`/`XY-PLAN-032`（搜索会话与遗留收口）、`XY-PLAN-034`（页面改版整合方案，已实施，见 `XY-IMPL-100`）、`XY-ADR-0020`/`XY-ADR-0021` |
| 范围 | 桌面端搜索页、发现页书单加载、共享封面加载链路（书架/发现/订阅/详情共用）与高频 UI 投影/刷新调度；不包含阅读页排版/滚动（已由 `XY-IMPL-089` 处理）、视觉改版（`XY-PLAN-034`）、数据库 schema 变更、新页面/新路由 |

> 说明：本方案把用户反馈的“搜索、发现页加载书籍、UI 交互不够流畅”拆解为可核查的代码现状、分层解决方案、实施阶段与验收约束。性能数字均标注为“待实测冻结”，不宣称当前已达标。

---

## 1. 目标与原则

1. **UI 线程每帧只做轻量投影**：搜索/发现的状态推进留在 App/Feature/后台任务；Binder 只把变化过的字段写到 Slint，不在 UI 线程做解码、落库、全量克隆或整表重建。
2. **增量更新优先**：结果列表/书单/书源/分类按行或按字段更新；进度计数（标量）与结果模型分离；封面到达只更新对应行，不触发整页重投影。
3. **先测量再优化**：先建立可重复的耗时基线（首结果、首屏可交互、单次投影耗时、封面解码/命中率、长帧），再冻结阈值与回归检查。
4. **不动产品语义与视觉**：搜索会话状态机、暂停/继续/停止、发现双栏与分类/书单交互、纸墨 token 与 `XY-DESIGN-005` 布局保持不变；本方案只改刷新方式、数据搬运位置与加载时机。
5. **遵守架构边界**：业务状态归 `xy-reader-app`/Feature，桌面只做 Binder/投影；Slint 不承载业务判断；不新增 Route/Overlay/页面 ID/global，不新增依赖或改 `Cargo.lock`（需要新增解码缩放依赖时单列确认）。

---

## 2. 问题现状（代码核查，基线 `93c906f`）

### 2.1 搜索页：每个事件批量都全量重投影结果模型

| 现状 | 位置 | 影响 |
|---|---|---|
| 16ms 轮询 drain 到任意搜索事件（含仅进度更新）即调用 `apply_search_lane_events` → `refresh_search_projection` | `apps/reader-desktop/src/async_tasks.rs::install_task_polling`、`bindings/switch_lane.rs::apply_search_lane_events` | 搜索期间每 16ms 可能触发一次完整投影，结果越多成本越高 |
| 投影中 `state_items()` 克隆整个结果 Vec，`filter_search_items` 再筛选/排序，`search_result_items` 新建全部 `SearchResultItem`，最后 `set_search_results(VecModel::from(...))` 整体替换模型 | `bindings/search.rs`（`state_items`、`refresh_search_projection`、`search_result_items`） | 800+ 条结果时每帧分配大量字符串/结构体并触发 Slint 整表 diff；即使仅“已扫描/在途”变化也重建结果 |
| 每次筛选重新遍历全部已加载书源构建 `source_group_map` | `bindings/search.rs::source_group_map` | 书源多（数千条）时输入/分组筛选产生额外 O(S) 哈希表分配 |
| 结果列表在 `ScrollView` 内用 `for item in root.results` 实例化全部行 | `ui/pages/SearchPage.slint`（约 166～200 行） | 结果多时 Slint 项数量随结果线性增长，滚动与悬停更重 |

### 2.2 发现页：任一状态变化都重建整页模型

| 现状 | 位置 | 影响 |
|---|---|---|
| `apply_models_to_ui` 每次调用都重建并重设 `groups`、`entries`（每条 entry 内嵌新建 `categories` VecModel）、`selected_categories`、`books` 以及状态/错误等属性 | `bindings/explore/models.rs::apply_models_to_ui`（188 行） | 选中分类、展开书源、置顶/刷新状态、封面到达都会重建整列模型，滚动位置与行状态易抖动 |
| `apply_explore_state` 每次投影克隆整个 `visible_entries`、`group_options` 和 `selected_books().cloned()`（含全部书单 items） | `bindings/explore.rs::apply_explore_state`、`ExploreFeatureView` | 大书单/多分类时每次投影深拷贝大量字符串与嵌套数据 |
| 书单封面每完成一张就调用 `refresh_current_cover_surface`，发现路由下直接 `apply_explore_state` 整页重投影；书架路由下重建 `set_books` 全模型 | `bindings/cover_surface.rs::refresh_current_cover_surface`、`finish_cover_probe` | 一屏 20 张封面到达会产生约 20 次整页模型重建与整窗重绘，是发现页加载书籍时“忽快忽慢/卡顿”的主因之一 |
| 书单网格/列表在 `ScrollView` 内用 `for` 全量实例化；点“加载更多”后 items 持续累积 | `ui/components/DiscoverPanels.slint`、`bindings/explore/spawn.rs`（页大小 20） | 多页累积后实例项持续增长，滚动与布局成本上升 |

### 2.3 共享封面链路：解码与元数据落库在 UI 线程，调度无优先级

| 现状 | 位置 | 影响 |
|---|---|---|
| 封面后台任务完成后在 UI 回调中 `slint::Image::load_from_path` 全尺寸解码（单图最大 2 MiB 原文件，解码后可能数百万元素 RGBA） | `bindings/cover_surface.rs::finish_cover_probe` | 单张解码可能超过 16ms 目标，导致滑动/滚动掉帧 |
| 解码成功后同步调用 `host.record_image_cache(...)` 登记缓存元数据 | 同上 | UI 线程同步写库，与数据库单写连接竞争时形成可见卡顿 |
| `schedule_pending_covers` 对全部 Pending key 逐个 `tasks.spawn` 到通用后台池，无封面专用并发上限/可见区优先级 | `bindings/cover_surface.rs::schedule_pending_covers` | 书架/发现首次进入时一次性提交大量下载/探测任务，挤占通用后台池（桌面 4/低配 2 线程，队列 128），也拖慢详情/分类等交互任务 |
| 内存缓存按解码后占用量 ≤8 MiB 淘汰已结束条目；失败只在本会话内存记 `Missing`，无短期负缓存时效 | `bindings/shelf_covers.rs`、`cover_memory.rs` | 大列表反复进出页面可能重复调度失败封面；但缩略图/磁盘缩略缓存尚未建立 |
| 封面下载走 `NetHttpFetcher`（15s 超时/2 MiB/无重试），无按可见区懒调度 | `bindings/shelf_covers.rs::fetch_remote_cover` | 非可见书籍封面也参与排队，慢站点封面占住额度 |

### 2.4 发现页/页面切换的加载时机

- `open_discover_view` 每次进入都会 `host.explore_mut().load()`，现有快照是否复用取决于 Feature 缓存；页面本身无骨架/旧数据先行机制，网络慢时用户看到空态或加载文案（`bindings/explore.rs`、`ui/pages/DiscoverPage.slint`）。
- 分类/书单任务在 `bindings/explore/spawn.rs` 通过通用 `tasks` 异步提交，结果回 UI 后统一走 `apply_explore_state`（即 2.2 的整页重投影）；切走页面后结果仍会投影但不渲染（浪费）。
- 搜索/发现进入时一次性加载所有书源/分组与书单首屏，缺少“先首屏可交互、再填充封面/更多页”。

### 2.5 通用刷新与轮询

- `install_task_polling` 每 16ms 固定轮询并由每个子系统自行决定是否投影；现有做法方向正确，但缺少统一的“脏标记/版本号”判断，搜索与发现都出现“状态变了就整模型重设”的放大效应。
- Slint 列表均为 `ScrollView + for`，未使用虚拟化列表；短列表（20 条）影响有限，搜索 800+ 条与发现多页累积时是明确瓶颈。

---

## 3. 与现行规范的冲突核查

| 规范 | 要求 | 本方案对应 |
|---|---|---|
| `XY-ARCH-008 §5.2` | 属性/模型只由 Rust 向下注入；长耗时任务不在 UI 线程；列表模型由 Binder 更新并避免无意义全量重建 | 封面解码/落库移到后台回调前；搜索/发现按字段/行增量更新，跳过无变化投影 |
| `XY-ARCH-008 §5.3` | 页面切换只改路由状态，不重复创建业务 Feature | 保留 Feature 快照；发现页旧数据先行刷新不新建 Feature/Route |
| `XY-ARCH-011 §6` | 主线程单次事件处理目标 ≤16ms；列表分页/增量；图片/封面走缓存与大小限制；阈值先测量再冻结 | 以 ≤16ms 为工程目标，先埋点建基线；封面后台解码/限额/缓存；列表增量/虚拟化 |
| `XY-ARCH-011 §1` | UI 池、DB 池、下载/JS 等线程基线固定，不在 Feature 建池 | 封面任务仍由 Host/Platform 注入的池/额度承载，不新建私有线程；只调整调度优先级与并发上限 |
| `XY-ARCH-005`/`XY-ARCH-007` | 业务状态归 App/Feature，桌面只做 Binder/投影；新文件 ≤400 行、目录归位 | 增量投影状态（上次行签名/版本号/可见窗口）只作为平台表现层缓存，不复制业务状态机；如需拆文件放 `bindings/search/`、`bindings/explore/` 既有目录 |
| `XY-ENG-002`/`ui_gate` | `app.slint ≤760` 行（当前 757）、单文件 ≤400 行、不抬门禁基线、不改公共路径/错误文案 | 本方案不增加 `app.slint` 行；新增/拆分桌面文件控制在 400 行内；不修改现有用户可见文案（除必要的加载骨架占位沿用现有文案） |
| `XY-SPEC-003` | UI 契约字段/回调变更须先升版并归档旧版 | 本方案原则上不新增/改名 `SearchUi` 字段；P2 虚拟化经用户拍板直接替换 `ExploreUi.books`/`ShelfUi.books` 为行模型（不保留兼容期），契约已同步至 `XY-SPEC-003 v2.3 §2.13.4 补充` |
| 数据/仓库卫生 | 不改 schema v11/迁移；不提交真实书源/封面语料；证据放 `docs/test/evidence/` | 封面缩略缓存归既有 `CacheKind::Image` 清理范围，不改 DB schema；测试用本地夹具 |

**结论**：不冲突。仅“封面缩略图降采样”如必须引入新图像解码依赖，会触碰“不新增依赖/`Cargo.lock`”约束，列为 P1 待确认项；P0 可在不新增依赖前提下先完成后台解码迁移与投影增量更新。

---

## 4. 解决方案

### 4.1 P0：消除重复/全量重建（收益最大、风险最低）

#### A. 搜索投影：进度与结果分离、按版本增量更新

1. **引入投影脏标记**（仅存 Binder/AppState 会话内平台状态）：
   - `search_progress_dirty`：仅更新状态行/主按钮/计数等标量属性；
   - `search_results_revision`：由 App 搜索快照的结果列表版本/长度变化驱动；仅在结果集合或筛选/排序条件变化时重建结果模型。
2. **结果模型增量更新**：保留 `VecModel<SearchResultItem>` 句柄（存于 AppState 或搜索面板状态）；新增结果按 `detail_key` 追加/插入，同 key 更新对应行 `set_row_data`；筛选/排序变化时用索引重排或一次性重建（仅此场景允许全量）。
3. **去掉多余克隆**：`filter_search_items` 直接基于 `SearchState` 的借用切片工作，不先 `state_items()` 克隆整表；结果条目仅在真正写入模型时构造。
4. **缓存书源分组映射**：`source_group_map` 按书源列表版本缓存，书源增删改时失效；不在每次筛选/投影重建。
5. **无变化不投影**：若本帧只有进度计数变化，不触碰结果模型；离开搜索路由时仅记录版本，回到搜索页再一次性对齐。

#### B. 发现投影：拆分字段/行级更新、避免深拷贝

1. **拆分 `apply_models_to_ui`**：
   - `groups`：仅在分组选项或分组筛选变化时重建；
   - `entries`：仅在可见条目集合、置顶/展开/选中状态变化时重建；分类加载完成只更新对应 entry 的 `categories`/状态字段；
   - `selected_categories`：仅在选中源/分类或对应源分类变化时重建；
   - `books`：仅在书单数据（items/page/status）变化时重建；
   - 标量状态/错误/消息/分页标签只写属性。
2. **避免深拷贝**：`apply_explore_state` 不克隆 `visible_entries` 与 `selected_books` 全量；通过共享引用/`Arc` 快照或只读借用期间完成投影（必要时先在短临界区取所需字段，再释放借用避免 RefCell 重入）。
3. **行级刷新**：维持每条 entry/book 的稳定 key（`source_id`、`detail_key`），只对变化行 `set_row_data`/模型原位替换；封面回填只更新对应 book 行的 `cover_image`。

#### C. 封面到达只刷对应行，不重建整页

1. `refresh_current_cover_surface` 不再对发现页调用整页 `apply_explore_state`、对书架调用全量 `set_books`：
   - 若当前路由为发现且目标封面属于当前书单，更新该书单模型对应行的 `cover_image`（或无状态行模型时按 key 定位行替换）；
   - 书架/订阅/详情同理按 key 更新对应行或属性；找不到目标行（已切页/已换分类）则只更新缓存，不触发重投影。
2. 一帧内多张封面完成时合并为一次行更新批次（沿用 16ms 轮询回调，在回调内先收集完成的封面再统一投影一次）。

#### D. 封面解码与元数据落库移出 UI 线程

1. 后台任务完成时在后台线程读取/解码封面（优先验证 `slint::Image` 跨线程约束：若 `Image` 可安全跨线程传递则后台直接生成 `Image`；否则后台产出 RGBA 像素缓冲与尺寸，UI 线程只做 `SharedPixelBuffer::clone_from_slice` + `Image::from_rgba8` 的拷贝封装，避免 `load_from_path` 在 UI 线程解码）。
2. 缓存元数据登记（`record_image_cache`）改为随后台任务完成回调异步入库或合批提交，不在 UI 线程同步写库；失败只记日志，不影响封面显示。
3. 关闭“显示封面”时不调度、不解码、不落库的既有语义保持不变。

### 4.2 P1：加载时机、缓存与调度

#### A. 封面调度：限额、可见区优先与负缓存

1. **封面专用调度额度**：封面下载/解码使用独立低优先级并发上限（建议桌面 4、低配 2；与下载协调/侧车额度互不占用搜索 lane 与交互额度），由 Host 统一注入，不新建私有线程。
2. **可见区优先**：发现书单按页（20 条）与当前视口调度；书架仅对当前视口 ±1 屏的卡片调度封面；滚动停止后再补下一批，离屏请求降级/取消（取消令牌沿用现有端口）。
3. **失败负缓存**：`Missing` 增加短时效（如 5 分钟）与错误类别，过期后可重试一次；避免失败封面在页面切换后反复排队；网络类失败沿用现有网络失败记录但不逐张刷日志。
4. **缩略图缓存（待确认依赖）**：若允许使用现有依赖或经批准引入图像解码/缩放能力，按展示尺寸生成缩略图（网格约 2× 显示像素，如 264×352；列表约 132×176；书架约 312×504），落盘于 `CacheKind::Image` 管理目录，避免每次全尺寸解码与原图常驻内存；若不能新增依赖，则 P1 仅做后台全尺寸解码 + 更严格的 LRU 字节上限，缩略图后置。

#### B. 发现页首屏与切页体验

1. **旧数据先行（stale-while-revalidate）**：进入发现页若 Feature 已有上次快照/缓存，先投影已有条目与书单再后台刷新；无缓存时显示现有加载态/骨架占位；刷新失败保留旧数据并显示既有错误横幅。
2. **分类/书单加载结果按源+分类缓存**：同会话内切回已加载分类不重复请求；返回发现页保留上次选中源/分类/视图与滚动位置（路由状态已有，不新增 Route）。
3. **加载更多增量追加**：`ExploreBooksState` 新页只追加新行并更新分页标签，不重建已有行；对“加载更多”并发防重（已有 `books_loading_more`）。
4. **离开页面降噪**：非当前路由的发现/封面完成事件只更新缓存/快照，回页后统一投影。

#### C. 搜索体验

1. 首条成功结果立即追加显示；后续批次按 16ms 帧合并追加；进度计数与结果模型彻底解耦。
2. 暂停/继续/停止终态语义保持不变（`XY-PLAN-032 §4`）；软截止暂停时保留结果模型不重建，仅更新标量状态。
3. 结果列表封面/详情预加载按可见行进行（若搜索结果项提供封面），不与搜索会话抢占 host gate。

### 4.3 P2：列表虚拟化与性能回归

> **2027-01-01 用户拍板（`XY-PLAN-036` §4，最终口径）**：旧平铺 `books` 模型**直接替换**为行模型（不保留兼容期/不双写）；其余按建议执行：**Binder 按窗口宽度计算列数/行数并投影行模型，Slint 只渲染可见行**；嵌套数组形状 `{row-index, items:[...]}`；增量更新与现有 `ExploreProjectionCache` 对齐；**以性能更优为准**。契约与视觉行布局分别见 `XY-SPEC-003 v2.3 §2.13.4 补充`、`XY-DESIGN-005 §10.4/§12.6`。

1. **虚拟化列表**：
   - 搜索页（已实施，`4c2a880`）：结果列表改为 `ListView`（固定行高 78px，Slint 仅实例化可见行）。
   - **发现书单（网格/列表）与书架（卡片/列表）按行虚拟化（已实施，`XY-IMPL-101`）**：
     - **行模型**：`ExploreUi.book-rows: [ExploreBookRow{row-index, items:[ExploreBookItem]}]` 直接替换 `ExploreUi.books`；`ShelfUi.shelf-book-rows: [ShelfBookRow{row-index, items:[ShelfBookItem]}]` 直接替换 `ShelfUi.books`；行内保留完整条目（含 `cover-image`），不再维护平铺模型。新增 `books-count/books-columns/grid-view/toggle-books-view()` 与 `shelf-book-count/shelf-book-columns`；视图模式与列数归 Binder 持有。
     - **列数与分行归 Binder**：按窗口逻辑宽度与现有断点规则（`XY-DESIGN-005 §10.3/§12.4`）计算列数并切行；Slint 不再计算 `grid-columns`/`list-columns`，只按列数均分宽高并用 `ListView` 渲染可见行；末行不足留空不拉伸。
     - **行距保留**：`ListView` 无 `spacing`，行项高 = 行内容高 + 行距（发现网格 `卡高+12px`、发现列表 `64+8=72px`、书架卡片 `卡高+12px`、书架列表 `68+8=76px`），通过行项内留白实现，视觉参数不变。
     - **增量更新**：行按稳定行键（首项 `detail-key`/书 id 或 `index` + 行内键列表）与行签名比较；内容/封面变化只 `set_row_data` 变化行，追加只 `push` 新行，仅列数变化、切网格/列表、筛选/删除/加载更多等行结构变化才重建模型；封面到达只更新对应行。
     - **窗口与视图切换**：`shell/window.rs` 窗口尺寸变化时同步逻辑宽度，Binder 跨断点重算列数；`toggle-books-view()`/`shelf-show-covers` 切换由 Binder 重算并重投影；`select-source` 继续复位发现视图为列表。
   - **行数与门禁**：`app.slint` 保持 ≤760 行；组件放既有 `ui/components/` 或拆分于 `ui/pages/`，新增文件 ≤400 行，不抬高 `ui_gate`/`engine_gate` 基线。
2. **性能埋点与回归**（见 §5），纳入发布前检查；`XY-ENG-002` 门禁与 GitHub CI 运行，不新增本地重编译依赖。

### 4.4 统一刷新调度（贯穿 P0/P1）

- 保持 `install_task_polling` 的 16ms 轮询作为唯一 UI 收敛入口，但每个子系统维护 `dirty` 标记：回调只收集事件并置脏，帧末最多执行一次投影；
- 标量进度（搜索计数、状态行、按钮态）与列表模型分开写，列表仅在数据版本变化时更新；
- 同帧多个封面完成、多个分类完成、多条搜索新增合并为一次投影/追加；
- 属性值未变化不调用 `set_*`（Slint 对相同值赋值也会走属性比较，但避免构造 ModelRc/字符串分配才是关键）。

---

## 5. 可观测与验收口径

### 5.1 埋点（仅本地日志/诊断，不上传遥测）

| 指标 | 采集位置 | 用途 |
|---|---|---|
| 单次搜索投影耗时、是否重建结果模型、结果条数 | `bindings/search.rs` | 定位 >16ms 帧与无意义全量重建 |
| 单次发现投影耗时、重建的模型数量/行数 | `bindings/explore/models.rs` | 验证封面到达/状态变化不再整页重建 |
| 封面解码耗时、像素尺寸、命中率、排队/并发数 | `cover_surface.rs`/`shelf_covers.rs` | 验证解码移出 UI 线程与限额生效 |
| 进入发现页到首屏可交互时间、首条搜索结果到达时间 | Binder/日志时间戳 | 评估加载感知改善 |
| 长帧/掉帧计数（`SLINT_DEBUG_PERFORMANCE=refresh_lazy,console` 或等价本地手段） | 测试脚本/Xvfb 日志 | 作为前后对比证据 |

### 5.2 验收场景（需实测后冻结数值，不预先宣称达标）

1. **搜索 800+ 条结果**：新增一批结果时仅追加/更新变化行，日志中无每帧整表重建；进度推进期间结果模型不重设；滚动与暂停/继续/停止交互正常。
2. **发现页 20 张封面陆续到达**：仅对应行更新封面，`entries`/`groups` 不重建，`book-rows` 至多对应行 `set_row_data`；页面无整页闪烁/滚动跳动。
3. **发现页多页加载（≥3 页 60 条）**：加载更多只追加新行；滚动帧耗时相对基线下降；切换分类/返回页面保留状态；网络慢时有旧数据或加载态，不白屏卡死。
4. **封面失败/离线**：失败显示占位且短时间内不重复排队；不阻塞分类、书单文本与点击详情。
5. **规范与门禁**：`cargo fmt --check`、`git diff --check`、`ui_gate`（`app.slint ≤760` 且不抬高基线）、`engine_gate` 0/0；GitHub CI 通过；Linux `build-linux-*` 产物在 Xvfb 实测并归档；Windows 真机由用户复验（Linux 不替代 Windows）。
6. **不回归**：`XY-PLAN-032 §4` 搜索按钮/状态机、`XY-ADR-0021` WebView 显式失败边界、`XY-PLAN-025` 缓存清理（封面归 `CacheKind::Image`）与 `XY-PLAN-034` 现行视觉基线不被破坏。

---

## 6. 分阶段实施与文件影响

| 阶段 | 内容 | 预计涉及文件（实施时按 400 行拆分） | 风险/回滚 |
|---|---|---|---|
| P0-1 | 搜索投影脏标记/结果版本；去整表克隆；分组映射缓存；结果模型增量更新 | `bindings/search.rs`、`bindings/switch_lane.rs`、`bindings/search_callbacks.rs`，必要时拆 `bindings/search/projection.rs`、`bindings/search/filter.rs`（保持现有目录，≤400 行） | 低；仅改投影路径，不改搜索会话状态机；出问题可回退为整表投影开关 |
| P0-2 | 发现投影拆分与借用/共享快照；行级更新；书单追加 | `bindings/explore/models.rs`、`bindings/explore.rs`、`bindings/explore_projection.rs`（拆分到 `bindings/explore/project_*.rs` 控制行数；`explore.rs` 当前 242 行，其余文件保持 ≤400） | 中低；需防止 RefCell 重入与漏投影；以投影测试/GUI 回归覆盖 |
| P0-3 | 封面到达只刷对应行；解码/元数据落库移出 UI 线程 | `bindings/cover_surface.rs`、`bindings/shelf_covers.rs`、`bindings/cover_memory.rs`、`bindings/explore_cover.rs` | 中；需验证 Slint `Image` 跨线程可用性，若不可用走 RGBA 缓冲封装；不改缓存目录与 DB schema（元数据登记仍走既有 Host） |
| P1-1 | 封面限额/可见区优先/负缓存；发现旧数据先行与分类书单缓存；加载更多增量 | 封面调度（`cover_surface.rs`/Host 任务额度接口）、`bindings/explore/spawn.rs`、`bindings/explore.rs`、`xy-reader-app` 的 Explore Feature 缓存边界（只读快照，不新增线程） | 中；不改业务语义，异常时回退为无缓存刷新 |
| P1-2 | 缩略图缓存（若确认依赖路径可行） | 解码/缓存模块（可新增独立 `bindings/cover_decode.rs`）、`CacheKind::Image` 管理 | 依赖调整需单独确认；未确认前不实施 |
| P2 | 搜索页（已实施）+ 发现书单/书架按行虚拟化（已实施，见 `XY-IMPL-101`）；性能埋点与回归证据 | `ui/pages/SearchPage.slint`、`ui/pages/BookshelfPage.slint`、`ui/components/DiscoverPanels.slint`、`ui/pages/DiscoverPage.slint`、`ui/explore_ui.slint`、`ui/page_ui.slint`；Binder：`bindings/explore/{book_models,models}.rs`、`bindings/bookshelf.rs`、`bindings/cover_surface.rs`、`shell/window.rs`（超 400 行拆分至既有目录）；契约 `XY-SPEC-003 v2.3 §2.13.4` | 高（触及 UI 契约与页面结构）；平铺 `books` 直接替换，需同步改 Binder 投影/封面行更新/窗口断点监听；保持 `app.slint ≤760`、组件 ≤400 行与 §10.3/§12.4 视觉参数，以 Linux 截图对比与 Windows 真机验收；出问题按提交回退 |

**实施顺序建议**：P0-1 → P0-3 → P0-2（P0-1/P0-3 改造成本独立、收益立即可见；P0-2 需更完整 GUI 回归）→ P1-1 → P2；每阶段单独提交与 CI，不一次性混改。

---

## 7. 文档与工程约束清单

- **不修改**：`xy-reader-model`/`xy-reader-app` 的业务状态机语义（搜索会话、发现状态）；`XY-ADR-0020`/`XY-ADR-0021` 已冻结的行为；数据库 schema v11/迁移；`apps/reader-desktop/ui/app.slint` 总行数上限 760（当前 757）。
- **不新增**：Route/Overlay/页面 ID/全局 `global`；依赖与 `Cargo.lock` 变更（缩略图解码依赖例外需用户确认）；私有线程池（调度复用 Host 既有任务池/额度并仅调整优先级与上限）。
- **必须保持**：`XY-ARCH-008 §5.2` 边界（Slint 只做展示/回调，Binder 只做投影；业务状态不入 Slint）；`XY-ARCH-011 §6` 预算与先测原则；`XY-ENG-001` 中文注释与命名；`XY-ENG-002` 门禁基线不抬高；单文件 ≤400 行（超线先拆分）。
- **UI 契约**：若确需新增/调整 Slint 模型或属性，先升版 `XY-SPEC-003` 并归档旧版，再改实现。发现书单/书架虚拟化已按此完成：`XY-SPEC-003 v2.3 §2.13.4 补充` 升版（旧 v2.2 归档保留），直接替换 `books` 为 `book-rows`/`shelf-book-rows` 并新增列数/总数/发现视图切换投影；实施须严格遵守该契约，不得在 Slint 侧恢复列数计算或平铺模型。
- **验证位置**：轻量检查与门禁可本地跑；完整编译、Linux/Windows 产物走 GitHub Actions（`ci.yml` / `build-linux-*` / `build-win-*`）；Linux Xvfb GUI 结果归档 `docs/test/evidence/`，不替代 Windows 真机结论。
- **文档回写**：实施完成后新增 `XY-IMPL-*` 实施记录，回写本方案状态、`XY-ARCH-008/011 §10` 现状（若涉及实现现状描述）、`XY-SPEC-003`（若契约变更）与 `00-项目文档总索引.md`；未验项如实保留，不得写成达标。

---

## 8. 待确认项与风险

1. **范围确认（已确认）**：用户已确认按 P0 → P1 → P2 全量实施；P2 发现/书架虚拟化已于 2027-01-01 拍板“旧 `books` 直接替换为行模型（不保留兼容）”，并确认 Binder 计算列数/行数、嵌套数组行模型、增量更新与性能优先（记录见 `XY-PLAN-036 §4/§7`）。
2. **封面缩略图依赖**：当前 `apps/reader-desktop/Cargo.toml` 无独立图像解码/缩放依赖（封面解码依赖 Slint 自带路径）；P1 缩略图若需新增依赖，需用户拍板，否则保持“后台全尺寸解码 + 字节上限 LRU”。
3. **性能阈值冻结**：按 `XY-ARCH-011 §6`，待 P0 前后在参考环境建立基线后再写入具体阈值与回归脚本；当前文档只给工程目标（主线程单次事件处理目标 ≤16ms）。
4. **跨页共享改动**：封面链路为书架/发现/订阅/详情共用，P0-3/P1 的封面调度优化会同时惠及这些页面，但不改其视觉与交互；若希望严格限定仅搜索/发现，请在启动前说明。
5. **主要风险**：Slint 属性/模型原位更新的借用与生命周期管理（RefCell 重入、行 key 失效）；封面行更新需要 UI 仍持有稳定模型句柄（P2 改为 `ListView` 后须改为对行模型变化行 `set_row_data`，`bindings/cover_surface.rs` 须同步调整）；窗口尺寸跨断点与模型重建存在时序竞争，需确保列数更新与行重建在同一次 Binder 调用内完成；`bindings/explore/models.rs`、`BookshelfPage.slint` 等拆分需守住 `engine_gate` 行数棘轮与 `ui_gate`；封面后台解码需确认 `Image` 线程约束。

---

## 9. 附：现状证据索引（只读核查）

| 文件 | 行数 | 关键现状 |
|---|---|---|
| `apps/reader-desktop/src/bindings/search.rs` | 390 | `state_items` 克隆全表；`refresh_search_projection` 重建 `VecModel`；`source_group_map` 每次全量构建 |
| `apps/reader-desktop/src/bindings/switch_lane.rs` | — | 任意搜索事件 batch 均触发 `refresh_search_projection` |
| `apps/reader-desktop/src/bindings/explore/models.rs` | 188 | `apply_models_to_ui` 每次全量重建 groups/entries/categories/selected_categories/books |
| `apps/reader-desktop/src/bindings/explore.rs` | 242 | `apply_explore_state` 克隆 `visible_entries`/`selected_books` |
| `apps/reader-desktop/src/bindings/cover_surface.rs` | 189 | `finish_cover_probe` 在 UI 回调中 `load_from_path` + `record_image_cache`；每封面触发整页刷新；批量 `tasks.spawn` |
| `apps/reader-desktop/src/bindings/shelf_covers.rs` | 294 | 内存 LRU ≤8 MiB；15s/2 MiB 远程封面；无缩略图 |
| `apps/reader-desktop/ui/pages/SearchPage.slint` | 269 | `ScrollView + for` 全量结果行 |
| `apps/reader-desktop/ui/components/DiscoverPanels.slint` | 753 | 发现条目与书单均 `ScrollView + for`；文件已 753 行，改动前需按既有组件拆分、不继续膨胀 |
| `apps/reader-desktop/ui/app.slint` | 757 | 距上限 760 仅 3 行，本方案不增加其行数 |

---

## 10. 实施记录（2027-01-01，`XY-IMPL-099`）

- **P0-1 搜索投影**：新增 `bindings/search_projection.rs`/`search_projection_util.rs`，引入 `SearchProjectionCache`；原始结果内容签名未变时复用筛选键与 `ModelRc<SearchResultItem>`，追加结果原位 `push`，筛选/排序变化才整表重建；结果切片改为借用 `SearchState`，分组映射按书源签名缓存，历史/分组模型按签名跳过重设。
- **P0-2 发现投影**：新增 `ExploreFeature::visible_entry_refs()` 借用接口与 `ExploreProjectionCache`；`groups` 按签名、`entries`/`books` 按行签名增量更新（变化行 `set_row_data`、追加行 `push`、结构变化才重建）；`selected_categories` 按签名跳过；封面状态 token 纳入书单行签名，封面到达只刷新对应书行；去掉 `snapshot()`/`visible_entries()`/`selected_books()` 深拷贝主路径。
- **P0-3 封面链路**：`CoverJobResult` 携带后台解码的 `SharedPixelBuffer<Rgba8Pixel>`，`prepare_cover_job` 在后台完成解码与远程封面 `record_image_cache` 元数据登记；UI 线程只 `Image::from_rgba8`；新增 `AppState.cover_inflight` 并发限额（桌面 4/低配 2）与完成后续排；`ReaderSliceHost::image_cache_registry()` 提供元数据登记端口。
- **P1 收尾**：`CoverEntry::Missing` 携带失败时刻并 300s TTL 过期重试；`take_pending_limited` 按 LRU 顺序取任务（最近投影可见行优先）；核验既有 `DefaultExploreRepository` 持久缓存与 `ExploreFeature` 加载/失败保留旧数据已满足旧数据先行与分类/书单缓存；新增 `log_info!` 对搜索/发现 ≥8ms 投影记录埋点。
- **P1 追加（书架封面与降采样）**：书架路由封面到达改走现有 `VecModel<ShelfBookItem>` 逐行比较并只对变化行 `set_row_data`（不可下转才回退整表）；后台解码后由 `cover_decode::downscale_cover` 按最大边 720 双线性等比缩小（不新增依赖、不改落盘原图），含 2 项单测。
- **P2 搜索页虚拟化**：`SearchPage.slint` 结果列表改为 `ListView`（固定行高 78px，仅实例化可见行；行间距 2px→0 为已知视觉差异待 GUI 核对）。
- **未实施/未验（截至搜索页虚拟化阶段）**：本地 `cargo check`（含 `--tests`）、`engine_gate` 0/0、`ui_gate` 757/0/0、新增 2 项投影辅助单测编译通过；GitHub CI #119（commit `b749b85`）、#120（commit `614833d`）、#121（commit `9ba3065`）与 #125（commit `8923e79`，含搜索页 `ListView` 虚拟化）均 success（#123/#124 因并行提交未格式化失败，已由 `8923e79` 修复）；性能实测、Linux GUI 与 Windows 真机待验，不得写成达标。详见 [`XY-IMPL-099`](../engineering/XY-IMPL-099_XY-PLAN-035搜索发现投影与封面链路P0实施记录_v1.0.md)。

### P2 契约与文档修订记录（2027-01-01，历史记录：当时仅文档、未改代码）

- 用户拍板：旧 `books` 模型**直接替换**为行模型（不保留兼容期/不双写）；Binder 按窗口逻辑宽度计算列数/行数并投影行模型，Slint 只用 `ListView` 渲染可见行；嵌套数组行形状 `{row-index, items:[...]}`；增量更新与现有 `ExploreProjectionCache` 对齐；性能优先。
- 已改文档：`XY-SPEC-003` 升版 `v2.3`（新建文件、v2.2 归档保留）新增 §2.13.4 补充行模型与字段/回调契约；`XY-ARCH-008 §11.1` 增补虚拟化边界与变更记录；`XY-DESIGN-005` 新增 §10.4/§12.6 行布局与行距实现说明（视觉参数不变）并更新头部/变更记录；本计划 §4.3/§5.2/§6/§7/§8/§10 同步，`ShelfPanels.slint` 更正为 `ui/pages/BookshelfPage.slint`；`XY-PLAN-036` 更新为“决策已确认·文档修订完成”并追加修订记录；`00-项目文档总索引.md` 追加 v6.44。
- 当时未做/待办（后续均已完成）：Slint/Rust 代码实施、门禁与 Linux GUI 实测、Windows 真机复验、`XY-IMPL-101` 实施记录；其中代码实施与 Linux GUI 由 `XY-IMPL-101` 完成，性能阈值仍待实测后冻结。

### P2 发现书单/书架按行虚拟化实施记录（2027-01-01，`XY-IMPL-101`）

- 提交与构建：`ad80af3` 完成代码实施（22 个文件，新增 `bindings/row_grid.rs`、`bindings/row_layout.rs`、`bindings/bookshelf/bookshelf_rows.rs`）；首轮 CI #126 仅因 `row_grid` 单测把 1050 宽发现列表 630px 误期望 1 列失败，`c7b0ecb` 修正为 2 列后 CI #127（run `53112540829`）全步骤 success；`linux-build` 标签 `build-linux-xy035-20270101`（run `53113826795`）构建 success，下载产物 SHA-256 核对一致。
- 实现：`ExploreUi.books`/`ShelfUi.books` 直接替换为 `book-rows`/`shelf-book-rows` 行模型（列数/行数由 Binder 计算，Slint 仅用 `ListView` 渲染可见行）；发现书单行级增量（列数变化/非前缀追加重建，可追加只更新受影响行并 `push`；`toggle-books-view` 与切源复位）；书架行模型 + 封面到达下转行内 `VecModel` 逐项 `set_row_data`；`window.rs` 跨断点重算、`appearance.rs` 卡片/列表切换刷新、`main.rs` 启动列数投影；错误/空态/「加载更多」移出 `ListView` 固定在上下方。
- 门禁：`engine_gate` 0 errors/0 warnings；`ui_gate` `app.slint=760`、errors=0、warnings=1（已达上限提示）；`cargo fmt` 与 `cargo check --offline --tests` 通过。
- Linux GUI（Xvfb `:99`，`SLINT_BACKEND=winit-software`，`1050×660`，窗口管理器最小宽 `720×660`；合成夹具：书架 122 本、本地回环源发现每页 20 条）：书架卡片 6 列与列表 3 列均从顶部滚到底部（末行 001 与示例书、122 本可达），窗口 `720` 时列表重投影 2 列并保持滚动位置；发现宽屏列表 2 列、点击加载更多 20→40 条追加后再滚动到 040，网格 4 列滚到底部 037～040，重选源复位列表；窄屏 `720×660` 书单页列表 1 列、网格 4 列滚到底部 037～040；全程无崩溃/无空白行，应用日志仅系统 xdg 警告。截图与夹具说明见 `docs/test/evidence/linux-gui-20270101-xy035-virt/`。
- 未验：Windows 真机、性能阈值实测冻结（帧耗时/滚动 P50/P95 未采集，不宣称 16ms 达标）、封面到达行级更新真实截图（合成源无封面）、真实外网书源与 `520` 以下窗口 GUI（列数纯函数单测覆盖）。

### WP4 收口核对（2027-01-02，`XY-IMPL-106 §8`）

- **`partial`**：Windows 10 真机 `build-win-wp3-20270102c` 的 `all` 与 `-Perf -Repeat 5` 通过，采集 `discover_load` p50=0.4/p95=0.6 ms、`shelf_projection` p50=2.2/p95=3.3 ms、`search_first_result` p50=12.6/p95=21.8 ms、`switch_round` p50=44.7/p95=45.3 ms（n=5，ms）；`discover-shelf` 验证列数断点与投影，12 张候选图含 520×480 全部采集成功。
- 未验/缺口：搜索页 `ListView` 固定 78px 行高自动断言与专属结果截图未实现（现有搜索页候选图仅页面壳）；`discover-shelf` 未做可见窗口卡片/列表切换交互驱动；520×480 低于 `app.slint` 声明的 `min-width: 720px` 为口径偏差待评审；性能阈值未冻结，不宣称达标；真实外网书源与 `520` 以下窗口 GUI 仍按本计划保留。

> **2027-01-02 后续进展**：`discover-shelf` 可见窗口卡片/列表切换交互驱动已按 `XY-PLAN-034 §16` 实施并经 `build-win-wp4-discover-shelf-20270102a` Windows 10 真机默认 `all` 复验通过（`report-0.1.0-20270102-181641.zip`，`discover-shelf-ui/*` 9 项全通过，16/16 基线比较 `pass`、`diff_count=0`；证据 `docs/test/evidence/windows-real-test-wp4-discover-shelf-20270102/`，见 `XY-IMPL-112`）。搜索页 78px 行高断言与真实搜索结果专属截图已按 `XY-PLAN-034 §17` 实施，并经 `build-win-wp4-search-results-20270102c` Windows 10 真机默认 `all` 复验通过（`report-0.1.0-20270102-195635.zip`，`search-results-ui/*` 7 项全通过，16/16 基线比较 `pass`、`diff_count=0`；证据 `docs/test/evidence/windows-real-test-wp4-search-results-20270102/`，见 `XY-IMPL-113`；已登记更正 1 张 `reader/720x520` 缺陷基线）。上述两项缺口关闭；520×480 口径、高 DPI/字体人工确认、性能阈值冻结、真实外网书源与 `520` 以下窗口 GUI 仍按原口径保留。
