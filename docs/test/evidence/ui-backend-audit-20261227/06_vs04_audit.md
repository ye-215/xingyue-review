# 06 VS-04 找书加书架阶段 2 审计记录（主机 A 静态与轻量验证）

- 日期：2026-12-27
- 基线：`main 797b3e8`（`092bac2` 文档收口后的 VS-03 三项暂停与文档同步提交）；主机 A 分支 `task/vs04-audit-a`（`7dc118d`），主机 B 复核分支 `task/vs04-audit-b`（`844fdca`，基于 `7dc118d`，37 张真实 UI 截图 + 日志 + DB 快照）
- 范围：`XY-PLAN-017` 阶段 2 下一片 VS-04「找书加书架」（`XY-IMPL-004`），叠加 `XY-PLAN-016` 搜索/详情/书架筛选用法，以及找书入口涉及的发现页选源/搜索。只读审计，未改业务代码/UI/schema/依赖/迁移；仅新增审计文档与主机 A 证据（临时探测测试运行后已删除，不入库）。
- 结论（主机 A 初检 + 主机 B 真实 UI 复核完成；后续用户决定与修复方案见 §8）：主链路（搜索/真实源路径 → 详情 → 加入书架 → 更新目录 → 开始阅读/书架可见与搜索分组定位 → 重启保持）静态链路、主机 A 轻量测试与主机 B 真实 UI 均可用（`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项经 `nobody` 复验 7/7 有效 411/0）。**GAP-008（P1 非法分组半写入）与 GAP-009～012（P2：详情成功残留加载文案、空关键词未校验、错误文案前缀、发现页切源旧错残留）均经主机 B 真实 UI 确认**；未发现 GAP-008～012 之外的新 D 级缺口。**2026-12-27 用户确认：GAP-012 移交 VS-16（不纳入 VS-04 本批）；GAP-008/009/010/011 + OBS-008 修复方案已整理为 `XY-PLAN-019`（待确认启动，仅规划、不改业务代码）；VS-04 暂不判 A。**

## 1. 文档依据

- `XY-IMPL-004 v1.0`：VS-04 验收点（搜索派生不落库、详情不落库、加入书架由 `AddBookToShelf` 单一 UseCase 写 `books` + `chapters`、可选分组自动创建、更新目录保留进度、书架搜索/分组 chip 过滤、重启保持）。
- `XY-ARCH-005 v1.2 §1/§7.B`：B 找书加书架主路径与边界（加入书架单一 UseCase 组合写入、Feature 不直接操作两个 Repository、详情页抓取经 Core 端口、搜索结果属派生数据不替代书架权威书籍）。
- `XY-DESIGN-004 v1.2`、`XY-DESIGN-006`、`XY-PLAN-016` 补充 12、`docs/design/ui-prototype-paper-ink-integrated-v1.html`：搜索页、详情页、双栏/窄屏返回与按钮口径。
- `XY-SPEC-003 v1.5 §2.13`：`BookDiscoveryPort` / `SearchBooks` / `LoadBookDetail` / `AddBookToShelf` / `UpdateCatalog` 契约；搜索与详情只读、加入书架写权威表、`detail_key` 不透明、`source_key = BookSource.source_url`。
- `XY-PLAN-008 §5.5`、`XY-IMPL-027`～`032`：双轨发现路由（库内有启用且非夹具文本源时只走真实适配器；否则走夹具，真实源失败不回退夹具）；在线接口异步化基线（搜索/详情/目录已接 `AsyncTasks` + 代次；发现页真实源后续接入时必须复用）。
- `XY-IMPL-021`、`XY-IMPL-031/032`：发现页当前仅 `FixtureExploreSource`（`fixture://`），真实发现源未接入为已知边界，界面如实报「发现源适配器尚未接入」。
- 迁移路径说明：`XY-IMPL-004` 写于旧壳阶段，文中 `apps/reader-slice`、`crates/xy-reader-{core,data,feature,host}` 当前对应 `apps/reader-desktop`、`crates/xy-reader-{app,store,model,app}`（详见 `XY-IMPL-055/057`）。属与已暂停 `GAP-004` 同类的历史路径漂移，本报告记为 `OBS-005`，按用户 2026-12-27 决定不纳入当前范围。

## 2. 当前基线五层链路

