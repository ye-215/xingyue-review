# 23 阶段 3 补充：UI 改造增量全量逐项链路矩阵（Phase 0–7 + UI 专项项）

- 审计基线：`task/stage3-audit-a @ 0dfcfa9`
- 审计分支/工作树：`task/stage3-audit-a` / `/home/user/Doubao/chats/38461405970773506-vs21-audit-a-20261228`
- 审计方式：主机 A 只读静态核对（复用阶段 2 各切片初检/复核与 `22_stage3_audit.md`，不重复改业务代码/UI/schema/依赖）；只新增/同步审计文档与证据
- 依据：`XY-PLAN-016`（Phase 0–7 与 §12 原型区块对照清单）、`XY-PLAN-017`（阶段 3 要求：对 `XY-PLAN-016 Phase 0–7` 与 `XY-IMPL-044/050/051/053` 新增/变更的每个 UI callback、属性、Route、Overlay 建立逐项链路；无切片归属的登记「UI 专项项」）、`XY-IMPL-040`～`053`、`XY-IMPL-059`、`XY-IMPL-060`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003 v1.5`、`XY-SPEC-004`、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- 证据：`host-a/stage3_ui_increment_checks.txt`、`host-a/stage3_callback_wiring.txt`、`host-a/stage3_format_and_gates.txt`、`host-a/stage3_static_checks.txt`；阶段 2 各 `01～21_*_audit.md`、`remote-vs06-b*` 等
- 编号：本补充未新增缺口/观察编号；后续主机 B 阶段 3 或切片复核新问题仍自 **GAP-085 / OBS-052** 起（GAP-083～084/OBS-049～051 已在 `22_stage3_audit.md` 登记）。

## 1. 结论摘要

- **Phase 0–7 的 UI 改造增量已全部纳入矩阵**：Phase 0 基线/对照清单属文档与夹具（无运行时增量）；Phase 1～5 已有对应 VS 切片覆盖（首页/根壳账户菜单、书架、发现、订阅、书源管理、规则、导入、设置维护、书签、词典等），本轮补充跨切片归属与逐项对照；Phase 6A/6B/7 由 `22_stage3_audit.md` 专项初检覆盖。
- **全量结构静态通过**：18 个 Route（code 0～17）在 `navigation.rs` 与 `app.slint` 一一挂载；14 个 `Overlay` 枚举完整，priority 与 `XY-DESIGN-006 §4.7` 一致；`app.slint=742`（≤760）；`ui_gate` `errors=0 warnings=0`、`engine_gate` v1.6 `0/0`；页面目录直读 `*Ui` global 为 0（路由装配层仅 `routes/*`/`app.slint` 使用）；schema v11 无 `0012+`。
- **Phase 0–5 中未归属单切片的 UI 增量登记 4 个 UI 专项项**：`UI-P1-01` 根壳 4/5 项导航、账户菜单 9 项、共享控件/token；`UI-P4-01` 订阅资源详情/内容舞台 Route 16/17 与跨宽窄屏返回栈；`UI-P6-01` 阅读页回归类浮层/抽屉/菜单（目录书签、三点菜单、换源、字体详情、词典）；`UI-P7-01` Phase 7 全量回归未逐项重放清单与跨切片证据归属。均无新 D 级缺口，交主机 B 阶段 3 真实 UI 复核补齐证据（不是新增切片）。
- **未发现新增 GAP**：阶段 3 已登记 GAP-083/084、OBS-049～051 保持；阶段 2 各切片 GAP-012～082 保持原归属；OBS-003/OBS-004②/GAP-004 暂停不变。
- **不另起 VS 切片**：UI 改造增量按 Phase/UI 专项项在阶段 3 内收口；若 host-b 复核发现无后端归属的新问题，按新编号登记并在修复批次确认后处理。

## 2. Phase 0–7 逐项增量链路表

| 阶段 | UI 增量与实现记录 | 主要 UI 文件/组件 | 对应 VS 切片/专项项与状态 | 后端/投影与结论 |
|---|---|---|---|---|
| Phase 0 | 基线冻结、原型区块对照清单、验收夹具（`XY-PLAN-016`；`XY-IMPL-045` 记录） | 无生产 UI 增量；证据 `docs/test/evidence/ui-redesign-20261226/phase0_baseline.md` | 专项项/文档基线（`UI-P7-01` 归口） | 仅文档/夹具；`XY-PLAN-016 §12` 对照清单已建；不判缺口 |
| Phase 1 | 根壳/侧栏 Rail/顶栏/账户菜单 9 项、共享控件/纸墨 token、首页回归校准（`XY-IMPL-045/042`） | `ui/app.slint`、`ui/theme.slint`、`components/AppNavigation/AppTopBar/PaperControls`（以实际文件为准）、`pages/HomePage.slint` | 首页 → **VS-07（含 VS-14/VS-20，待 host-b 复核，GAP-018～021/OBS-015～018）**；账户菜单/维护入口 → **VS-06 主机 B 复核已归档**（GAP-016/017/080～082）；跨切片壳层 → **UI-P1-01** | 账户菜单 9 项静态：书源管理→`SearchUi.open-sources()`（VS-03 已判 A）、规则→`RuleUi.open-rules(0)`、字典规则→`RuleUi.open-rules(2)`（VS-09/11/21 覆盖）、其余 6 项→`MaintenanceUi.open-maintenance()`（VS-06 已验）；`ui_gate` 0/0；剩余 host-b 阶段 3 补验 9 项点击路由与 3 尺寸导航（UI-P1-01） |
| Phase 2 | 书架卡片/背景层次、3:4 封面、auto-fill 4/5/6 列、分组页签（`XY-IMPL-046`） | `ui/pages/BookshelfPage.slint`、`components/ShelfBookCard.slint`、`theme.slint` | **VS-12/VS-17**（初检完成待 host-b；GAP-040～045、063～067）且叠加 **VS-19** 书架密度（GAP-074） | 卡片/层次/操作入口与后端真实（见 VS-12/17/19）；紧凑密度无视觉变化 GAP-074 已登记；不重复编号 |
| Phase 3 | 发现双栏定稿、分类胶囊/书单列表/网格/加载更多、窄屏独立书单（`XY-IMPL-047`） | `ui/pages/DiscoverPage.slint`、`ExploreBooksPage.slint`、`components/DiscoverPanels.slint`、`routes/DiscoverRoute.slint`、`components/ContentCards.slint` | **VS-16**（初检完成待 host-b；GAP-012 移交项确认仍存在 + GAP-057～062、OBS-034～036） | `DiscoverRoute` 为装配层绑定 `ExploreUi`，页面纯视图化（`XY-IMPL-041`）；宽屏选分类不推路由、窄屏保留 route14；缺口已在 VS-16 登记 |
| Phase 4 | 订阅双栏/动态分类/资源列表网格/资源详情 Route16/内容舞台 Route17/五类资源舞台/添加订阅弹窗（`XY-IMPL-048`） | `ui/routes/{SubscriptionWorkspace,SubscriptionRoutes}.slint`、`pages/Subscription*.slint`、`components/SubscriptionPanels/SubscriptionAddDialog`、`routing 5/6/7/16/17` | **VS-05**（主机 A 初检 + 主机 B 复核已归档 `main d378c6a`；GAP-013/014/015 + OBS-009～011）；跨界路由/舞台 → **UI-P4-01** | `Route::SubscriptionResource(16,S7a)`/`SubscriptionStage(17,S7b)` 已登记 `XY-ARCH-008 §11.1`/`XY-SPEC-003 v1.5`；跨源未读总数/媒体无真实播放为 C 边界；OBS-010 Alt+Right 丢失 article_id 已登记；无新缺口 |
| Phase 5 | 书源管理双栏/配置校验五胶囊/导入弹窗/单列详情模态（`XY-IMPL-049`；`XY-IMPL-059` 关闭 GAP-005～007） | `ui/pages/SourcePage.slint`、`components/SourcePanels.slint`、`routes/SourceRoute.slint`、`routing 4` | **VS-03 已判 A**（GAP-005～007 关闭；OBS-005～007 不纳入）；Source 路由跨切片 → 纳入 `UI-P1-01` 复核范围但无新缺口 | `Source`(4) 既有 Route、无新 Route/Overlay/global（`XY-ARCH-008` Phase 5 注记）；配置校验仅本地推导；导入仅 JSON 文本为 C 边界；未发现新问题 |
| Phase 6A | 阅读设置首页+五子页、排版三滑杆/对齐/边距、字体四来源/详情、简繁、翻页/滚动（`XY-IMPL-050`；`XY-IMPL-053`） | `components/ReaderSettingsSheet.slint`、`ReaderLayoutSettings.slint`、`ReaderFontSettings.slint`、`ReaderScriptSettings.slint`、`ReaderPage.slint` | **22_stage3_audit.md**（初检完成，待 host-b；GAP-083/084、OBS-049～051）；字体/设置回归项 → `UI-P6-01` | 上下滚动真实接线；对齐/页边距/自动翻页为界面预览并诚实标注；`XY-IMPL-050` 旧弱化记录列 OBS-050；无新缺口 |
| Phase 6B | 阅读搜索/离线缓存/阅读日志三浮层（`XY-IMPL-051`） | `components/ReaderSearchSheet.slint`、`ReaderCacheSheet.slint`、`ReaderLogSheet.slint`、`routes/reader.rs` 绑定、`Overlay::ReaderSearch/Log/Cache` | **22_stage3_audit.md**（初检完成待 host-b：GAP-083/084、OBS-049～051）；不重复 VS-18 GAP-068/069/071 | 搜索仅当前章/最多 6 条；缓存只读汇总；日志会话 30 条不落库；三浮层 priority=1、`TouchArea` 面板拦截；缺口见 22 |
| Phase 7 | 全量三尺寸回归、证据归档、文档收口（`XY-IMPL-052`；前序 125 张 + Phase7 33 张） | `docs/test/evidence/ui-redesign-20261226/phase7-regression/`、`phase{1..6}*` 归档 | **UI-P7-01**：`XY-IMPL-052 §5` 明示未逐项重放订阅四类舞台/书源导入/账户菜单其他子页/词典六态；由阶段 2 各片 host-b 复核 + 阶段 3 host-b 复核补齐 | 无新增生产问题；属证据完整性/回归覆盖项（C/E 边界），阶段 3 host-b 复核按 §4 清单补证；不伪造已通过项 |

## 3. 原型区块 / 回归项映射（对应 `XY-PLAN-016 §12.2`）

| 原型区块/回归项 | 主要 UI 文件/入口 | 归属切片/专项项 | 已登记缺口/边界 | 结论 |
|---|---|---|---|---|
| 根壳/导航/顶栏/账户菜单 9 项 | `app.slint`、`AppNavigation.slint`、账户菜单块 | `UI-P1-01` + VS-06（后6项）/VS-03/09/21（前3项） | 无新缺口；VS-06 B 只计维护相关 6 项，前3项由各页面切片覆盖 | 静态通过；阶段 3 host-b 补 9 项逐点击/3尺寸截图 |
| 共享控件/纸墨 token | `theme.slint`、`PaperControls` 及页面 `Theme.*` | `UI-P1-01` | `ui_gate` 0/0；无硬编码色/字号 | 通过 |
| 首页 | `HomePage.slint` | VS-07（含 VS-14/VS-20） | GAP-018～021、OBS-015～018 | 待 host-b VS-07 复核 |
| 书架 | `BookshelfPage.slint`、`ShelfBookCard` | VS-12/VS-17/VS-19 | GAP-040～045、063～067、074、OBS-029/030/037～039/043/044 | 待 host-b 复核 |
| 发现 | `DiscoverPage`/`ExploreBooksPage`/`DiscoverPanels`/`DiscoverRoute` | VS-16 | GAP-012、057～062、OBS-034～036 | 待 host-b 复核 |
| 订阅（含资源详情/五类舞台） | 路由 5/6/7/16/17、`Subscription*` | VS-05 + `UI-P4-01` | GAP-013～015、OBS-009～011；跨源未读/媒体占位为 C | VS-05 host-b 已归档；阶段 3 host-b 补三尺寸/115% 可视复核 |
| 书源管理 | `SourcePage`/`SourcePanels`/`SourceRoute` | VS-03 判 A + `UI-P1-01` 账户入口 | GAP-005～007 已关闭；OBS-005～007 不纳入 | 通过（旧证据有效） |
| 阅读设置（含字体详情） | `ReaderSettingsSheet`/子页 | 阶段 3 `22` + `UI-P6-01` | GAP-083/084、OBS-049～051；对齐/边距/自动翻页为 C | 初检完成待 host-b 阶段 3 |
| 阅读搜索/缓存/日志 | 三浮层组件 | 阶段 3 `22` | GAP-083/084、OBS-049～051；缓存 VS-18 GAP-068/069/071 保留 | 初检完成待 host-b 阶段 3 |
| 目录/书签抽屉、三点菜单、换源弹层 | `ReaderPage`/`ReaderSource*`/`BookSwitch*` | VS-08/VS-11/VS-21 + `UI-P6-01` | 书签 GAP-022～024/OBS-019～020；换源 GAP-035～039/OBS-027～028；词典 GAP-077～079/OBS-045～048；书签抽屉/三点菜单为回归项 | 待对应 host-b 复核；无新缺口 |
| 全量三尺寸回归（Phase 7 未逐项重放） | `phase1-shell`～`phase7-regression` | `UI-P7-01` | `XY-IMPL-052 §5` 已登记未重放项；不伪造通过 | 阶段 3 host-b 按 §4 补证 |

## 4. UI 专项项登记（无单切片归属/跨切片需专项收口）

| 编号 | 范围 | 为何归专项项 | 当前证据/结论 | 待 host-b 阶段 3 最小复核 |
|---|---|---|---|---|
| **UI-P1-01** | Phase 1 根壳：桌面 4 项/窄屏 5 项导航、顶栏头像账户菜单 9 项（书源/规则/字典规则→各自页面；设置/备份/外观/缓存/诊断/应用信息→维护页）、共享控件/token、`app.slint` 行数门禁 | 账户菜单与根壳跨多个切片页面，单切片只验证各自入口/页面；VS-06 只计维护相关 6 项 | 静态：9 项回调均非 no-op（`SearchUi.open-sources/RuleUi.open-rules/MaintenanceUi.open-maintenance`）；`ui_gate` 742 0/0；VS-06 B 确认 6 项到维护页；`app.slint=742≤760` | 1280×800/960×700/720×520 打开账户菜单截图；逐项点 9 项确认落点与返回；导航项 4/5 项宽度/选中/无裁切；不要求修代码，仅回传是否通过/新问题 |
| **UI-P4-01** | Phase 4 订阅资源详情 Route16/内容舞台 Route17、宽屏/窄屏 push/back 栈与重启恢复 | 属订阅 UI 完整流程，跨路由/窄屏独立页，VS-05 初检已有静态与 B 复核归档；需阶段 3 统一确认三尺寸/115% 与返回栈 | `XY-ARCH-008`/`XY-SPEC-003 v1.5 §2.13` 已登记；VS-05 host-b 已归档 `main d378c6a`；GAP-013～015/OBS-009～011 已登记；OBS-010 Alt+Right 为已登记边界 | 宽/窄屏逐级进入详情→舞台→返回两次保留筛选/视图；Alt+Left/重启恢复；与原型核对资源详情/舞台布局与媒体占位文案；如有新问题按 GAP-085/OBS-052 起登记 |
| **UI-P6-01** | 阅读页回归类浮层/抽屉/菜单：目录/书签抽屉、三点菜单 6 项、换源主弹层/菜单/选项/分组、字体详情、词典选区浮层 | 跨 Phase 0/6A/6B 与 VS-08/11/21，单切片证据分散；复放 `XY-IMPL-052 §5` 未重放项 | 各自切片已有静态/初检与分项证据；`Overlay` priority 与面板拦截静态一致；VS-06/21 等 B 复核部分归档 | 在阶段 3 复核中至少各走一次主路径与 Esc/遮罩（目录/书签、三点菜单、换源单源空态、字体详情、词典六态），确认无新问题；旧缺口编号不重复 |
| **UI-P7-01** | Phase 7 全量回归未逐项重放清单（订阅四类舞台/书源导入/账户菜单其他子页/词典六态）与三尺寸/115% 证据覆盖 | 属跨切片证据归属与回归覆盖，不是单一实现 bug；`XY-IMPL-052 §5` 明示为边界 | `phase1-shell`～`phase7-regression` 归档 125+33 张；阶段 2/3 各 host-b 按切片复核补证；当前无新增代码缺口 | 阶段 3 host-b 优先复核 §4 UI-P1-01/UI-P4-01/UI-P6-01，并汇总已由 VS-05/06/21 等覆盖项；未执行项如实登记，不伪造通过 |

## 5. Route / Overlay / 边界与硬约束核对

- **Route**：`navigation.rs` 枚举 0～17（含 `SubscriptionResource 16/S7a`、`SubscriptionStage 17/S7b`）；`app.slint` 逐 route 挂载 Bookshelf(0)、Reader(1)、Search(2)、BookDetail(3)、SourceRoute(4)、SubscriptionWorkspace(5)、SubscriptionListRoute(6 窄屏)、SubscriptionReaderPage(7 窄屏历史恢复)、Home(8)、Bookmarks(9)、Rule(10)、Maintenance(11)、Import(12)、DiscoverRoute(13/14)、BookGroups(15)、SubscriptionResourceRoute(16)、SubscriptionStageRoute(17)；无未挂载 Route/新增未登记 Route。
- **Route/Overlay 登记**：`XY-ARCH-008 §11.1` 与 `XY-SPEC-003 v1.5` 已登记 Phase 4 新 Route 16/17、Phase 5 无新 Route/Overlay、Phase 6A 设置子页无新 Overlay（复用 `ReaderSettings/ReaderMargin/ReaderFont` 语义）、Phase 6B 新增 `Overlay::ReaderSearch`（priority 1）与 `ReaderCache/ReaderLog` 语义；静态 priority：`Confirm=0`、`ReaderCache/Log/Search=1`、`BookSwitchTopMenu=2/Options=3/Groups=4/Main=5`、`ReaderSettings/Margin/Font=6`、`ReaderDictionary=7`、`ReaderMoreMenu=8`、`ReaderToc=9`。
- **页面数据边界**：`ui/pages/` 下对所有 `*Ui` global 直读计数 0；装配层 `routes/*` 与 `app.slint` 持有 global 注入；`DiscoverRoute` 直读 `ExploreUi` 属 `XY-IMPL-041` 已登记路由装配层边界；`ReaderPage` 77 个业务根回调全部在 `app.slint` 映射（`clicked` 为内部事件）；无新的页面直读 Feature/Host。
- **token/门禁**：`ui_gate` `app.slint=742`、`errors=0 warnings=0`；除 `theme.slint` 外无硬编码颜色/字号；`engine_gate` v1.6 `0/0`；schema 仍 v11（0001～0011）；`app.slint` ≤760。
- **共享 UI 组件/文档**：`XY-PLAN-016` 的 Phase 0–7 完成声明与阶段 2 切片审计已对齐；已知口径差（OBS-050 原型旧日志 80/20 vs 规范 30、`XY-IMPL-050` 旧滚动弱化记录）已登记，不阻塞本矩阵。
- **边界**：本次为静态矩阵，不替代 host-b 真实 UI；主机 A 未跑桌面壳构建/真实 UI/全量/Android/Windows/CI；未改业务代码/UI/schema/依赖、未推 `main`。

## 6. 主机分工与提示词更新

- **主机 A**：完成 Phase 0–7 矩阵、UI 专项项 `UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01` 登记、文档同步与提交推送；不执行真实 UI/桌面壳全量/长章压测；等待 host-b 复核与用户确认修复批次。
- **主机 B**：待当前 VS-07～VS-21 复核队列完成后，执行阶段 3 复核 `task/stage3-audit-b`（基于最新 `origin/task/stage3-audit-a`），在原 `22_stage3_audit.md §7` 提示词基础上**追加本矩阵 §4 的 UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01 复核清单**；新问题仍自 **GAP-085 / OBS-052** 起。若此前已收到旧阶段 3 提示词，以本 §6 和 `22_stage3_audit.md §7` 的更新版为准；不提前修改代码/UI/schema/依赖、不推 `main`。
- **用户确认事项**：本矩阵无新增修复项；GAP-083/084 修复批次优先级、OBS-050 文档/原型口径同步、阶段 3 host-b 复核时机（可安排在 VS-21 后，或插入 VS-07～VS-21 队列中的空闲窗口）待确认。
## 7. 单轨轻量复核（2026-12-28，`task/stage3-audit-a @ 3ee8ac9`）

- 按 `XY-PLAN-017 §6` 单轨策略，当前 4 GiB 主机在最新审计链复核阶段 3 源码/门禁/轻量测试，未改业务代码/UI/schema/依赖：`app lib` 30/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`q_cache_maintenance` 3/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11。
- Phase 0–7 静态映射与 4 个 UI 专项项（`UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01`）结论维持，无新增 GAP/OBS；真实 UI 逐项点击/三尺寸/115%/DB 快照列入待大内存集中补证；GAP-083/084 与 OBS-049～051 见 `22_stage3_audit.md §10`。
