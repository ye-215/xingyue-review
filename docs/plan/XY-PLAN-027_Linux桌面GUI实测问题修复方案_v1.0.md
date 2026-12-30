# XY-PLAN-027：Linux 桌面 GUI 实测问题修复方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-027 |
| 日期 | 2026-12-30 |
| 基线 | `linux-build-008`（run `52601712775`，commit `31cf5b2`） |
| 输入 | [`XY-TEST-005`](../test/XY-TEST-005_GitHub_Linux构建桌面GUI实测记录_v1.0.md)、[`问题登记`](../test/evidence/linux-gui-20261230/01_issue_register.md) |
| 范围 | `LINUX-001`～`LINUX-005`（005 拆为 005a～005d） |
| 状态 | 已实施·已关闭：LINUX-001～004、LINUX-005a/b/c 与 LINUX-005d Phase 1/2 均已修复并通过 Linux GUI 复验（详见 `XY-IMPL-078`、`XY-IMPL-079`） |

## 1. 目标与约束

### 1.1 目标

按 `XY-TEST-005` 实测证据修复 5 个问题：远程封面缓存后返回书架 P0 崩溃、Legado `exploreUrl` 路由冲突、维护页分类点击失效、维护页默认窗口不可滚动、订阅文章 4 项展示/内容缺陷；修复后重新触发 `linux-build` 并在 Xvfb/openbox 环境按原夹具复测，形成 `XY-IMPL-*` 实施记录与复验证据。

### 1.2 必须遵守的规范

- `XY-ARCH-005 v1.2`：主路径边界与页面职责；订阅域、设置/维护页归属不改变。
- `XY-ARCH-008 v1.0`：UI 与业务分离；Binder 只做投影；`.slint` 不访问业务/存储/网络；回调向上；禁止跨边界 panic；长耗时后台化；页面布局按 `LayoutClass`；ScrollView 按既有页面惯例使用。
- `XY-ARCH-009 v1.0`：平台能力不冒充；Linux 文件选择仍依赖 `zenity`/`kdialog`，不在本方案内伪造选择器。
- `XY-ARCH-011 v1.1`：UI 线程不做阻塞 IO/网络；错误结构化、文案与技术细节分离；SSOT；清缓存保护用户数据；诊断脱敏。
- `XY-PLAN-016`：订阅卡片/详情 meta 口径为「来源名 · 分类/时间」，不是文章 URL；舞台保留真实类型与状态，不伪造媒体内容。
- `XY-ADR-0018` / `XY-IMPL-066`：CHAIN-05 图片首期仅 PNG，限额与缓存策略沿用，不新增第三方解码依赖。

### 1.3 非目标

- 不修环境受限项（无 portal 导致文件选择失败、Windows WebView2 安装/挑战回注、Windows 控制台隐藏）。
- 不扩展 `XY-PLAN-025 Phase 5` 内存/几何/位图预算，不在本轮补性能基准。
- 不改数据库 schema、不新增依赖、不改 `Cargo.lock`、不把业务逻辑写进 `.slint`。
- 不把订阅舞台改造成完整浏览器/HTML 渲染器；005d 的图片渲染按阶段实施（见 §3.5.4）。

## 2. 实施顺序

1. **批次 A（阻断/高优，先合入）**：`LINUX-001` → `LINUX-003`/`LINUX-004` → `LINUX-002` → `LINUX-005a/b/c`。
2. **批次 B（内容增强）**：`LINUX-005d` 先做“不静默丢图”的文本占位与内容块模型，再按独立阶段接图片下载/缓存/舞台渲染。
3. 每批完成后执行 §4 自动化门禁；批次 A+B 完成后统一触发 `linux-build`，按 §5 复验并回写文档。

## 3. 逐项修复方案

### 3.1 LINUX-001（P0，CHAIN-02）：远程封面缓存成功后返回书架 panic

**根因（已定位）**：`apps/reader-desktop/src/bindings/cover_surface.rs::finish_cover_probe` 在成功且带 fingerprint 的分支里 `let mut borrowed = state.borrow_mut();`，随后立即 `return refresh_current_cover_surface(state, window);`；Rust 临时守卫在返回表达式求值期间仍存活，`refresh_current_cover_surface` 首行 `state.borrow().routes.current()` 触发 `RefCell already mutably borrowed`（panicked at `cover_surface.rs:145`）。