| 层 | 入口/文件 | 事实核对 |
|---|---|---|
| 导航/UI | `apps/reader-desktop/ui/app.slint`（路由 2/3/13/14、双栏 `SearchPage`+`BookDetailPage`、窄屏 `BookDetailPage`）、`ui/pages/{SearchPage,BookDetailPage,BookshelfPage,DiscoverPage,ExploreBooksPage}.slint`、`ui/components/DiscoverPanels.slint`、`ui/explore_ui.slint` | 书架/底栏 `open-search` → `SearchUi.open-search`；发现页回车搜索 → `ExploreUi.search-submit` → 入搜索页；搜索双栏宽屏保留列表与查询，窄屏 `Route::BookDetail`；详情显示书名/作者/来源/类型/简介/章节数/可选分组/加入书架/更新目录/开始阅读；详情页渲染 `message` 消息条与 `failed/error-text` 重试态；发现页来源列表/分类/书单/错误横幅 |
| Binder/导航 | `apps/reader-desktop/src/bindings/{search.rs,book_detail.rs,bookshelf.rs,explore.rs,mod.rs}`、`src/navigation.rs`、`src/async_tasks.rs` | 搜索 `execute_search` 后台任务 + `generations.search` 代次，清空旧详情与 keys；结果点击 `select_search_result` 按 `search_detail_keys` 取 `detail_key` → `load_detail_key`（代次 `detail_load`/`detail_catalog`）；`on_add_to_shelf` 调 `detail_mut().add_to_shelf_in_group(&group_name, now)` 并 `refresh_shelf_view`；`on_update_catalog` 后台任务 + `generations.detail_catalog` 代次；`on_read_detail_book` → `open_reading_async`；书架搜索/分组筛选 → `load_filter_with_query` |
| Feature/用例 | `crates/xy-reader-app/src/features/search/mod.rs`、`features/book_detail/mod.rs`、`features/bookshelf/feature.rs`、`search/usecases/search_books.rs`、`library/usecases/{load_book_detail,load_book_detail_for_book,add_book_to_shelf,update_catalog}.rs`、`composite_discovery.rs` | `BookSearchFeature` 将全失败/空/部分失败映射为 `Error/Empty/Partial/Ready`（错误经 `ReadingError::user_message()`）；`BookDetailFeature` 加载/动作状态；`BookshelfFeature::load_with_query`/`load_group_with_query` 本地过滤书名/作者/来源名（不写库）；`AddBookToShelf` 校验书名/URL 后 `replace_book_with_chapters`，再 `ensure_group` + `assign_book`；`UpdateCatalog` 拉取目录非空后 `replace_chapters` + `upsert_book`；`CompositeBookDiscovery` 按库内启用真实源选择 real/fixture 适配器 |
| 端口/适配器 | `apps/reader-desktop/src/composition/native_source/discovery.rs`、`crates/xy-reader-store/src/search/discovery_fixture.rs`、`crates/xy-reader-store/src/explore/fixture_explore_source.rs` | `NativeBookDiscovery` 真实源搜索/详情/目录（后台线程执行）、结构化 `SourceFailure` 中文 `user_message()`；`FixtureBookDiscovery` 空查询返回全部示例书（3 条）；`FixtureExploreSource` 仅支持 `fixture://`，其他 URL 报 `chapter content unavailable: 发现源适配器尚未接入`；发现页操作当前同步执行但仅走本地夹具/缓存 |
| 持久化/证据 | `crates/xy-reader-store/src/database/stores/{book_store,book_group_store}.rs`、`migrations/0001`～`0011`、`bookmarks`/`read_progress` FK、测试 `b_find_and_add_book`/`u_p3_real_source_host`/`o_explore` | schema v11 未改；`replace_book_with_chapters` 单事务写 `books`+`chapters`；`chapters` 重写时 `read_progress.chapter_id`/`bookmarks.chapter_id` 由 FK `ON DELETE SET NULL` 置空，按 URL/index 兜底（`b_find_and_add_book` 验证更新目录后进度仍定位 URL/index）；`ensure_book_group` 校验分组名（trim 非空、≤12 字、禁用「全部」「默认」） |

## 3. 验收点核对

