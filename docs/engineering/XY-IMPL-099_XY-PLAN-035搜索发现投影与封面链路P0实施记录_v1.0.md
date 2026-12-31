# XY-IMPL-099：XY-PLAN-035 搜索、发现与桌面 UI 交互流畅度优化 P0 实施记录 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-IMPL-099 |
| 版本 | v1.0 |
| 日期 | 2027-01-01 |
| 关联方案 | `XY-PLAN-035 v1.0`（§4 P0-1/P0-2/P0-3、§6 分阶段、§7 约束） |
| 上位规范 | `XY-ARCH-008 v1.0 §5.2/§5.3`、`XY-ARCH-011 v1.2 §6`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1`、`XY-SPEC-003 v2.2（补充 1）`、`XY-DESIGN-005 v1.0` |
| 状态 | P0-1/P0-2/P0-3 已实现并通过本地编译/门禁与 GitHub CI；P1 已补失败负缓存 TTL/可见区优先/既有发现缓存核验/加载更多增量；P1 书架封面行级刷新与无新依赖的后台降采样（最大边 720）已补；P2 搜索页结果列表已改 Slint `ListView`（固定行高 78px），发现书单/书架虚拟化与性能阈值实测未实施；Linux GUI 与 Windows 真机待验 |

## 1. 实施范围与约束

- 仅改桌面 Binder/投影、封面调度与 `xy-reader-app` 的只读借用/端口访问器；不改搜索会话状态机、发现状态语义、`XY-ADR-0020/0021` 冻结边界、schema v11/迁移、Route/Overlay/页面 ID/global、依赖与 `Cargo.lock`。
- 未改 Slint 文件：`app.slint=757` 行、`ui_gate` 0/0；所有新增文件 ≤400 行并通过 `engine_gate` v1.6 0/0。
- 封面后台解码仅在后台任务调用 `slint::Image::load_from_path(...).to_rgba8()`，跨线程返回 `SharedPixelBuffer<Rgba8Pixel>`；UI 线程只做 `slint::Image::from_rgba8` 包装，不再在事件循环内读盘解码或同步写库。

## 2. 实现明细

| 阶段 | 文件 | 改动 |
|---|---|---|
| P0-1 搜索投影 | `bindings/search_projection.rs`（新，285 行）、`bindings/search_projection_util.rs`（新，182 行）、`bindings/search.rs`、`bindings/search/progress.rs`、`app_state.rs`、`main.rs` | 新增 `SearchProjectionCache`（query/exact/group、原始结果长度与内容哈希、筛选键、`ModelRc<SearchResultItem>`）；原始结果内容签名不变时复用筛选结果与 Slint 模型，不重建结果/历史/分组模型；追加结果时校验旧前缀哈希一致后原位 `VecModel::push` 新行；筛选/排序或内容变化才整表重建；去掉每次投影的 `state_items()` 整表克隆，改为借用 `SearchState` 结果切片；`source_group_map` 按书源列表签名缓存；`search_history`/`search_groups` 模型按字符串签名跳过重设。 |
| P0-2 发现投影 | `bindings/explore.rs`、`bindings/explore/models.rs`、`bindings/explore/entry_models.rs`（新）、`bindings/explore/book_models.rs`（新）、`crates/xy-reader-app/src/features/explore/feature/entries.rs`、`app_state.rs` | 移除 `apply_explore_state` 的 `snapshot()`/`visible_entries()`/`selected_books()` 深拷贝；新增 `ExploreFeature::visible_entry_refs()` 借用读取；新增 `ExploreProjectionCache`，`groups` 按签名跳过、`entries`/`books` 按行签名增量更新（旧键前缀 + 前缀行签名不变时仅 `set_row_data` 变化行、追加行 `push`，结构变化才整表重建）；`selected_categories` 按签名跳过；封面 token 纳入书单行签名，封面到达只刷新对应书行。 |
| P0-3 封面链路 | `bindings/cover_memory.rs`、`bindings/shelf_covers.rs`、`bindings/cover_surface.rs`、`crates/xy-reader-app/src/host.rs` | `CoverJobResult` 增加 `decoded` 像素缓冲，后台 `prepare_cover_job` 完成解码与远程封面 `record_image_cache` 元数据登记（经 `ReaderSliceHost::image_cache_registry()`），UI 线程只封装图像；`CoverMemoryCache` 增加 `take_pending_limited`/`state_token`；封面后台并发限额桌面 4/低配 2（`AppState.cover_inflight`），完成一个补排下一个；发现页 `cover_image_parts`/`cover_token_parts` 支持行级封面更新。 |
| P1 部分 | `cover_memory.rs`、`shelf_covers.rs`、`shelf_covers_tests.rs`、`cover_surface.rs`、`explore/models.rs`、`search_projection.rs`、`composition/logging.rs`、`log_macro.rs` | 已落地：①封面并发上限（4/2）与完成后续排；②失败负缓存 `CoverEntry::Missing(Instant)` + `COVER_MISSING_TTL=300s`，过期后自动清版本键重新排队；③`take_pending_limited` 按 LRU 顺序取任务，最近投影/可见行优先；④发现入口/书单“加载更多”增量 push；⑤封面元数据落库移出 UI 线程；⑥新增 `log_info!`，搜索/发现投影耗时 ≥8ms 写有界性能日志（elapsed/条数/cache_hit/rebuilt）。核验既有发现缓存：`DefaultExploreRepository` 已有分类/书单持久缓存（非强制刷新先读缓存），`ExploreFeature` 失败/加载中保留旧 `books_by_category`/分类数据并由 `stale` 标记，满足旧数据先行与分类/书单会话缓存口径，本轮未重复造缓存。未落地：书架封面行级 `set_row_data`（`cover_surface.rs` 书架路由仍走 `set_books` 整表）。 |
| P1 书架封面（追加） | `cover_surface.rs`（220 行） | 书架路由封面到达不再 `set_books` 整表重建：按现有 `VecModel<ShelfBookItem>` 逐行 `cover_image` 取缓存图并比较 `Image`（指针/缓存键相等），仅变化行 `set_row_data`；模型不可下转时才回退整表重建。 |
| P1-2 后台降采样（追加） | `bindings/cover_decode.rs`（新，78 行）、`shelf_covers.rs`（366 行）、`bindings/mod.rs` | 不新增图像依赖：后台解码得到 RGBA 后按最大边 720 做双线性等比缩小（480×720 以下原样返回），再交 UI 包装；原始文件与落盘缓存不变；含小图不缩放、大图比例/颜色保持 2 项单测。 |
| P2 搜索页虚拟化（追加） | `ui/pages/SearchPage.slint` | 搜索结果列表由 `ScrollView + VerticalLayout + for` 改为 Slint `ListView`（固定行高 78px，仅实例化可见行）；结果模型、`SearchResultItem` 字段、点击/键盘选中与样式不变，行间距由 2px 变为 0（唯一视觉差异，待 Linux GUI 截图核对）。 |
| P2 发现/书架 | — | 未实施：发现书单网格/列表与书架卡片为多列/换行布局，按行虚拟化需要新增行模型属性（触碰 `XY-SPEC-003` 需先升版归档）或拆分组件；本轮未改 `ExploreUi`/`ShelfUi` 契约，留待后续按规范升版后实施。性能阈值尚未实测冻结。 |

## 3. 验证与未验项

- 本地：`cargo fmt --all` 通过；`cargo check --offline --manifest-path apps/reader-desktop/Cargo.toml` 通过；`cargo check --offline --tests --manifest-path apps/reader-desktop/Cargo.toml` 通过；新增 `search_projection_util` 2 项单测（精确/分组筛选与结果内容哈希/前缀稳定性）；`python3 tools/engine_gate.py` 0 errors 0 warnings；`python3 tools/ui_gate.py` errors=0 warnings=0（`app.slint=757`）。
- GitHub CI：`ci.yml` #118（commit `27162a9`）在“独立桌面壳 fmt/build/test”步骤失败（原因是 `apps/reader-desktop` 独立 workspace 未执行 `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml --all`，fmt 检查 0 秒失败）；补格式化提交 `b749b85` 后 `ci.yml` #119（run `53011666137`，9m 54s）**success**（根 workspace fmt+test、独立桌面 fmt/build/test、xy-doctor、UI 门禁、引擎门禁、基准骨架、711 源合成冒烟全部通过）。提交 `614833d`（P1 收尾：负缓存 TTL/可见区优先/慢投影埋点/拆测试模块）后 `ci.yml` #120（run `53016439879`）**success**，根与独立桌面 workspace 的 fmt/build/test、`xy-doctor`、UI 门禁、引擎门禁、基准骨架与 711 源合成冒烟全部通过。完整桌面二进制单测、Linux GUI 与 Windows 真机仍未验。
- 未验（不得写成达标）：搜索 800+ 条/发现 20 张封面/多页加载的真实帧耗时与阈值；书架封面行级更新；缩略图；列表虚拟化；Linux GUI 与 Windows 真机复验；`XY-PLAN-032 §4` 按钮/状态机、`XY-ADR-0021` WebView 边界回归需 Linux GUI 与 Windows 真机复核（CI 已覆盖编译/门禁/既有测试）。
- 已知行为说明：`CoverMemoryCache::take_pending` 与旧 `explore_cover::book_items` 保留为兼容/测试辅助但当前投影主路径不再调用，后续可清理；书架路由封面完成仍整表 `set_books`，滚动可能仍受书架重建影响，列入 P1 收尾。

## 4. 后续建议

1. 先触发 GitHub CI 与 `build-linux-*`，在 Xvfb 以 711/2569 源夹具复测搜索/发现/封面流程并归档证据。
2. P1 收尾优先补书架封面行级更新、失败负缓存 TTL 与发现旧数据先行；P1-2 缩略图需用户确认是否允许新增图像依赖。
3. P2 虚拟化改 Slint 前先拆 `DiscoverPanels.slint`（753 行）并升版 `XY-SPEC-003`（若动契约字段）。

## 5. 追加：P1 收尾与埋点（2027-01-01）

- 失败负缓存：`CoverEntry::Missing` 改为携带 `Instant`，`COVER_MISSING_TTL = 300s`；`cover_image_parts` 命中过期 Missing 时清除版本键并重新插回 Pending，避免坏链/离线永久占缺且离线时不反复触网。
- 可见区优先：`take_pending_limited` 改为按 `order`（LRU，最近投影/可见行 `get` 提升到队首）取 Pending，再置 Loading；新增 `negative_cache_ttl_is_short_and_pending_is_taken_most_recent_first` 单测。
- 既有发现缓存核验：`DefaultExploreRepository::load_categories/load_books` 非强制刷新先读持久缓存；`ExploreFeature::begin_select_category/begin_refresh_books/begin_load_more_books` 加载时保留旧 `books_by_category`，失败仅置 `stale` 与状态，不全量清空，旧数据先行/分类书单缓存已在既有实现中满足。
- 性能埋点：`logging::info` + `log_info!`（非阻塞有界日志）；`refresh_search_projection` 与 `apply_models_to_ui` 记录 ≥8ms 的慢投影，字段包含耗时、结果条数、`cache_hit`/`rebuilt`、入口/书单条数。阈值仍待实测冻结。
- 验证：`cargo fmt --manifest-path apps/reader-desktop/Cargo.toml --all --check`、桌面 `cargo check`（含 `--tests`）、`engine_gate`/`ui_gate`；CI 结果见 §3 更新。

## 6. 追加：书架封面行级刷新与后台降采样（2027-01-01）

- 书架封面：`refresh_current_cover_surface` 的 `Route::Shelf` 分支改为读取当前 `books` 模型（`VecModel<ShelfBookItem>`），逐行取 `cover_url` 调 `cover_image`；仅当返回图与行内 `cover_image` 不等（`slint::Image` 比较为缓冲区指针/缓存键级别，代价低）时克隆该行并 `set_row_data`，其余行不动；模型无法下转时保留原整表重建兜底。未改 Slint 字段/回调与视觉。
- 后台降采样：`shelf_covers::decode_cover_pixels` 在后台线程调用新增 `cover_decode::downscale_cover`，最大边超过 `COVER_MAX_EDGE=720` 时双线性缩小到 720（保持宽高比），否则零拷贝返回；不新增 crate、不改 `Cargo.lock`、不改原始封面文件与 `CacheKind::Image` 落盘内容，所有页面共用降采样后的内存图。
- 验证：桌面 `cargo check --offline --tests --manifest-path apps/reader-desktop/Cargo.toml` 通过；`engine_gate` 0/0；`ui_gate` errors=0（`app.slint=757`）；`cargo fmt` 与 `git diff --check` 通过；提交 `9ba3065` 后 `ci.yml` #121 **success**（含独立桌面 workspace fmt/build/test 与新增单测）。
- 仍未验：真实帧耗时/阈值、Linux GUI、Windows 真机、P2 虚拟化；不得写成达标。

## 7. 追加：P2 搜索页结果列表虚拟化（2027-01-01）

- `apps/reader-desktop/ui/pages/SearchPage.slint`：结果区 `ScrollView { VerticalLayout { for item in root.results ... } }` 替换为 `ListView { for item in root.results : Rectangle { height: 78px; ... } }`，导入 `ListView`；只虚拟化实例化可见结果行，800+ 条结果时不再创建全部行。
- 保持不变：`SearchUi.results` 模型与 `SearchResultItem` 字段/回调、每行 78px 布局、悬停/键盘焦点/点击选中样式、外层 `PaperPanel` 与边距（x/y 8px、宽高减 16px）；`app.slint` 行数不变（760）。
- 已知差异与未验：列表行间原有 2px 间距在 `ListView` 中移除（Slint `ListView` 无 spacing 属性），需 Linux GUI 截图确认可接受；`scroll-to-result`/键盘焦点滚动行为未改但未实测。提交 `4c2a880` 后的 `ci.yml` #123 与 #124 因并行提交 `030567c`/`6f076a5` 带入的桌面 Rust 未格式化在 fmt 检查步骤失败；补纯格式化提交 `8923e79` 后 `ci.yml` #125 **success**（根/桌面 fmt/build/test、`xy-doctor`、UI/引擎门禁、基准骨架与 711 源合成冒烟全部通过，Slint `ListView` 编译通过）。
- 发现书单/书架多列网格未改：不改 `ExploreUi`/`ShelfUi` 契约的前提下无法在不新增行模型的情况下按行虚拟化；后续如实施，先升版 `XY-SPEC-003` 并归档旧版，再拆 `DiscoverPanels.slint` 组件。