**修复方案（最小、可验证）**：

1. 把 `finish_cover_probe` 中更新 `cover_versions`/封面缓存元数据的 `borrow_mut()` 收敛到独立块 `{ let mut state_ref = state.borrow_mut(); ... }`，块结束释放借用后再调用 `refresh_current_cover_surface`；不要依赖返回表达式末尾的临时值 Drop。
2. 保留失败/无 fingerprint 分支现有语义：失败只更新失败态/占位，不清除其他书籍缓存。
3. 可选加固：`refresh_current_cover_surface` 仅读取投影，不在内部再次 `borrow_mut()`；补注释说明借用顺序，避免后续回归。
4. 不引入全局锁/线程变更，不把封面探测移回 UI 线程（继续遵守 ARCH-008/011 后台化）。

**测试与验收**：

- 单测（`cover_surface` 可测试纯函数/状态机）：成功带 fingerprint 回写后调用刷新不 panic；失败分支、无 fingerprint 分支行为不变。
- 桌面回环/集成（内存受限主机可至少 `cargo check --tests`；大内存或 CI 执行）：有效远程 PNG → 缓存成功 → 返回书架连续多次无 panic；带缓存重启正常显示封面不崩溃。
- GUI 复验：准备 `cover.png`，点书详情→返回书架→重启，进程存活且书架显示封面；日志无 `RefCell already mutably borrowed`。

### 3.2 LINUX-002（P1，WIN-005）：Legado `exploreUrl` 与发现路由冲突

**根因（已定位）**：`apps/reader-desktop/src/composition/native_source/explore.rs::CompositeExploreSource::route` 只允许 `fixture://`、`http://`、`https://` 三种前缀，其余返回「不支持的发现地址」；而 `crates/xy-reader-source/src/pipeline/search.rs::explore_categories/explore_books` 明确按 Legado 语义支持静态 JSON 数组、`名称::url` 行、`@js:`/`<js>` 脚本，再由分类索引渲染 URL。组合根提前拒绝导致真实发现分类不可用。

**修复方案**：

1. 调整 `CompositeExploreSource::route` 口径：`explore_url` 为空 → 保持明确错误「该源未配置发现入口」；`fixture://` 前缀 → `FixtureExploreSource`（夹具严格隔离）；其余非空值（无论 `http(s)://` 还是分类文本/JSON/`名称::url`/`@js:`/`<js>`）→ `NativeExploreSource`。
2. 不修改 `xy-reader-source` 既有分类解析/渲染语义；不新增回落夹具逻辑；错误仍由源引擎结构化转换为用户安全文案（ARCH-011）。
3. 检查 `NativeExploreSource` 的 `fetch_categories/fetch_books` 是否对 `explore_url` 做二次前缀校验；若有同类前缀判断，一并改为只校验非空，交给 `explore_categories/explore_books` 判定。

**测试与验收**：

- 单测覆盖 `CompositeExploreSource::route` 或真实 `fetch_categories` 路由：空串错误、`fixture://` 走夹具、`http(s)://` 走真实、JSON 数组、`名称::url` 多行、`@js:`、`<js>` 均不被组合根拦截。
- 源引擎既有 `explore_categories/explore_books` 测试全通过；新增一项端到端回环（本地 HTTP 站点 + 分类文本/JSON 源）拉取分类和书单成功。
- GUI 复验：导入含标准 `exploreUrl` 分类的测试源，发现页展开可见分类，点分类进入书单；夹具源/空 `exploreUrl` 仍显示原有空态/错误，不串源。

### 3.3 LINUX-003（P1，XY-PLAN-025 Phase 6）：维护页「数据与存储」点击无反应

**根因（已定位）**：`MaintenancePage.slint` 左栏/窄屏按钮发出 `root.set-category(0/1)`；`page_ui.slint:629` 已声明 `callback set-maintenance-category(int)`；`storage_settings.rs:212` 已有 `ui.on_set_maintenance_category(...)` 接线；但 `ui/app.slint` 的 `MaintenancePage { ... }` 绑定只写 `category <=> MaintenanceUi.maintenance-category`，漏了 `set-category(index) => { MaintenanceUi.set-maintenance-category(index); }`。