| 验收点（文档要求） | 链路与证据 | 判定 |
|---|---|---|
| 1. 搜索入口与结果（关键词、部分失败、全部失败、空结果、不落库） | `SearchPage` → `bindings/search.rs` → `BookSearchFeature` → `CompositeBookDiscovery` → `NativeBookDiscovery`/`FixtureBookDiscovery`；`u_p3_real_source_host` 验证真实源搜索、部分失败保留成功结果并显示中文失败摘要、全失败不回退夹具且不泄漏响应内容；轻量测试 2/0 | **A（主链路）+ GAP-010（空关键词）/ GAP-011（非源错误直出前缀）** |
| 2. 搜索结果打开详情（异步、代次丢弃旧结果、失败可重试） | 搜索结果点击 → `select-result` → `detail_key` → `load_detail_key` 后台任务 + 代次；失败 `detail_failed=true` + 错误文案 + 重试重新走 `load_detail`；宽屏右栏保留搜索上下文、窄屏路由 3 返回搜索；`u_p3` 真实源详情 2 章通过；`b_find_and_add_book` 夹具详情通过 | **A（主链路）+ GAP-009（成功后残留「正在加载详情…」）/ GAP-011（错误文案前缀）** |
| 3. 详情只读、不写权威表；加入书架才写 `books` + `chapters` | `b_find_and_add_book` 断言搜索/详情后 `BookshelfState::Empty`；`AddBookToShelf` 组合 `replace_book_with_chapters` 单事务写书+目录；`u_p3` 加入书架写 2 章；`b_find_and_add_book` 写 4 章、重复加入幂等不产生第二条记录、新分组「玄幻」可筛选 | **A（成功路径）+ GAP-008（分组名校验失败后半写入）** |
| 4. 加入书架可选分组与书架分组定位/搜索筛选 | `AddBookToShelf::execute_with_group` → `ensure_group`/`assign_book`；书架 `load_with_query` 匹配书名/作者/来源名（trim + 小写）、`load_group_with_query` 组内过滤；`b_find_and_add_book` 验证组内 1 本、关键词「青衫」1 本、不存在关键词 Empty；`o_explore` 与 `app lib` 通过 | **A（合法分组路径）+ GAP-008（非法分组半写入）** |
| 5. 更新目录（在线拉取、空目录保留旧目录、保留阅读进度） | `BookDetailPage.update-catalog` → `bindings/book_detail.rs on_update_catalog` 后台任务 + 代次 → `UpdateCatalog` → `fetch_chapters` → `replace_chapters` + `upsert_book`；`b_find_and_add_book` 断言更新目录后 `read_progress` URL/index/offset 保持且 `reader.open` 仍定位；`u_p3` 真实源更新目录通过 | **A（主链路）+ GAP-011（空目录/非源错误显示 `invalid input:` 等前缀）** |
| 6. 开始阅读：加入书架后可直接进入阅读 | `on_read_detail_book` 取 `detail_book_id` → `open_reading_async(Resume)` → 成功 `finish_open_success`；无 `book_id` 提示「请先加入书架」；`u_p3` 加入后真实源正文抓取通过且夹具 fetches=0 | **A（成功路径）** |
| 7. 找书入口与返回（书架/发现 → 搜索 / 详情，宽屏双栏、窄屏路由） | `open-search`、`ExploreUi.search-submit`、`open_search_from_discover`、`select_search_result`、`close-search`、`close-detail`；宽屏保留搜索列表/查询与右栏，窄屏返回逐级回退；`bindings/mod.rs` 投影 `search_back_label`（当前 SearchPage 未消费，见 OBS-006） | **A（host-b 真实 UI 复核通过，宽/窄屏查询与结果保留；OBS-006/OBS-007 维持）** |
| 8. 发现页找书入口（夹具边界、错误诚实、选源/分类/书单） | `FixtureExploreSource` 只接 `fixture://`，其他 URL 报「发现源适配器尚未接入」；界面显示错误横幅/分类空态；真实发现源未接入为 `XY-IMPL-021`/计划登记边界，不伪造 | **C（真实发现源未接入）+ GAP-012（选源切换后旧错误未清）/ GAP-011（错误前缀）** |
| 9. 搜索页空关键词校验 | `SearchPage` 点击/回车直接 `execute_search("")`；`BookSearchFeature` 不校验；夹具 `FixtureBookDiscovery` 空关键词返回全部 3 条；真实源每条失败「搜索词为空」→ `全部源失败：…`；发现页 `open_search` 对空关键词静默无提示 | **GAP-010（D/E，P2）** |
| 10. 异步与取消（过期结果丢弃、不阻塞 UI、切页不串数据） | 搜索、详情加载、更新目录均走 `AsyncTasks` + `RequestGenerations`；回调核对代次与 key/book_id；窄屏 `close_detail` 未递增 `detail_load`/`detail_catalog` 代次（隐藏态写入，无当前可见缺陷，记 OBS-007）；发现页当前同步但仅夹具本地（后续接真实源须按 `XY-IMPL-031/032` 异步化，C） | **A（搜索/详情/目录异步）+ OBS-007 + C** |
| 11. 已知能力边界 | 封面仅占位/简介纯文本（`XY-IMPL-004 §5`）；分组重命名/删除/拖拽排序归 VS-17；真实在线发现源归后续源适配阶段（`XY-IMPL-021`）；无真实源时走夹具双轨并界面明示示例源（`XY-PLAN-008 §5.5`、`SearchPage` 文案） | **C（不判 D）** |
| 12. UI 不直连 DB/网络；Binder 只调用 Feature/Host | `ui/**` 纯 Slint 模型/回调；`bindings/search.rs`/`book_detail.rs`/`bookshelf.rs`/`explore.rs` 只调用 `host.search_mut()`/`detail_mut()`/`bookshelf_mut()`/`explore_mut()`，无 `rusqlite`/`reqwest`/规则解析直连 | **A（静态通过）** |

## 4. 主机 A 实际执行

| 检查 | 结果 | 证据 |
|---|---|---|
| `cargo test -p xy-reader-app --test b_find_and_add_book --offline -j 1` | **1 passed / 0 failed / 0 ignored**，exit 0（冷编译首次 240s 超时未完成，缓存热后复跑通过） | `host-a/vs04_b_find_and_add_book.txt` |
| `cargo test -p xy-reader-app --test u_p3_real_source_host --offline -j 1` | **2 passed / 0 failed / 0 ignored**，exit 0 | `host-a/vs04_u_p3_real_source_host.txt` |
| `cargo test -p xy-reader-app --test o_explore --offline -j 1` | **6 passed / 0 failed / 0 ignored**，exit 0 | `host-a/vs04_o_explore.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **25 passed / 0 failed / 0 ignored**，exit 0 | `host-a/vs04_app_lib.txt` |
| 临时只读探测测试（`tests/vs04_probe.rs`，运行后删除） | **1 passed / 0 failed**：空搜索词夹具返回 3 本；`add_to_shelf_in_group("全部")` 返回 `Error("invalid input: 「全部」「默认」为内置分组名，不能使用")` 但书架 Ready 1 本/4 章；坏源报 `chapter content unavailable: 发现源适配器尚未接入`，切到示例源分类 Ready 后 `state.error` 仍保留同一错误 | `host-a/vs04_probe.txt` |
| `cargo fmt --check`（根） | exit 0 | `host-a/vs04_fmt_root.txt` |
| `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml --check` | exit 0 | `host-a/vs04_fmt_desktop.txt` |
| `python3 tools/ui_gate.py` | `ui_gate: app.slint=741 行；errors=0 warnings=0` | `host-a/vs04_ui_gate.txt` |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`，errors=0 warnings=0 | `host-a/vs04_engine_gate.txt` |

未在主机 A 执行：桌面壳完整测试与根 workspace 全量（4 GiB 主机链接内存/时间限制，交 8 GiB host-b）；真实外网书源（按设计仅本地夹具 + `u_p3` 本地 MockSite）；Android NDK / fixture 200 源仍受环境限制。

## 5. 缺口与观察项（详见 `03_gap_register.md`）