**修复方案**：

1. 在 `ui/app.slint` 的 `MaintenancePage` 实例绑定中补 `set-category(index) => { MaintenanceUi.set-maintenance-category(index); }`，位置与 `close-maintenance` 等回调一致。
2. 核对 `storage_settings.rs` 回调：宽屏点击左栏切分类；窄屏 `layout-class < 2` 时返回按钮逻辑保持——`category == 1` 时返回分类 0，分类 0 时关闭维护页；切换分类后刷新当前分类的概览/错误条，不丢缓存/备份数据。
3. 不改 `.slint` 布局结构（与 3.4 一并改造时保持回调声明不变）。

**测试与验收**：

- `ui_gate.py` 0/0；桌面 `cargo check --tests`。
- 交互测试（若桌面测试因内存受限不可跑，至少人工 GUI 复验）：1280×950 初始「设置与维护」→ 点「数据与存储」→右栏切到存储面板（数据目录/配额/占用）；点回「设置与维护」正常；窄屏按钮切换与返回标题一致。
- GUI 证据：点击前后截图，确认不是仅高亮变化而是内容切换。

### 3.4 LINUX-004（P1，XY-PLAN-025 Phase 6）：维护页默认窗口不可滚动

**根因（定位）**：`apps/reader-desktop/ui/pages/MaintenancePage.slint` 用 `property <length> scroll-height: root.height - root.pad - ...` 手工计算高度，并同时赋给外层 `HorizontalLayout`、左侧栏 `Rectangle` 和 `ScrollView`；`ScrollView` 未使用 `vertical-stretch: 1`，内容 `VerticalLayout` 也未按自然 `preferred-height` 参与滚动，导致 1280×950 下滚动范围异常、滚轮与焦点遍历都到不了底部。同仓库已工作的滚动页（`SourcePanels.slint:449`、`SubscriptionPanels.slint:221`、`DiscoverPanels.slint:580`）采用 `ScrollView { vertical-stretch: 1; VerticalLayout { padding...; spacing...; } }` 自然内容高度模式。

**修复方案**：

1. 重构维护页主区布局为自然高度模式：
   - 外层 `VerticalLayout` 占满页面（宽度由 `content-width` 控制，保留居中）；
   - 顶部标题/说明/错误条/窄屏切换按钮保持自然高度，不再参与 `scroll-height` 公式；
   - 主区 `HorizontalLayout` 使用剩余高度（`vertical-stretch: 1` 或由外层布局分配），左栏与右栏同高；
   - `ScrollView` 设置 `vertical-stretch: 1`，内部内容 `VerticalLayout` 以自然 `preferred-height` 布局，删除 `scroll-height` 属性及所有引用；侧栏卡片高度随主区伸缩，不固定为 `scroll-height`。
2. 错误条出现/消失时由布局自然让位，禁止再用 `+44px` 手算补偿；`entry-notice`、缓存概览/分类列表/诊断/备份/功能入口保持原有间距与滚动可达。
3. 保留 `layout-class < 2` 窄屏单栏逻辑；不改变任何业务回调/数据投影。

**测试与验收**：

- 静态/门禁：`ui_gate.py` 0/0（文件行数棘轮满足）、`cargo fmt`。
- GUI 复验矩阵：1280×950（默认，必须能滚到最底部缓存/诊断/备份/功能入口）；窗口放大/缩小（不裁切、不出现双滚动条）；触发一条错误条后再滚动到底部；窄屏（如 760×600）单栏可滚动且返回按钮正常。
- 操作方式：滚轮 + Tab 焦点遍历均能到达底部按钮，并在滚动后截图/记录控件可见。

### 3.5 LINUX-005（P2，CHAIN-01）：订阅文章 4 项缺陷

#### 3.5.1 LINUX-005a：加载完成后残留「正在加载正文…」

**根因**：`apps/reader-desktop/src/bindings/subscription/subscription_reader.rs` 的 `begin_open_subscription_article` 设置 `window.set_sub_message("正在加载正文…")`；`apply_subscription_reader` 的 `ArticleReady` 与 `MediaReady` 分支写入正文/媒体态但未清空 `sub_message`，只有 `Error`/`Loading` 改文案。