- **GAP-008（D，P1，host-b 真实 UI 确认）**：`AddBookToShelf` 在 `replace_book_with_chapters` 成功后再校验/创建分组（`ensure_group`），输入保留名（「全部」「默认」）或超 12 字分组名时返回失败，但书籍与目录已落库、书架已出现新书；Binder 未收到 `Added`，`detail_book_id` 为空，页面仍显示未加入/「请先加入书架」，违反失败不半写入与结果一致性。host-b 实测输入「全部」提示 `操作失败：invalid input: 「全部」「默认」为内置分组名，不能使用`，DB `books` 新增《苍穹剑录》、`chapters` 4 条、`book_groups`/`book_group_members` 为空，切回书架已出现该书（截图 08～10、`db-after-invalid-group`）；13 字分组错误（11）不建组但书已存在。
- **GAP-009（D/UI，P2，host-b 真实 UI 确认）**：`load_detail_key` 加载前写「正在加载详情…」，`apply_detail_state` 成功分支只写标题/简介/目录，不清除 `detail_message`，导致在线详情成功加载后底部一直残留「正在加载详情…」。
- **GAP-010（D/E，P2，host-b 真实 UI 确认）**：搜索页空关键词未校验：夹具路径点空搜索返回全部 3 本示例书（截图 06）；真实源路径返回错误条「全部源失败：VS04在线测试源：书源规则未匹配」（截图 26；底层「搜索词为空」被 `Rule` 固定文案遮蔽）；发现页空回车静默无提示（截图 04）。应在 Binder/Feature 统一 trim 校验并提示「请输入搜索关键词」，不发起搜索；另见 OBS-008。
- **GAP-011（D/E，P2，host-b 真实 UI 确认普通路径）**：搜索/详情/发现错误仍用 `ReadingError::user_message()` 或 `Display` 直出：host-b 实测「操作失败：invalid input: 「全部」「默认」为内置分组名，不能使用」（09）、「操作失败：invalid input: 分组名称不能超过 12 个字」（11）、发现坏源「加载分类失败：chapter content unavailable: 发现源适配器尚未接入」（21）；禁用源详情/空目录更新未能离线 UI 自然触发，静态核对 `book not found:`/`invalid input: 目录为空…`/`storage error:` 同类风险确认；`SourceFailed` 路径（截图 25 网络失败）已输出中文。与书架 Binder 已提供的 `clean_error_text` 及 GAP-006 安全文案口径不一致；技术细节应只写日志。
- **GAP-012（D，P2，host-b 真实 UI 确认；2026-12-27 用户确认移交 VS-16，不在 VS-04 本批修复）**：`ExploreFeature` 中失败源设置 `state.error` 后，切换到正常源且分类 Ready 时不清理该错误，`entries_error` 顶部仍显示旧错误（截图 21→22）；点选分类加载书单成功后才清除（23），窄屏表现为源卡片内通用失败文案（30）；应在切源/分类成功时按源清错或由 Binder 只投影当前源错误并统一宽窄屏表现。
- **OBS-005（E，P2，与 GAP-004 同批暂停）**：`XY-IMPL-004` 仍写旧 `apps/reader-slice`、旧 crate 路径与旧测试命令路径；按用户 2026-12-27 三项暂停决定不纳入当前范围。
- **OBS-006（非阻断）**：`ExploreUi.search-back-label` 仍在 `bindings/mod.rs` 投影但 `SearchPage.slint` 未消费（页面仅图标返回）；无用户可见断链，清理归卫生项。
- **OBS-008（非阻断/文案，归 GAP-010/011 修复范围）**：host-b 实测真实源全失败时，搜索页在错误横幅同时展示空结果占位「换个关键词再试试」+ 说明「搜索需要已启用的在线书源；当前示例书源仅用于本地阅读验证。」（截图 26），与实际失败态略矛盾；随搜索错误/空词处理一起优化。
- **OBS-007（非阻断，低风险）**：窄屏 `close_detail` 未递增 `detail_load`/`detail_catalog` 代次；旧任务完成后可能写入已隐藏详情投影并触发 `refresh_shelf_view`，当前不跨书污染，但建议修复时统一递增代次/清理 `detail_key`。
- **C 边界（不判缺口）**：真实在线发现源未接入（`XY-IMPL-021`）；无真实源时走夹具演示并界面说明（`XY-PLAN-008 §5.5`）；封面仅占位/简介纯文本（`XY-IMPL-004 §5`）；分组重命名/删除/拖拽归 VS-17。

## 6. 主机 B 复核清单（已完成，结果见 §7）

- 使用本地夹具（无需真实外网书源）：默认示例源/空库进入「发现/搜索」；导入一份本地 Legado 测试书源可用于空关键词真实源路径验证（或直接验证夹具空查询，二者至少覆盖后者）。
- 真实 UI 主链路：书架搜索入口 → 空搜索？ → 输入关键词搜索 → 结果列表 → 宽屏右栏/窄屏详情 → 详情加载成功后检查底部消息条（GAP-009）→ 输入分组「全部」点击加入书架，观察页面提示/书架是否已出现新书/DB `books`+`chapters`/`book_group_members`（GAP-008）→ 重新加入合法分组「玄幻」→ 书架分组 chip 过滤与搜索框筛选 → 更新目录 → 开始阅读 → 关闭重启保留。
- 真实 UI 异常路径：搜索无结果/空关键词（GAP-010）；详情加载失败（可用坏源/禁用源，观察文案是否带英文前缀 GAP-011，记录截图）；发现页先选非夹具坏源报错再选示例源，观察顶部旧错误是否残留（GAP-012/011）；窄屏 720×520 详情页与返回；发现→搜索→详情→返回路径与搜索列表/查询保留。
- 自动化：`cargo test --workspace --no-fail-fast --offline -j 1`（root 权限既有项按 `nobody` 复验登记）、`apps/reader-desktop cargo test --offline -j 1`、`cargo test -p xy-reader-app --test b_find_and_add_book --offline -j 1`、`python3 tools/ui_gate.py`/`engine_gate.py`、fmt；证据回传 `task/vs04-audit-b`，仅新增 `docs/test/evidence/ui-backend-audit-20261227/remote-vs04-*`。

## 7. 主机 B 真实 UI 与自动化复核结果（2026-12-27，`task/vs04-audit-b` @ `844fdca`）

- 报告：`docs/test/evidence/ui-backend-audit-20261227/remote-vs04-b.md`；日志 `remote-vs04-b-*.txt`；DB 快照 `remote-vs04-b-db-*.txt`；37 张真实截图 `remote-vs04-b-screenshots/`；本地 `.test` 夹具 2 份。仅新增 `remote-vs04-b*` 证据，未改业务代码/UI/schema/依赖。
- 自动化：桌面壳 **28 passed / 0 failed / 2 ignored**（exit 0）；根 workspace **410 passed / 1 failed / 0 ignored**（唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，同一二进制 `nobody` 复验 **7 passed / 0 failed**，有效 **411 passed / 0 failed**，不宣称 root 全绿）；`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0；根与桌面壳 fmt exit 0；`ui_gate` 741 0/0、`engine_gate` v1.6 members=15 11/11 壳 2 0/0；桌面 build exit 0；schema 仍 v11 无 `0012+`。
- 主链路真实 UI：发现搜索 `苍穹` → 搜索页 2 条 → 宽屏右栏详情/窄屏路由详情 → 合法分组「玄幻」加入（先因 GAP-008 半写入，返回已刷新目录并新建组）→ 更新目录「目录已更新，共 4 章」→ 开始阅读第 1 章 → 返回书架（全部2/默认1/玄幻1）→ 玄幻组内搜索空态/命中 → 完全退出重启后书架/分组/成员/阅读进度保持（截图 05/07/12～18/36，DB 最终 books 2、chapters 7、read_progress 1、schema 11）。
- 缺口确认：GAP-008 确认（截图 08～11、`db-after-invalid-group`）；GAP-009 确认（宽屏 07、窄屏 33）；GAP-010 确认（发现空回车 04、夹具空词 06 返回全部 3 条、真实源空词 26 显示「全部源失败：…：书源规则未匹配」）；GAP-011 确认普通可复现路径（09/11/21；`SourceFailed` 路径 25 为中文）；GAP-012 确认（21 坏源→22 切好源仍残留→23 点分类书单后清；窄屏 30 为卡片内通用文案）。
- 窄屏/返回：720×520 发现→搜索→结果→详情（返回标签「← 搜索」）→返回搜索（查询「苍穹」与 2 条结果保留）→返回发现（发现搜索保留），无崩溃/白屏/过期结果可见错乱（31～35）；OBS-006/OBS-007 静态维持。
- 新观察：OBS-008 真实源全失败与空结果占位并存；真实源 `Rule` 失败固定显示「书源规则未匹配」，GAP-010 修复必须由输入层校验而非依赖底层文案。
- 环境受限未执行：Android `aarch64-linux-android` check（离线缺 `android-activity v0.6.2`，exit 101）、fixture 200 源（缺 `corpus/private/unique.json`，exit 2）、托管 CI、真实外网书源；未冒充通过。
- 集成：主机 A 在独立干净集成工作树 `/home/user/Doubao/chats/38461405970773506-integrate-vs04-20261227` 复核 A/B 两分支差异仅文档/证据（`remote-vs04-b*` 56 文件，37 张 PNG 齐全，`git diff --check` 通过），`main` 未含业务代码改动；随后快进合入并推送 `main`。

## 8. 用户决定与修复方案落库（2026-12-27，仅规划）

- 用户决定：**GAP-012 归到 VS-16**，不纳入 VS-04 本批修复；要求整理 VS-04 其余问题（GAP-008 P1、GAP-009/010/011 P2 及随行的 OBS-008）的解决方案、主机分工、文档约束与可直接转发的提示词并写入文档、同步状态。
- 方案文档：`docs/plan/XY-PLAN-019_VS04找书加书架缺口GAP-008至011修复方案_v1.0.md`（状态：**已整理·待确认启动**，代码基线 `main 2c75a84`，仅规划，未改业务代码/UI/schema/依赖）。
  - GAP-008：`AddBookToShelf::execute_with_group` 在 `find_by_source_url`/任何写入前用 `validate_book_group_name` 归一化校验分组名，非法分组零写入；合法路径仍由单一 UseCase 组合写书+目录+分组；不扩展跨仓储端口/schema（存储故障跨仓储原子性列 §7 后续评估）。
  - GAP-009：详情 Ready 清空「正在加载详情…」，动作 Added/Updated/Error 消息不被误清；新增 `bindings/detail_message.rs` 纯状态助手便于单测，不改 `BookDetailPage.slint`。
  - GAP-010 + OBS-008：Binder 搜索入口统一 trim 判空（取消在途代次、清结果/详情、提示「请输入搜索关键词」、不发起搜索）；`SearchPage.slint`/`SearchUi` 增加搜索状态属性，错误态隐藏「换个关键词再试试」空占位并控制重试按钮；发现页新增 `ExploreUi.discover-search-error` 展示空搜索提示（不改 GAP-012 切源清错）。
  - GAP-011：新增 `crates/xy-reader-app/src/shared/error_text.rs::safe_error_text` 动作级安全中文映射（保留 `SourceFailure::user_message()` 与中文领域原因；`Storage`/未知错误固定中文兜底，英文前缀/SQL 细节只进 stderr 日志）；接入搜索/详情/发现 Feature 与 Binder（开始阅读失败、保存发现源、更新置顶状态）；不修改全局 `ReadingError::user_message()`。
  - 规范约束：`XY-ARCH-005/007/008/009/011`、`XY-SPEC-003 v1.5 §2.13`、`XY-ENG-001/002`、`XY-DESIGN-004/005/006`、`XY-PLAN-016`、最新整合原型；schema 保持 v11、不改依赖、`app.slint`≤760（当前 741）、新文件≤400 行、`explore.rs` 795 行与 `features/explore/feature.rs` 478 行棘轮不增长、不改 `BookDetailPage.slint`、不触碰 GAP-012/OBS-005/006/007/暂停项。
  - 主机分工（资源估算仅用于排期）：主机 A（2 vCPU/3.9 GiB 无 swap）实现 + 应用层/Binder 纯单测 + 轻量验证 + 文档/集成；主机 B（5 vCPU/8.2 GiB 无 swap）基于主机 A 分支建 `task/vs04-gap-fix-b`，仅证据提交，跑桌面壳构建/测试、根全量（root 既有权限 1 项 `nobody` 复验如实登记）、fmt/两门禁与 Xvfb 宽 1280×800/窄 720×520 真实 UI 复验、DB 快照与建议 20～25 张截图；证据目录 `docs/test/evidence/vs04-gap-fix-20261227/`；实施记录拟编号 `XY-IMPL-060`（实施完成后创建）。
  - 可直接转发提示词：见 `XY-PLAN-019 §8.1`（主机 A 启动）与 `§8.2`（主机 B 复核）。
- 当前状态：GAP-008/009/010/011 + OBS-008 **方案已整理·待确认启动**；GAP-012 **移交 VS-16**；OBS-005 随 GAP-004 暂停；OBS-006/OBS-007 默认不纳入。本轮仅文档更新，未改业务代码/UI/schema/依赖；VS-04 暂不判 A。

## 9. 修复实施、主机 B 复核与 N1～N3 方案（2026-12-27）

- **主机 A 实施（`task/vs04-gap-fix-a @ b269e10`）**：按 `XY-PLAN-019` 完成 GAP-008～011 + OBS-008 实现（`add_book_to_shelf` 写前分组名校验、`safe_error_text` 安全中文、`detail_message` 纯助手、`search`/`explore` 空词与状态投影、`SearchPage`/`DiscoverPanels` UI 状态调整），并提交主机 A 轻量验证：`vs04_gap_fixes` 3/0、`xy-reader-app --lib` 30/0、`b_find_and_add_book`/`u_p3_real_source_host`/`o_explore` 1/0、6/0、2/0、fmt/两门禁 0/0、桌面 `cargo check --tests` exit 0；证据 `docs/test/evidence/vs04-gap-fix-20261227/host-a/host-a-validation.md` 与 `host-a-*` 日志。
- **主机 B 复核（`task/vs04-gap-fix-b @ bf26521`，仅新增 `remote-b*` 60 个证据文件）**：确认 GAP-008/009/010/011 + OBS-008 行为修复均真实生效；自动化全绿：桌面壳 **34 passed / 0 failed / 2 ignored**、根 workspace **412 passed / 1 failed / 0 ignored**（既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，同一二进制 `nobody` 复验 **7 passed / 0 failed**，有效合计 **413 passed / 0 failed**，不宣称 root 全绿）、app lib 30/0、`xy-doctor` 7/0、目标/回归测试 3/0、1/0、6/0、2/0，根/桌面 fmt 0、`ui_gate` 0/0、`engine_gate` v1.6 0/0；真实 UI 37 张截图覆盖主链路、窄屏/宽屏、重启、真实源错误、空词提示与 DB 快照（报告 `remote-b.md`）。
- **主机 B 新发现 N1～N3（均未改变 GAP-008～011 修复结论）**：
  - **N1（P2，搜索错误态 UI 布局回归）**：`SearchPage.slint` 错误态隐藏空结果 `PaperPanel` 后失去 `vertical-stretch`，错误横幅与「重试」被推到底部（宽 1280×800 y≈635 截图 28；窄 720×520 y≈483 截图 38）；修复为错误态补透明 `vertical-stretch: 1` 占位，保持空占位/示例源说明隐藏。
  - **N3（P3，空白关键词输入框未归一化为空串）**：输入纯空格回车提示「请输入搜索关键词」且不搜索，但输入框保留空格（截图 25）；根因 `bindings/search.rs` 空词分支未 `set_search_query("")`；修复为补清空输入框，保持代次/旧结果/旧详情清理与提示。
  - **N2（P3，宽屏发现页空源态提示后分组 chips 下坠）**：宽屏发现空源态空回车显示提示后，chips 从顶部被推到中部（截图 03，约 150px 空白），无提示空态（截图 02）与有源提示态（截图 40）/窄屏有源态（截图 32）正常；根因 `DiscoverSourcesPanel` 空源态无 `vertical-stretch` 子项，新增提示后 `FlexboxLayout` 参与剩余高度分配；修复为提示与 chips 显式 `vertical-stretch: 0` 并增加空源态透明弹性占位。
- **用户决定与方案落库**：用户 2026-12-27 确认 **N1、N3、N2 一起修**；已新增 `docs/plan/XY-PLAN-020_VS04复核问题N1至N3修复方案_v1.0.md`（状态：已确认启动·主机 A 实施中），包含问题事实/根因/修复设计、规范与最新整合原型约束、文件/行数边界、主机 A/B 分工与资源估算、验收最小集、文档同步清单、可直接转发的主机 A/B 提示词（§8）；`GAP-012` 仍移交 VS-16，`OBS-003/OBS-004②/GAP-004` 暂停，`OBS-005/006/007` 不改。
- **当前状态**：GAP-008～011 + OBS-008 实现经主机 B 复核生效；N1/N3/N2 修复中，主机 B 复核待执行；`XY-IMPL-060` 待整合阶段回填；VS-04 暂不判 A。

## 10. 最终复核关闭与 VS-04 判定 A（2026-12-27）

- **主机 A N1～N3 修复（`task/vs04-gap-fix-a @ 94c810f`）**：`SearchPage.slint` 错误态透明弹性占位（N1）、`bindings/search.rs` 空词分支清空输入框（N3）、`DiscoverPanels.slint` 提示/chips 非拉伸 + 空源态透明占位（N2）；主机 A 轻量验证 `vs04_gap_fixes` 3/0、app lib 30/0、回归 1/0、6/0、2/0、fmt/两门禁 0/0、桌面 `cargo check --tests` exit 0；证据 `host-a/host-a-validation.md §5` 与 `host-a/n1n3n2-*` 日志。
- **主机 B 二轮复核（`task/vs04-gap-fix-b-r2 @ bfcecfd`，基于 `94c810f`，仅新增 39 个 `remote-b-n1n3n2*` 文件/22 张截图）**：报告 `remote-b-n1n3n2.md` 结论 **N1、N2、N3 修复均通过、GAP-008～011 + OBS-008 快速回归通过**；自动化桌面壳 **34 passed / 0 failed / 2 ignored**、根 workspace **418 passed / 1 failed**（既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，同一二进制 `nobody` 7/0，有效 **419/0**，不宣称 root 全绿）、`vs04_gap_fixes` **3/0**、app lib **30/0**、根/桌面 fmt 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；真实 UI 宽 1280×800 / 窄 720×520 截图 56（N1 宽全失败）、54（N1 窄）、12/17（partial）、26（正常空结果）、20/27/55（N3 清空）、21/22（N3 trim）、03（N2 宽空源提示）、02/05/10/11（N2 回归）、18/26/30（GAP-009）、43（GAP-008/011）与 GAP 回归前后 DB 一致。
- **集成与判定**：独立干净集成工作树 `/home/user/Doubao/chats/38461405970773506-integrate-vs04-20261227` 快进 A 分支后合并 B 两轮证据（`b4d840a`、`f6de6f0`），业务代码无冲突；`git diff --check`、根/桌面壳 fmt、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0 通过（`host-a/integration-checks.txt`）；新增 `XY-IMPL-060` 并同步文档；**GAP-008/009/010/011 + OBS-008 + N1/N2/N3 全部关闭，VS-04 判定为 A**；GAP-012 移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入。
- **受限项**：Android NDK、fixture 200 源私有语料、托管 CI、真实外网书源、离线不可自然触发的详情失败重试 UI 均如实登记于 `XY-IMPL-060 §4` 与 `remote-b-n1n3n2.md §4`。