**修复**：`ArticleReady`/`MediaReady` 成功分支统一 `window.set_sub_message("".into())`（或设置与当前状态一致的短状态，不得残留旧加载文案）；`Error` 分支保持结构化安全错误文案；`Loading` 分支保留加载提示。若舞台页有独立 status 字段，确保不会重复显示。补投影单测：Loading→Ready 后 `sub_message` 为空、Error 后文案为安全错误且可重试。

#### 3.5.2 LINUX-005b：文章舞台眉题硬编码「文章阅读占位」

**根因**：`apps/reader-desktop/ui/pages/SubscriptionStagePage.slint:462` 固定 `text: "文章阅读占位"`，但根组件已有真实 `kind-label`（默认「文章阅读」）。

**修复**：将该眉题改为 `text: root.kind-label`（文章舞台即「文章阅读」；后续若扩展其他文本舞台沿用真实类型标签），不再写死“占位”。若设计需要在加载/错误态显示状态，由 `root.status` 或 `root.message` 承担，不在 `.slint` 拼业务文案。核对 `XY-PLAN-016` 原型与 `XY-DESIGN-006`，不新增无依据文案。

**验收**：打开订阅文章后页面不再出现「文章阅读占位」；文章/视频/漫画/音频/图片舞台眉题与实际类型一致；`ui_gate.py` 0/0。

#### 3.5.3 LINUX-005c：副标题显示 feed URL（来源名未回填）

**口径修正**：按 `XY-PLAN-016`，资源卡片/详情/舞台副标题应展示来源名（如「星阅测试订阅源 · 时间/分类」），**不是文章链接**；`subscription_articles.link` 已正确保存文章地址，UI 投影也未误取链接。实测显示 `http://127.0.0.1:8765/feed.xml` 的直接原因是 `subscription_sources.name` 被保存成 URL：

- `crates/xy-reader-app/src/subscription/usecases/add_subscription_source.rs`：`draft.name.trim().is_empty()` 时把 `source_url` 直接作为 `name`；
- `crates/xy-reader-net/src/feed/mod.rs::parse_feed` 已解析 `ParsedFeed.title`（RSS/Atom channel/feed title），但 `FeedFetchPort::fetch_articles` 只返回 `Vec<FeedArticleDraft>`，把标题丢弃；`RefreshSubscription`/存储刷新链路没有回填来源名。

**修复方案**：

1. **契约扩展（不破坏 schema）**：在 `xy-reader-model` 订阅端口引入抓取结果（如 `FetchedFeed { title: String, articles: Vec<FeedArticleDraft> }`），`FeedFetchPort` 返回该结果；`RealFeedFetch` 将 `ParsedFeed.title`（trim）一并返回，`FixtureFeedFetch` 返回固定夹具标题/空标题，`CompositeFeedFetch` 透传。同步更新所有实现与测试假件。
2. **刷新时回填名称（只补默认名）**：`RefreshSubscription` 成功后调用订阅仓储新增方法（如 `backfill_source_name_if_default(source_id, feed_title, now_ms)`），SQL 只在 `TRIM(name) = '' OR TRIM(name) = TRIM(source_url)` 时更新 `name`，不覆盖用户手工命名，不新增/修改表结构；标题为空或过长按策略截断（建议 trim 后最多 120 字符），失败只记录不影响文章刷新结果。
3. **添加时的兜底**：`AddSubscriptionSource` 保留用户填写名称优先；名称留空时暂存 URL 作为默认值，待首次刷新由 feed title 回填；若首次抓取失败，UI 继续显示 URL/默认名，不伪造标题。也可在后续优化为添加时预抓取，但不得阻塞添加弹窗或引入新网络依赖。
4. **投影核对**：卡片 `meta`/详情 `sub_reader_subtitle` 继续使用 `source.name`（来源名）而非 `article.link`；若候选源名仍是 URL，可按 `XY-ARCH-011` 脱敏/缩短展示（仅显示 host 或默认「订阅源」），但不把文章链接塞进副标题。

**测试与验收**：

- `parse_feed` 已有标题测试 + `RealFeedFetch` 回传标题测试；`Cache`/Mock/Fixture 实现全量适配。
- 仓储 SQL 测试：默认名（空/等于 URL）被 feed title 回填；用户自定义名不被覆盖；空标题不更新；重复刷新幂等。
- GUI 复验：清空/新建本地 RSS 源仅填 URL → 刷新后源名称变为「星阅测试订阅源」，卡片/详情/舞台副标题显示来源名·时间而非 feed URL；手工命名源刷新后名称保持。

#### 3.5.4 LINUX-005d：订阅正文内嵌 `<img>` 被静默剥离

**根因**：`ArticleContentPort::load_article_content` 返回 `String`；`xy-reader-net::feed::article::extract_article_text` 与 `html_to_text` 只产出纯文本；订阅舞台 `SubscriptionStagePage.slint` 只渲染单个 `Text`，没有富内容块/图片资源模型。CHAIN-05 的图片能力目前只接在书籍阅读页 `ReaderPage`，未复用到订阅舞台。

**分阶段方案（诚实边界）**：

- **Phase 1（本批，止血：不静默丢图）**
  1. `xy-reader-net::feed::article` 增加保守的 HTML 块抽取：段落文本 + 有序图片引用（`src`/`data-src` 解析、拒绝 `javascript:`/`file:`、相对 URL 按文章最终 URL 规范化、同文上限与去重；规则与 CHAIN-05 保持一致）。
  2. `ArticleContentPort` 保留旧 `load_article_content` 作为兼容默认（把块降级为带 `[图片]` 行/alt 文本的纯文本），新增块级读取（或扩展返回结构）；真实实现按块返回，失败仍返回安全中文提示。
  3. 订阅舞台投影把块渲染为段落；图片块先显示明确占位（如「[图片：alt]」或「图片暂不可显示」），不消失、不伪造图片地址；正文抽取单测覆盖 `<img>` 在段落前/中/后、相对路径、危险 scheme、无 alt。
- **Phase 2（独立阶段，完整渲染）**
  1. 复用既有图片能力：桌面 `ImageAssetService`/`ImageAssetPort` 下载、校验 content-type、PNG 首期解码（ADR-0018 限额）、`CacheKind::Image` 缓存；异步任务 + 代次取消/切文清理，UI 线程不触网不读盘（ARCH-008/011）。
  2. 订阅舞台增加图片块列表/或块级 `Image` 投影（Binder 提供已解码 `slint::Image` 或受控资源句柄）；加载中/失败/超限保留占位与 alt 文案，不崩溃；JPEG/WebP 按 ADR-0018 当前限制显示明确占位提示。
  3. 若需要改 `XY-SPEC-001/003/007` 内容模型/缓存键或新增依赖，先更新规格并走 ADR，不在本批偷偷改契约。

**验收**：Phase 1 后订阅文章源 HTML 中 `<img>` 不再静默消失，文本占位/alt 可见，单元测试通过；Phase 2 后在支持 PNG 的夹具上图片随正文位置显示、切换文章/关闭舞台无过期图片回填、失败显示中文占位；不支持的格式不崩溃。

## 4. 自动化验证清单

每批提交前必须执行（按当前环境能力记录实际结果，不宣称未跑项）：

1. `cargo fmt --all -- --check`（根）与桌面 crate `cargo fmt --check`。
2. `python3 tools/engine_gate.py`、`python3 tools/ui_gate.py` 0/0。
3. 受影响共享 crate 单测：`xy-reader-app`、`xy-reader-net`、`xy-reader-source`、`xy-reader-store`、`xy-reader-model` 相关测试；桌面 `cargo check --tests`；内存允许时跑桌面相关单测（否则在实施记录明确登记 OOM 未跑）。
4. `cargo test --workspace --no-fail-fast`（受 3.9 GiB 环境限制时按现有记录口径说明）。
5. 不新增依赖、不改 `Cargo.lock`、不改 schema 迁移；`git diff --check`。

## 5. GitHub Linux 构建与 GUI 复验

1. 推送修复提交到任务分支，按 `XY-RUNBOOK-002` 手动触发 `linux-build`（或打 `build-linux-*` 标签），记录 run id、commit、产物 SHA-256。
2. Xvfb/openbox 环境复用 `/tmp/xy8test` 夹具（有效 `cover.png`、RSS `feed.xml` 标题「星阅测试订阅源」、含 `<img>` 文章页、标准 `exploreUrl` 测试源、维护页多分类缓存）。
3. 复验矩阵（逐项留截图/日志/DB 查询）：
   - `LINUX-001`：远程封面缓存成功返回书架 + 带缓存重启各 1 次，进程不退出。
   - `LINUX-002`：标准 `exploreUrl` 源分类可见、进书单成功；空/夹具仍正确。
   - `LINUX-003`：宽屏点「数据与存储」内容切换；窄屏切换/返回正常。
   - `LINUX-004`：1280×950 滚轮与焦点遍历到底部，错误条显隐与缩放窗口不裁切。
   - `LINUX-005a/b/c`：加载提示消失、眉题「文章阅读」、来源名回填且自定义名不被覆盖。
   - `LINUX-005d`：Phase 1 占位可见；若 Phase 2 已合入则 PNG 图片渲染/失败占位/切换清理通过。
4. 更新 `XY-TEST-005` 复验结论、`00-项目文档总索引.md`，新增 `XY-IMPL-*` 记录并将本计划状态改为「已实施/已关闭」或列明剩余项。

## 6. 风险与边界

- **LINUX-002**：把非 `fixture://` 全部交给 Native 后，需确认 `NativeExploreSource` 不再做 URL 前缀过滤；夹具源仍严格隔离，避免真实源误走夹具。
- **LINUX-004**：Slint 布局改动可能影响窄屏/错误条/高窗口；按 §3.4 矩阵逐尺寸验收，必要时只改容器 stretch 不改业务绑定。
- **LINUX-005c**：扩展 `FeedFetchPort` 会触及多个测试假件，但属于模型层契约变更且不改 schema/依赖；若实施评估影响过大，可先落“刷新后通过单独轻量元数据抓取”方案，但必须保证不重复拉取正文、不阻塞 UI、仍只补默认名。
- **LINUX-005d**：Phase 2 修复深度受 CHAIN-05 当前仅 PNG 与订阅舞台非排版页限制；禁止用伪造文本/假图片/静默降级冒充完成，未覆盖格式明确显示占位与限制说明。
- 本方案不改变 `XY-TEST-005 §4.1` 环境受限项的结论，不用 Linux 无 portal 结果判产品文件选择缺陷。

## 7. 实施与复验结论

- 实施记录：[`XY-IMPL-078`](../engineering/XY-IMPL-078_Linux桌面GUI实测问题修复与复验记录_v1.0.md)；问题状态同步至 [`01_issue_register.md`](../test/evidence/linux-gui-20261230/01_issue_register.md)。
- `LINUX-001/002/003/005a/005b/005c/005d Phase 1`：提交 `181dd02`，`build-linux-009`（run `52653595324`）GUI 复验通过。
- `LINUX-004`：`181dd02` 首轮按 §3.4 改 stretch 后 GUI 滚轮仍不动；追加提交 `8622b62`，在 `ScrollView` 内增加无条件内容栈承载条件分类布局，`build-linux-010`（run `52659285331`）在 1280×950 与 760 窄屏下复验通过。
- `LINUX-005d`：Phase 1 实际实现为纯文本 `[图片]`/`[图片：alt]` 占位，未实施计划中的块级模型与图片 URL 规范化；Phase 2 已由 [`XY-IMPL-079`](../engineering/XY-IMPL-079_Linux订阅正文图片渲染与缓存复验记录_v1.0.md) 完成：提交 `fce5c6c`（格式修正 `96c6e67`），新增正文块级内容模型与图片元数据、`<img>` 提取/相对 URL 解析/去重、复用 `ImageAssetPort` 的后台 PNG 下载解码与缓存、订阅舞台文本/图片块渲染、JPEG/404 中文占位、切文/关闭舞台取消与过期结果丢弃；`build-linux-011`（run `52668752597`）GUI 复验通过。
- 本次实施未新增依赖、未修改 `Cargo.lock` 与数据库 schema；自动化验证与未运行项见 `XY-IMPL-078 §3`、`XY-IMPL-079 §3`。计划内问题全部关闭，环境受限项仍按 `XY-TEST-005 §4.1` 管理。
