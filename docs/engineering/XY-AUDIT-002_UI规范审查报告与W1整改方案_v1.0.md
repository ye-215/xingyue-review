# XY-AUDIT-002：UI 规范审查报告与 W1 整改方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | `XY-AUDIT-002` · v1.0 |
| 日期 / 状态 | 2026-12-25 · **W1-R 整改已实施；`R2-02` 与订阅源卡片网格已由 VS-17 收口**（`XY-IMPL-020 §12`、`XY-IMPL-022 v1.0`） |
| 审查对象 | `apps/reader-slice`（Slint 壳、Binder、Shell、路由/布局）与现行 UI / 架构文档 |
| 审查依据 | `XY-ARCH-008 v1.0`、`XY-ARCH-007 v1.2`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0`、`XY-DESIGN-004 v1.2`、`XY-ENG-001 v1.0`、`XY-ENG-002 v1.0`、`XY-PLAN-006 v1.1`、`XY-IMPL-020 v1.0`；`XY-DESIGN-003 v0.4` 仅作页面编号参考 |
| 审查结论 | **不满足直接进入 VS-16 的条件**；先完成 `W1-R` 整改。W1 的「已完成」改为「基础能力已落地，审查发现 P0 阻断项，待整改」 |

---

## 1. 结论摘要

本次审查覆盖最新 UI 架构、桌面自适应、纸墨阅读、目录组织、命名与计划文档，并静态核对 `apps/reader-slice` 全部页面、Binder、Shell 与测试。

- **高优先级（P0）7 项**：跨断点状态丢失/空白页、订阅主页 Medium 不是单栏、书签页不可达与维护入口占位、阅读页浮层快捷键/返回语义与状态残留、未保存与危险操作确认缺失、离开阅读页未收尾会话、W1 快捷键与重启路由恢复缺失。
- **架构与规范（P1）6 项**：路由/页面 ID 映射错误且无登记附表、`app.slint` 根壳过重、统一浮层栈未接通、UI 直连 Platform/`xy-text`、Binder 校验与吞错、自动化测试与门禁不足。
- **设计规范偏差（P2）4 项**：可访问性与焦点态系统性缺失、纸墨阅读页顶栏/菜单/抽屉/设置空转、`ImportPage` 最小窗溢出、书架菜单/订阅网格/详情错误态等细节。
- **文档口径（D）3 项**：测试数量口径不一致、索引中 `XY-DESIGN-006` 状态过时、计划与实现记录对 W1 的完成口径偏宽。

**处理原则**：在进入 VS-16 之前插入 `W1-R` 整改批次；不新增业务切片、不改动旧 `apps/android`；后端未提供能力继续按 `XY-DESIGN-006 §7` 登记为缺口，不伪造成功。

---

## 2. 审查范围与基线证据

| 项目 | 结果 |
|---|---|
| 代码 | `apps/reader-slice/ui/app.slint` 745 行、133 个根属性、103 个根回调、31 处路由判断；页面 13 个；Binder 已拆分 |
| 自动化 | `apps/reader-slice` 4 个单测通过；新基线 `xy-reader-*` 5 个 crate **67 项通过**；根 workspace **205 项通过**（含旧 `xy-*` crate 与 spikes，范围不同） |
| 构建 | `cargo fmt --check` 两个 workspace 通过；`apps/reader-slice cargo check` 通过；`cargo test` 通过 |
| 界面实测基线 | 沿用 `XY-IMPL-020 §11` 的 Xvfb 实测记录（720×520、1280×800、1920×1061 等）；本次审查未重新运行界面自动化，新增结论来自代码路径核对 |
| 说明 | 本次只写审查与方案文档，不改业务代码、不改路由与 UI |

---

## 3. 问题清单（完整审查结果）

### 3.1 P0：功能与验收阻断

| ID | 问题与证据 | 违反依据 | 根因 |
|---|---|---|---|
| `W1-P0-01` | **跨断点状态未归一化**：路由 6/7 在窄窗打开后把窗口拉宽到 ≥840 时，`app.slint:558/568` 只在 `layout-class < 2` 渲染，宽屏又只渲染路由 5 → **页面空白**；宽屏路由 5 打开文章/阅读后缩窄仍停在路由 5，只显示订阅源；搜索双栏选中详情后缩窄，右栏消失；窄屏详情拉宽不并入搜索双栏 | `XY-DESIGN-005 §2.3`、§5.1 | Shell 观察器只更新 `layout-class` 与阅读视口，没有断点切换时的路由/选择状态归一化；Binder 只在打开/点击时按 `layout_class` 分支 |
| `W1-P0-02` | **订阅主页在 Medium 不是单栏**：路由 5 始终渲染 `HorizontalLayout`，左栏固定 260/280px，右侧 `EmptyPane`；720×520 下为 280px 窄栏 + 440px 空白 | `XY-DESIGN-005 §2.1` 订阅：Compact/Medium 单栏 | 路由 5 的模板没有按 `layout_class` 分支；只做了宽屏三栏分配 |
| `W1-P0-03` | **书签页 UI 不可达；维护入口仍是旧占位**：`open-bookmarks` 已注册但无 `.slint` 调用；维护页“书签/替换净化/TXT 目录/词典”按钮只调用 `host.maintenance_mut().open_entry()` 并显示“入口已保留、后续 P1 落地”提示，不跳 `BookmarksPage` / `RulePage`；`阅读记录` 也不跳转 | `XY-DESIGN-004 §4`、`P5/E2` 主路径；已有页面应可进入 | R-2e 页面已迁移，但维护入口仍保留旧 Feature 的占位语义，未在 Binder 建立入口到路由的映射 |
| `W1-P0-04` | **阅读页浮层键盘/返回语义不完整**：`PageDown/PageUp/Space` 只判断 `current-route == 1`，换源等主弹层打开时仍翻页；`Alt+Left` 经 `navigate_back()` 路由 1 直接 `back_to_shelf()`，绕过浮层层级；退出后根属性 `book-switch-open` 不复位，下次打开书直接弹换源；无「再按一次返回书架」确认 | `XY-DESIGN-006 §4.7`、`XY-ARCH-008 §4.3`、`XY-DESIGN-003 §2.4`（目标返回规则） | Shell 路由返回与阅读页局部布尔浮层各管一套；`shell/overlay.rs` 只接了 `BookSwitch`，没有统一浮层 SSOT |
| `W1-P0-05` | **未保存保护与删除确认不一致**：规则编辑切换分类/卡片、Esc、顶部“← 书架”直接丢弃编辑内容，未弹「放弃修改？」；书源编辑同样无未保存保护（同类风险，规范未单列条款）；规则删除与独立书签页删除无确认。注意：`XY-DESIGN-006 §2.2` 规定阅读抽屉书签删除为“直接移除”，**不应**对抽屉删除套确认 | `XY-DESIGN-005 §2.2`（规则编辑未保存返回弹「放弃修改？」）；`XY-SPEC-004 M12` 删除确认；书源编辑按同交互一致性纳入整改 | 表单没有基线/脏标记，取消/返回/切换没有统一确认流程；删除直接调用 Feature；未区分“抽屉书签直接移除”的规范例外 |
| `W1-P0-06` | **从阅读页跳走未收尾阅读会话**：`Ctrl+,` 打开维护、阅读页菜单“书源管理”直接重置路由，未保存进度/调用 `on_app_background` 或 `finish_session`；同一本书再次打开时 `begin_session` 因 `book_id` 相同复用旧开始时间，把停在维护页/书源页的时间计入阅读统计 | `XY-DESIGN-005 §3.3` 关闭/失焦语义；`XY-ARCH-005 §1` 主路径 C（阅读续读） | 路由跳转助手只负责路由栈清理，没有“离开阅读页统一收尾”封装 |
| `W1-P0-07` | **W1 桌面快捷键/生命周期缺项**：缺 `Backspace` 返回（非输入态）与 `Alt+Right` 前进；重启只保存窗口尺寸/最大化，不恢复上次路由与阅读锚点；`Ctrl+,` 直接打开维护而非设置/我的→设置；书架 `Ctrl+F` 跳全局搜索而非聚焦书架已有筛选框；上述替代均未登记映射 | `XY-DESIGN-005 §3.2/§3.3`、§5.2 验收清单 | 快捷键仅覆盖部分表项；`WindowMemory` 只保存几何；路由历史只有 `back` 没有 forward 栈，也没有导航状态持久化 |

### 3.2 P1：架构与规范

| ID | 问题与证据 | 违反依据 | 根因 |
|---|---|---|---|
| `W1-P1-01` | **Route / 页面 ID 映射错误且未登记**：`Bookmarks -> "S2"`（S2 是分类书单）、`Import -> "S13"`（S13 是词典规则）、`Rules -> "S11/S12/S13/S18"`（当前无 S18 标签规则 UI）、`Source -> "S5"`（未登记合并的 S6）、`Maintenance -> "E2"`（不是页面地图 ID）；`S13` 被两个 Route 重复使用；顶层导航用“搜索 / 维护”替代“发现 / 我的”未登记；`active-destination` 漏路由 4（书源页高亮 `-1`），从首页进详情仍高亮“搜索”；Slint 内硬编码路由数字 | `XY-ARCH-008 §4.2/§4.3`：Route 必须带页面 ID/切片状态，合并路由与顶层临时映射须在附表登记 | `page_id()` 仅作注释性映射、无校验；导航归属由视图按路由 code 手算；没有维护映射表 |
| `W1-P1-02` | **`app.slint` 根壳过重**：745 行、133 个根属性、103 个根回调、31 处路由判断、126 个转发箭头；页面状态未按 `PageUiState` 封装；详情、订阅阅读、订阅文章被多处重复实例化；根背景硬编码 `#F7F4EE` 未用 `Theme`；存在未用导入/属性/回调（如 `open-home/open-search/open-subscriptions`）；布局用 `root.width - x` 等手工计算 | `XY-ARCH-008 §3.1/§5.1`：`app.slint` 只做窗口、RouteHost、全局 Theme、全局浮层/Snackbar；页面以 PageUiState/Model 渲染 | R-2 迁移先拆文件、后集中状态；根窗口成为所有页面的扁平状态与回调集线器 |
| `W1-P1-03` | **统一浮层栈未接通**：`OverlayStack` 只使用 `BookSwitch`，目录、书签、三点菜单、设置、缓存、换源菜单均为 `ReaderPage` 局部布尔值；Esc 靠 `escape-tick` 自增让页面自己判断，Alt+Left 不走该路径；枚举多数变体仅测试使用；`navigation.rs / shell/overlay.rs / layout.rs` 带 `#![allow(dead_code)]` | `XY-ARCH-008 §2/§4.3`：Shell 拥有返回语义与浮层层级；`XY-IMPL-020 §7.2` 已承诺由 Shell/overlay 统一接入 | Shell 路由层与阅读页视图层职责交叉；W1 只在 BookSwitch 接到 OverlayStack |
| `W1-P1-04` | **UI 仍直连 Platform 与 `xy-text`**：`apps/reader-slice/Cargo.toml` 依赖 `xy-reader-platform`、`xy-text`；`src/layout.rs` 直接构造 `xy_reader_platform::LayoutOptions`、`xy_text::EdgeInsets` | `XY-PLAN-006` R-2「UI 去掉对 Platform/`xy-text` 直接依赖」；`XY-ARCH-008 §5.2` 薄 Binder 边界 | VS-01 独立壳遗留的直接依赖在 R-2 收尾时未清掉；阅读视口更新沿用了 Platform 类型 |
| `W1-P1-05` | **Binder 仍做业务校验，部分错误处理不合口径**：规则序号/超时解析、书源分组拆分在 Binder；`rule.rs:283` 启停仍用 `let _ = ...` 丢弃 `Result`（Feature 快照会带 `last_error` 并投影，但违反 `let _ =` 清零口径且依赖隐式快照）；书架分组加载 `Err(_)` 清空列表且无错误提示；新搜索只清 `search_detail_keys` 不关闭旧右侧详情。（书签删除 `Err(_)` 回落快照会经 `bookmark_error` 展示，属安全路径，仅建议简化） | `XY-ARCH-008 §5.2`；`XY-PLAN-006` R-1「校验上移 Core」「吞错清零」；`XY-IMPL-019` 口径 | Binder 承担输入解析/错误出口；旧错误处理习惯未完全迁移 |
| `W1-P1-06` | **自动化覆盖不足**：`apps/reader-slice` 仅 4 个单测（布局 2、导航 1、浮层 1）；没有跨断点路由归一化、`page_id`/导航高亮、快捷键分发、浮层层级、未保存状态的测试；`XY-ENG-002` 门禁脚本尚未落地，无法自动拦截 UI 直连下层、根壳硬编码路由号等 | `XY-ENG-002`；`XY-DESIGN-005 §5.2` 验收 | 前期以人工实测为主；路由映射与断点切换未抽成可测纯函数 |

### 3.3 P2：界面设计规范偏差

| ID | 问题与证据 | 违反依据 | 根因 |
|---|---|---|---|
| `W1-P2-01` | **键盘可达性与交互状态系统性缺失**：仅 `AppNavigation` 有 `accessible-*` 与焦点处理；书架卡片、搜索结果、书源/规则/订阅/书签列表、阅读页触控区基本都是无焦点 `TouchArea`，无 `accessible-role/label`、`has-focus` 视觉；Tab 无法到达大多数主要操作 | `XY-DESIGN-005 §3.1/§3.2`：所有可点击项有 hover/pressed/focus-visible，Tab 可达主要操作 | 页面多用裸 `TouchArea` 叠加 `has-hover`，未抽公共可访问操作组件；纸墨阅读页整体触控设计未补键盘焦点 |
| `W1-P2-02` | **纸墨阅读页细节偏差**：顶栏第一行与第二行重复显示 `book-title`；第三行显示章节标题 + 来源名，已传入的 `reader-chapter-url` 未渲染；三点菜单分隔线在“离线缓存”之前（规范为换源/刷新/离线缓存/分隔线/书签…）；目录抽屉固定 340px，未实现右边缘拖动调宽；阅读主题/翻页方式按钮无选中态，`turn-mode-index` 未使用，切滑动/滚动不改变交互 | `XY-DESIGN-006 §1` 阅读页基础（顶栏/阅读设置）、§2.1 目录抽屉、§3 三点菜单 | 页面按原型草拟后未逐条对表；`turn-mode` 只有设置持久化未在 UI 生效；部分属性传了未接 |
| `W1-P2-03` | **最小窗口 `ImportPage` 溢出**：无 `ScrollView`，固定高度约 `44+38+178+190+3×12=486px`，720×520 下 padding 后可用高仅 484px；出现提示条再增约 50px，底部卡片/按钮被裁掉 | `XY-DESIGN-005 §1.1`（最小窗 720×520）、§2.1 单栏布局 | 页面按内容定高，没有最小窗滚动降级 |
| `W1-P2-04` | **规范项 + 体验建议（已区分）**：规范项——书架右键菜单缺“查看详情”；换源底部弹层桌面最大高度 `height - 24` 与规范 `height - 32`（>760）不一致；体验建议（非硬性违反）——书架顶部“维护”与导航重复；订阅源页为竖列表+常驻添加表单（`XY-DESIGN-003` 目标页为图标卡片网格，但该文档仅参考）；详情页失败只在加载文案下显示错误，无独立错误态与重试 | `XY-DESIGN-005 §3.1` 右键菜单；`XY-DESIGN-006 §5.2`；其余为交互一致性/体验建议，不作硬性违规计数 | 沿用 VS 阶段简化页；W1 只完成布局骨架，未做逐项视觉收口 |

### 3.4 切片与计划遗漏

| 项目 | 结论 | 处理建议 |
|---|---|---|
| VS-16～VS-21 | 均未开始，属计划内待办 | 完成 `W1-R1` P0 后再启动 VS-16 |
| P5「我的」 | `XY-PLAN-006` 没有承接“我的”门户的切片；VS-19 仅覆盖应用外观设置项；当前以“维护”临时代替 | 在 `XY-ARCH-008` 附表登记临时替代与退出条件；由 VS-19 或独立小切片明确 P5 落地归属 |
| S9 阅读统计详情 | `XY-PLAN-006` 未明确归属，现有 VS-20 仅写“首页补缺/今日目标” | 明确归 VS-20 或新增后续项；未实现前不写“统计页面完成” |
| S2 分类书单 | 归 VS-16（发现） | 保持 |
| S6 书源详情 | 已合并进 `SourcePage` 列表+编辑，但未登记 | 在 `ARCH-008` 附表登记 `S5+S6` 合并与返回语义 |
| S18 标签规则 | 属 P2，未实现 | `Rules.page_id` 从覆盖列表中移除 S18，或标注“未实现”；不得声称覆盖 |
| W1 整改自身 | 无独立切片编号 | 作为 `W1-R` 批次写入计划/总览，先于 VS-16 |

### 3.5 文档与验证口径

| ID | 问题 | 处理建议 |
|---|---|---|
| `D-01` | **审查时**总索引 v4.23 写「根测试 66 passed」，实际新基线 5 个 crate 当前 **67 项**；README 写 **205 项**（整个根 workspace，包含旧 `xy-*` crate 与 spikes）。两个数字口径不同且未标注 | **登记时已在索引 v4.24 分列口径（67 / 205）**；后续测试数量增长时同步更新 |
| `D-02` | **审查时**总索引 `XY-DESIGN-006` 状态仍写“Slint 实现待接入”；README 仓库结构仍写索引 v4.17 | **登记时已在索引 v4.24 与 README 修正**（Slint 已接入、索引 v4.24）；后续复核不回归 |
| `D-03` | `XY-PLAN-006` 无 W1 状态；`XY-IMPL-020 §11` 对 W1 写“实测通过/桌面主目标满足”，但未覆盖订阅 Medium 单栏、跨断点往返、入口可达性；`XY-IMPL-020 §7.2` 写阅读快捷键交 `shell/overlay` 统一，实际只接了 BookSwitch | 在 `XY-IMPL-020 §11` 增加审查更正说明；新增 `W1-R` 实施记录；计划与索引同步状态 |

---

## 4. W1 整改方案（`W1-R`）

### 4.1 总体策略

1. **先功能正确性，再架构收口，再视觉/可访问性**：`W1-R1 → W1-R2 → W1-R3 → W1-R4`，R1 未通过不进 VS-16。
2. **不新增业务切片**：整改只修复已有 Route、页面、Binder、Shell、文档与测试；不实现 VS-16～21 业务（发现、分组管理、外观等）。
3. **不伪造后端能力**：`XY-DESIGN-006 §7` 仍有效的缺口（校验进度、分组过滤、8 项选项、缓存统计/逐章缓存、日志、书签页号映射等）继续保留缺口提示并在实现记录登记；不得用 UI 假状态冒充。
4. **同提交同步文档与测试**：每批整改同步更新 `XY-IMPL-020`、`XY-ARCH-008` 附表（P1-01）、`00-项目文档总索引.md`、`README.md` 与相关测试。
5. **验收证据**：静态测试 + 单测 + 界面实测（720×520 Medium、960×700 Expanded、1280×800 Large、1920×1061 XL）；所有结论用命令输出/截图/截图路径支撑。

### 4.2 `W1-R1`：P0 功能正确性（阻断级，优先实施）

#### `R1-01` 跨断点状态归一化（对应 `W1-P0-01`）

**改动位置**：`src/navigation.rs`、`src/shell/window.rs`、`src/bindings/{search,book_detail,subscription,mod}.rs`、`ui/app.slint`

**方案**：

- 在 `navigation.rs` 增加纯函数 `reconcile_layout_route(RouteLayoutState, layout_class) -> RouteLayoutState`，状态包含 `route`、`search_detail`、`detail_origin`（`Search`/`Home`/`Bookshelf` 等）、`sub_has_articles`、`sub_has_reader`，并返回需要同步到 `RouteStack` 的目标栈；不得把布局判断散落到 `.slint`。
- `window.rs` 观察器仅在 `LayoutClass` 真正变化时调用该函数（或通过 Shell 回调交给 Binder 执行），同时保持现有视口更新与尺寸记忆逻辑。
- 归一化规则：

| 场景 | 目标行为 |
|---|---|
| 路由 6（订阅文章）进入 `Expanded+` | 路由改为 5，`sub_has_articles = true`、`sub_has_reader = false`，保留选中源；返回栈归一为 `[Shelf, SubscriptionSources]` |
| 路由 7（订阅阅读）进入 `Expanded+` | 路由改为 5，`sub_has_articles = true`、`sub_has_reader = true`，保留文章与阅读状态 |
| 路由 5 在 `layout < 2` 且 `sub_has_reader` | 路由改为 7，栈归一并保证下层有文章列表页（若文章列表存在）与订阅源 |
| 路由 5 在 `layout < 2` 且 `sub_has_articles`、无阅读 | 路由改为 6，栈 `[Shelf, SubscriptionSources, SubscriptionArticles]` |
| 路由 5 在 `layout < 2` 且无文章/阅读 | 保持 5，渲染全宽订阅源单栏 |
| 搜索路由 2 的 `search_detail = true` 进入 `layout < 2` | 进入独立 `BookDetail`（路由 3），保留 `detail_origin = Search` 与搜索栈，关闭详情后返回搜索 |
| 来源为 Search 的路由 3 进入 `Expanded+` | 回到路由 2 并恢复 `search_detail = true`，右侧显示当前详情；来源 Home/Bookshelf 的详情保持 3 |
| 搜索换新关键词/新搜索 | `search_detail = false`，清空右侧选中，再发起搜索 |

- 搜索/订阅 Binder 所有 `layout_class >= 2` 的分支统一改读归一化后的状态，不再各自临时判断。

**验收**：

- 720×520 订阅主页为单栏全宽；打开文章→路由 6→拉宽到 ≥840 显示路由 5 双栏/保留文章；打开阅读→路由 7→拉宽显示三栏；反向缩窄逐级回到 6/7/5，无空白页。
- 搜索 Expanded 选中结果→缩窄显示独立详情→返回回搜索；窄屏详情→拉宽恢复搜索右栏。
- 新增纯函数单测覆盖上表全部转换；`cargo test` 通过。

#### `R1-02` 订阅主页 Medium 单栏（对应 `W1-P0-02`）

**改动位置**：`ui/app.slint` 路由 5 块、`ui/pages/SubscriptionSourcesPage.slint`

- 路由 5 拆为：`layout_class >= 2` 才渲染 `HorizontalLayout`（左侧源 + 右侧文章/阅读/EmptyPane）；`layout_class < 2` 仅渲染 `SubscriptionSourcesPage`，宽度占满 `page-host`（`embedded: true`，顶部无边距溢出），不再保留右侧 `EmptyPane`。
- 720×520 实测订阅主页：源卡片/添加表单完整可用，无横向裁切；点击源进入文章列表为全宽独立页；返回后仍单栏。

#### `R1-03` 入口可达性（对应 `W1-P0-03`）

**改动位置**：`src/bindings/maintenance.rs`、`ui/pages/MaintenancePage.slint`、`ui/app.slint`、`src/bindings/reader.rs`

- 维护页入口改为真实导航（Binder 按入口映射路由，不由 Feature 返回文案）：

| 入口 | 行为 |
|---|---|
| 书签 | 调用 `open_bookmarks`（打开 `BookmarksPage`，返回维护页或按路由栈返回） |
| 阅读记录 | 打开首页并定位到“最近阅读/阅读记录”区（若首页尚无锚点，先打开首页并保留入口说明，不伪造数据） |
| 替换净化 / TXT 目录 / 词典 | 打开 `RulePage` 对应分类 `kind_index = 0/1/2` |

- UI 不再展示过时提示：“入口已保留；将在后续 P1 落地”不得再作为已落地入口的界面结果；`MaintenancePage` 文案改为真实入口描述；共享 Feature 原有测试语义可保留，但不再充当导航结果。
- 保留 `MaintenanceFeature::open_entry` 原测试语义仅用于后端边界测试；UI 层不再把该占位提示当作导航结果。
- 确认 `open_bookmarks` 至少有一个真实 `.slint` 入口调用（维护页书签），不再有死回调。

**验收**：从导航“维护”进入→逐个点击书签/三类规则可打开对应真实页面并返回正确；无页面空白、无“后续落地”占位文案。

#### `R1-04` 阅读页浮层、键盘与返回（对应 `W1-P0-04`）

**改动位置**：`src/shell/overlay.rs`、`src/shell/window.rs`、`src/app_state.rs`、`src/bindings/book_switch.rs`、`src/bindings/reader.rs`、`ui/pages/ReaderPage.slint`、`ui/app.slint`

- **统一浮层 SSOT**：将阅读页涉及层级的浮层登记到 `OverlayStack`（`ReaderToc`、`ReaderMoreMenu`、`ReaderSettings`、`ReaderCacheNotice`、`BookSwitchMenu`、`BookSwitchMain` 以及后续二级弹层）；Binder 提供 `dismiss_top_overlay()`，负责按 `XY-DESIGN-006 §4.7` 顺序关闭并同步窗口属性；`ReaderPage` 不再独立维护跨路由残留的根 `book-switch-open`（改为由 Binder 在打开/关闭时投影，离开路由时必清）。
- **键盘翻页保护**：根 `key-pressed` 的 `Space/PageDown/PageUp` 增加条件 `!root.any-panel-open`（`ReaderPage` 暴露 `any-panel-open` 或根属性 `reader-overlay-open` 由 Binder 同步）；换源/目录/菜单/设置/缓存任一打开时不翻页。输入框聚焦时单键不触发。
- **统一返回语义**：Shell `navigate_back` 对路由 1 不再直接 `back_to_shelf`，改为调用阅读页统一 `reader-back` 回调：
  1. 有浮层：关闭最上层（与 Esc 同一套顺序）；
  2. 无浮层但 chrome 可见：隐藏 chrome；
  3. 无浮层且 chrome 隐藏：进入“再按一次返回书架”确认态（2.5s 窗口），提示「再按一次返回书架」；窗口内再次 Esc/Alt+Left/返回箭头才真正退出。
- 退出阅读页时清空全部阅读浮层、`OverlayStack` 与根 `book-switch-open`、`more-open`、`settings-open`、`toc-open`、`cache-open`、`switch-menu-open`，确保下次进入是干净状态。
- 保留后端未提供的二级换源弹层缺口；不得将 Esc 顺序做成假状态。

**验收**：

- 打开换源主弹层后按 Space/PageDown/PageUp 不翻页；
- 依次按 Esc 关闭层级符合 `XY-DESIGN-006 §4.7` 原文顺序（通用模态框/缓存日志 → 换源顶部 ⋮ 菜单 → 换源选项二级弹层 → 书源分组二级弹层 → 换源主弹层 → 阅读边距/设置面板 → 其他阅读浮层 → 三点阅读菜单 → 左侧目录抽屉），无浮层时先隐藏 chrome，再进入「再按一次返回书架」确认；
- `Alt+Left` 与 Esc 在阅读页走同一套浮层/返回逻辑；
- 打开换源后 `Alt+Left` 退出，再进入阅读页不再自动弹换源；
- 阅读页单测/交互实测记录以上路径。

#### `R1-05` 未保存保护与危险操作确认（对应 `W1-P0-05`）

**改动位置**：`ui/state`/`src/app_state.rs`、`src/bindings/source.rs`、`src/bindings/rule.rs`、`src/bindings/bookmark.rs`、`ui/pages/SourcePage.slint`、`ui/pages/RulePage.slint`、`ui/pages/BookmarksPage.slint`、`ui/components/`（新增统一确认条/模态组件，如无现成可复用组件）

- **脏标记**：编辑开始（打开编辑/新建）记录基线快照；每次字段变化或 Binder 接收编辑回调时对比，计算 `source-dirty` / `rule-dirty`；
- **统一确认「放弃修改？」**：当脏标记为真，以下动作先弹确认（继续编辑 / 放弃修改）：
  - 点击顶部返回、Esc 取消编辑、点击其他书源卡片/规则分类/规则条目、切换规则类型；
  - 未脏时保持当前直接关闭/切换行为；
  - 保存成功/取消确认后清空基线。
- **删除确认**：规则删除、独立书签页删除按 `XY-SPEC-004 M12` 二次确认（按钮文字「确认删除 / 取消」，默认焦点在取消）；**阅读抽屉移除书签按 `XY-DESIGN-006 §2.2` 保持直接移除，不加确认**，移除后同步数量与三点菜单状态（如后续增加 undo toast，另行登记规范）。
- 确认框交互约定（本方案补充，按通用模态处理）：危险操作确认使用 error 色（`XY-SPEC-004 M12`）；点遮罩/Esc 只关闭确认框本身、恢复到编辑态，不丢内容。

**验收**：修改规则后点返回/切分类/切卡片/Esc 均出现确认，选择“继续编辑”保留输入，“放弃修改”才丢弃；修改书源后同样保护；删除规则/独立书签页书签需确认，阅读抽屉移除书签保持直接移除且状态同步。

#### `R1-06` 离开阅读页统一收尾（对应 `W1-P0-06`）

**改动位置**：`src/bindings/reader.rs`、`src/bindings/mod.rs`、`src/bindings/source.rs`、`src/bindings/maintenance.rs`

- 在 Reader Binder 增加统一函数 `leave_reader(state, window, destination_action)`：
  1. 若当前路由为 Reader 且 `ReaderStatus::Ready`，调用 `host.reader_mut().on_app_background(now)`（内部保存进度并 `finish_session`）；
  2. 保存失败不阻断跳转，但把错误写入跳转目标的 `error_text`/toast，不静默丢弃；
  3. 清空阅读浮层与根阅读状态，再执行清路由栈 + 打开目标路由。
- 所有离开阅读页的入口改走该函数：`Ctrl+,` 打开维护/设置、阅读页菜单“书源管理”、切换到搜索/首页等（如未来新增）。
- 从书架/其它页直接 `open_sources` 不触发阅读收尾；换源成功路径保持已有 `finish_session`。
- 补一条 Host 级测试：从阅读页离开到维护页后，再打开同一本书，`session` 已在离开时结束，统计不再累计停留时间。

**验收**：阅读一段时间后在阅读页按 `Ctrl+,` 或点“书源管理”，数据库会话记录的结束时间为离开时刻，不含停留维护页/书源页的时间；跳转目标页面正常且错误可见。

#### `R1-07` 快捷键补全与重启路由恢复（对应 `W1-P0-07`）

**改动位置**：`src/navigation.rs`、`src/shell/window.rs`、`ui/app.slint`、`src/bindings/bookshelf.rs`、`src/bindings/maintenance.rs`、`src/main.rs`

- **`Backspace` 返回**：在冒泡阶段处理 `Key.Backspace`，仅当没有文本输入控件消费事件时触发 `navigate_back`；不得在 capture 阶段吞掉 LineEdit 退格。
- **`Alt+Right` 前进**：`RouteStack` 增加 forward 栈（`push` 清空 forward，`back` 入 forward，`forward` 出栈并恢复路由）；Shell 增加 `navigate_forward`；若前进目标是 Reader，按可恢复的书籍/锚点重新打开；无 forward 时 no-op。
- **重启恢复路由**：扩展窗口状态文件（建议 `window-state.conf` 增加兼容字段，或独立 `navigation-state.conf`）保存 `last_route` 及最小描述：`book_id`（阅读页用于 `Resume` 恢复锚点）、`source_id`/`article_id` 等；启动在 Shell/窗口建立后、首帧前后恢复路由；损坏/失效的目标回落 `Shelf`。尺寸/最大化存储保持向后兼容。
- **临时入口映射**：`Ctrl+,` 在 P5 设置页尚未落地前映射到 `Maintenance`，但页面标题/导航标签改为“设置与维护”，并在 `ARCH-008` 附表登记该临时映射；P5 落地后改到设置入口。
- **`Ctrl+F`**：在书架聚焦书架内搜索框（新增 `shelf-focus-tick`，输入框获焦并选中/保留原词）；在搜索页聚焦搜索框；其他支持搜索的列表页聚焦本页筛选，不支持则 no-op。全局发现/搜索仍由导航入口进入。

**验收**：非输入态按 Backspace 返回上一级，在 LineEdit 中按 Backspace 只删除字符；Alt+Left/Alt+Right 完成页面后退/前进；调整窗尺寸并停在阅读页/搜索/订阅后关闭，重启恢复路由位置及阅读锚点；`Ctrl+,`、`Ctrl+F` 行为与登记一致。

### 4.3 `W1-R2`：架构与规范收口（P1）

#### `R2-01` 路由映射、导航归属与 `ARCH-008` 附表（对应 `W1-P1-01`）

**改动位置**：`docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md`（新增附表/章节）、`src/navigation.rs`、`ui/app.slint`、`ui/components/AppNavigation.slint`

- 在 `XY-ARCH-008` 新增「Route 与页面 ID 映射登记表」，至少登记：`Route`、`code`、页面 ID、落地状态、入口、返回语义、是否合并/临时页。建议基线映射：

| Route | code | 整改后页面 ID 登记 | 说明 |
|---|---:|---|---|
| `Shelf` | 0 | `P1` | 书架主页面 |
| `Reader` | 1 | `S4` | 纸墨阅读页 |
| `Search` | 2 | `S1` | 搜索 |
| `BookDetail` | 3 | `S3` | 书籍详情 |
| `Source` | 4 | `S5 + S6` | 书源管理 + 书源详情（列表+编辑合并路由，返回书架/来源） |
| `SubscriptionSources` | 5 | `P3` | 订阅主页/源列表 |
| `SubscriptionArticles` | 6 | `S7` | 订阅文章列表 |
| `SubscriptionReader` | 7 | `S8` | 文章阅读 |
| `Home` | 8 | `P4` | 首页 |
| `Bookmarks` | 9 | `M10（临时独立页）` | 页面地图中 M10 为书签/笔记浮层；当前为独立页，登记临时形态与后续归并方向 |
| `Rules` | 10 | `S11/S12/S13 + S22（编辑）` | 三 tab 规则列表+编辑；S18 标签规则 P2 未实现，不声称覆盖 |
| `Maintenance` | 11 | 无页面地图 ID（主路径 E2 临时页：设置与维护） | 临时承接设置/维护，P5/S15/S20 落地后拆分或替换 |
| `Import` | 12 | 无直接页面地图 ID（临时独立页；仅参考导入浮层 M5/M6 交互） | 本地导入/添加 URL；不是 S13 字典规则 |

- 同一附表登记顶层导航临时替代：`Destination 0 书架`、`1 搜索（P2 发现未落地时的临时替代）`、`2 订阅`、`3 首页`、`4 设置与维护（P5 我的未落地时的临时替代）`，明确退出条件（P2/P5 落地后替换）。
- `navigation.rs` 增加 `TopDestination` 与 `page_id` 唯一性校验测试；`active_destination` 由 `RouteStack` 的 section（根路由）计算并通过窗口属性传给 `AppNavigation`，删除 `.slint` 中 31 处路由数字手算；`Route::Source` 不再出现 `-1`，首页详情高亮按来源栈归属。
- 重命名导航/维护页显示文字“维护”→“设置与维护”（代码模块名可保留 `Maintenance`，文档注明显示名与模块名差异）。

**验收**：新增单测验证 13 个 Route 的 page_id 无重复、导航高亮归属正确；界面每页始终有且仅有正确导航项高亮；`ARCH-008` 附表与代码一致。

#### `R2-02` `app.slint` 根壳瘦身与 PageUiState（对应 `W1-P1-02`）

> **完成状态（2026-12-25，VS-17）**：已按页面拆为 9 个 exported global（`ui/page_ui.slint`：`ShelfUi/SearchUi/ReaderUi/SubscriptionUi/HomeUi/BookmarkUi/RuleUi/MaintenanceUi/ConfirmUi`），根窗口仅保留 6 个壳属性/6 个壳回调，Rust 经 `WindowUiExt` 转发访问；`ui/app.slint` **819 → 623 行**，`tools/ui_gate.py` 上限降至 **760**（只降不升），`errors=0 warnings=0`。详见 `XY-IMPL-022 §2`。

**改动位置**：`ui/app.slint`、`ui/theme.slint`、`src/app_state.rs`、`src/bindings/*`

- 根窗口只保留：窗口尺寸/布局类、`current-route`、`active-destination`、全局 overlay/snackbar/confirm 状态、Theme、RouteHost 分发与必要的跨页命令；删除 `.slint` 内临时扩展计算、未用导入/属性/回调（`open-home/open-search/open-subscriptions` 等先确认无引用后删除）。
- 按页面把扁平字段聚合为 `PageUiState` 或 Slint 结构体属性（至少分组：Shelf、Reader、Search、Detail、Source、Rule、Subscription、Home、Bookmarks、Maintenance、Import）；页面组件只读本页模型与发本页命令；根壳不再直接保存页面表单散字段。
- 所有页面背景/文字/边框使用 `Theme` token；删除根 `#F7F4EE` 等硬编码颜色。
- 去除重复实例化：`BookDetailPage`、`SubscriptionReaderPage`、`SubscriptionArticlesPage` 各保持单实例或抽 `RouteHost` 分支参数复用，避免多处状态副本。
- 拆分后 `app.slint` 目标规模与结构写入 `XY-IMPL-020` 记录（不设不切实际的硬行数上限，以根只做壳/路由为验收）。

**验收**：`app.slint` 不含页面业务判断/表单字段；所有页面状态由页面模型驱动；`cargo build` 与实测各页面行为不回退。

#### `R2-03` 统一 OverlayStack（对应 `W1-P1-03`）

- 扩展 `shell/overlay.rs`：枚举覆盖所有阅读页与全局确认框层级；Binder 的打开/关闭/取消只操作 `AppState.overlays`，窗口属性由它投影，禁止局部面板布尔值成为唯一状态。
- `dismiss_top_overlay` 是 Esc/点击遮罩/Alt+Left 的唯一入口；仅在栈空时再做路由返回。确认框作为最高层，关闭后焦点恢复到触发控件。
- 删除 `#![allow(dead_code)]` 或收窄到明确测试辅助；清理不再使用的 Overlay 变体。

**验收**：浮层栈单测覆盖 push/pop/层级顺序；`navigate_back` 与 Esc 走同一路径；切换路由后 `OverlayStack.is_empty()`。

#### `R2-04` 移除 UI 对 Platform/`xy-text` 的直接依赖（对应 `W1-P1-04`）

**改动位置**：`apps/reader-slice/Cargo.toml`、`src/layout.rs`、`crates/xy-reader-host/src/lib.rs`、`crates/xy-reader-feature/src/reader/feature.rs`

- Host 暴露数值型视口更新接口（如 `update_reader_viewport(window_width, window_height, edge_padding, usable_height)` 或现有 `update_reader_viewport(width, height)` 扩展边距参数）；`LayoutOptions`、`EdgeInsets` 在 Host/Platform 内部构造，不向 UI 暴露类型。
- `apps/reader-slice/Cargo.toml` 删除 `xy-reader-platform`、`xy-text` 依赖；`layout.rs` 只使用本地 `LayoutClass`、窗口常量与 Host 返回数值。
- `xy-reader-data`/`xy-reader-core` 直接引用：命令 DTO 尽量经 Feature/Host 重导出；`fixtures/sample_source.rs` 作为验证夹具如果要保留 Data trait 依赖，在 `ARCH-007`/`ARCH-008` 明确登记为例外，否则由 Host 提供 fixture 工厂。

**验收**：`cargo tree -p xingyue-reader-slice` 无 `xy-text`/`xy-reader-platform`；UI 代码 grep 无 `xy_text::`/`xy_reader_platform::`；阅读视口变化回归通过。

#### `R2-05` Binder 校验与吞错清理（对应 `W1-P1-05`）

- 将规则序号、超时数值、分组/标签拆分等输入解析与校验上移到 Core/Feature 的指令校验（可返回结构化字段错误），Binder 只传原始输入并映射错误到页面字段/错误条；涉及 `XY-PLAN-006` R-1 `09-1 校验上移 Core` 的条目一并收口。
- `rule.rs` 启停规则改为显式处理 `Result`（失败显示 `rule-error`/toast，不依赖隐式快照错误）；`bookshelf.rs` 分组加载失败保留现有分组并在书架错误条/消息中提示；`bookmark.rs` 删除失败已通过 `bookmark_error` 投影，可简化为直接取 snapshot，保持可见错误。
- `search.rs` 新搜索/重置搜索时关闭右侧详情（`search_detail=false`、清 `detail_*`），避免旧详情残留。
- 清理 `reader.rs` 的 `let _ = changed;` 死代码。

**验收**：输入非法规则序号/超时有字段级错误；规则启停失败有可见提示且状态不变；书架分组失败保留旧分组并提示；书签删除失败仍显示 `bookmark_error`；`rg "let _ =" src/bindings` 为空（纯展示过滤等确需忽略处须带注释说明）。

#### `R2-06` 自动化测试与门禁（对应 `W1-P1-06`）

- `apps/reader-slice` 至少新增：
  - `navigation`：`page_id` 唯一/映射正确、`RouteStack` back/forward/clear、`TopDestination` 归属、布局归一化纯函数全表；
  - `layout`：断点边界（599/600/839/840/1199/1200/1599/1600）、视口 clamp；
  - `overlay`：层级顺序、push/pop/dismiss、退出清理；
  - Binder/Host 集成：离开阅读页会话结束、未保存状态判定、重启路由恢复；
  - 文档/门禁：`XY-ENG-002` 增加脚本检查（UI 禁用的依赖、`.slint` 中路由数字硬编码与根硬编码 token、`#![allow(dead_code)]` 存量白名单）。
- 所有测试必须来自真实命令输出，不在文档预写“通过”；完成后更新 `XY-IMPL-020 §12`。

### 4.4 `W1-R3`：可访问性与视觉收口（P2）

#### `R3-01` 键盘可达与交互状态（对应 `W1-P2-01`）

- 抽取可复用的可点击项组件（如 `ui/components/ActionSurface.slint` 或 `FocusableCard`）：统一 `accessible-role: button`、`accessible-label`、`has-focus` 焦点环、`has-hover`/pressed 视觉、Enter/Space 激活；用于书架卡片、搜索结果、书源/规则/书签/订阅列表项、阅读页顶栏/底栏/抽屉条目与换源候选。
- Tab 顺序：主导航 → 页面工具栏 → 主列表 → 详情/编辑区 → 底部操作；弹层打开时背景不可聚焦，Esc 关闭后焦点恢复到触发按钮；统一 `focus-visible` 只在键盘聚焦显示。
- 阅读页全屏触控区保留鼠标/触摸分区，同时提供键盘快捷键与可见焦点；不要求纯触控区本身可 Tab，只要求所有可操作按钮/列表项可达。

**验收**：仅用键盘可完成“导航切页 → 书架打开书 → 翻页/打开目录 → 选择章节 → 返回”；可见焦点环；读屏标签有语义；各列表 hover/pressed 有反馈。

#### `R3-02` 纸墨阅读页细节对齐（对应 `W1-P2-02`）

- 顶栏按 `XY-DESIGN-006 §1` 修正：去掉第一行重复书名；保留/明确左上目录入口位置（若与“返回与 ⋮”三行结构冲突，先更新 `DESIGN-006` 澄清再实现）；第二行居中书名；第三行用 `reader-chapter-url` + 来源名小浮层（URL 为空时显示章节名并标注无链接，不编造链接）。
- 三点菜单分隔线移到“离线缓存”之后、书签之前；保持目录/书签列表不进入菜单。
- 目录抽屉右边缘加入拖动热区调宽，仅本次打开期间有效；关闭后下一次打开回到默认宽度（按 `§2.1`“仅本次抽屉未关闭期间有效”）。默认宽度沿用当前 `min(340px, 窗口×0.86)`；拖动上下限为实施建议值（如 280–min(480px, 窗口×0.6)），需在实现记录注明并经界面确认，规范未规定固定数值。
- 阅读设置：主题与翻页方式按钮显示 `active` 选中态；`turn-mode-index` 接入交互差异（至少覆盖/滑动有可感知差异，滚动模式按整章连续滚动或明确登记为缺口并禁用，不得保留空转按钮）。
- 保留 `XY-DESIGN-006 §7` 缺口：换源校验、分组/选项、缓存统计、日志、书签页号映射等继续显示“缺口提示/暂不可用”，不伪造。

#### `R3-03` `ImportPage` 最小窗滚动（对应 `W1-P2-03`）

- `ImportPage` 内容区包 `ScrollView`（或 `Flickable` 等价），为内容设置 `content-height`，在 720×520、提示条出现时仍可滚动到两张卡片底部按钮；水平方向保持单列不溢出。
- 同理自查其它固定高度页面在 520 高度下的裁剪（Maintenance/Home/Bookmarks/BookDetail），发现即补滚动，不等到 VS-16。

#### `R3-04` 其它视觉细节（对应 `W1-P2-04`，可在 W1-R3 或相关 VS 一并处理）

- 规范项：书架右键菜单补“查看详情”（调用现有 `load_for_book` 详情入口）；换源底部弹层 `>760` 最大高度改为 `height - 32px`，与 `§5.2` 一致；其余断点保持。
- 体验建议（非阻断，可与相关 VS 合并）：移除书架顶部重复的“维护”主导航按钮，保留书源/规则/导入等工具入口。
- 订阅源页后续按目标图标卡片网格演进（若本轮不重排，在实现记录明确登记“当前列表形态为临时过渡，归 VS-17/视觉收口”）。
- `BookDetailPage` 失败态独立显示错误原因 + 重试按钮（重试调用当前详情加载），加载中与失败状态互斥。

### 4.5 `W1-R4`：文档与口径同步（D）

- `00-项目文档总索引.md`：升版 v4.25（在本次 v4.24 审查登记之后，于整改完成时升版）；更新 W1 状态为“基础完成，W1-R 整改中/完成”；**复核并保持**测试口径分列（新基线 `xy-reader-*` 67 项、根 workspace 205 项，均随实际测试更新）与 `XY-DESIGN-006` 状态（v4.24 已修正为 Slint 已接入 + 审查指引，不回归）。
- `README.md`：状态段明确 W1 基础完成 + 审查发现 + W1-R 整改；**复核并保持** `仓库结构` 索引版本（v4.24 已修正）、`main.rs` 当前行数（153 行）与测试口径。
- `XY-PLAN-006`：记录 W1 基础完成状态与 `W1-R` 整改为 VS-16 前置批次；P5「我的」、S9 归属补待确认/归属说明；S6/S18 映射说明与 `ARCH-008` 附表一致。
- `XY-IMPL-020`：新增 §12 `W1-R` 整改实施记录（每次完成一部分就记录：问题 ID、改动文件、测试命令与数量、界面实测尺寸/结果、剩余风险）；在 §11 顶部加一句“审查后更正：W1 仍有 P0 待整改，详见 XY-AUDIT-002”。
- `XY-ARCH-008`：新增 Route/页面 ID/顶层临时映射附表并作为后续 UI 变更检查依据；`XY-ARCH-007` 若登记 `W1-R` 新增组件（确认框、可访问操作组件），同步组件清单。
- 验收口径：文档不写预估值；待实际测试后填真实数量与截图路径。

---

## 5. 实施顺序、检查点与验收矩阵

### 5.1 推荐提交批次

| 批次 | 内容 | 退出条件 |
|---|---|---|
| `W1-R1` | `R1-01`～`R1-07`（P0） | P0 验收矩阵全部通过；新增单测通过；无空白页/会话污染/浮层绕过；可进入架构整改 |
| `W1-R2` | `R2-01`～`R2-06`（P1） | Route 附表与代码一致；根壳瘦身；OverlayStack 统一；UI 无 Platform/`xy-text` 直连；门禁脚本运行 |
| `W1-R3` | `R3-01`～`R3-04`（P2；规范项必修，体验建议可随相关 VS 合并） | 键盘全流程可完成；阅读页/ImportPage 最小窗视觉验收通过；规范项全部闭环，体验建议有明确去向 |
| `W1-R4` | 复核 `D-01`～`D-02`（v4.24 已登记修正），处理 `D-03` 与全部文档同步 | 索引/README/PLAN/IMPL/ARCH 一致；`XY-IMPL-020 §12` 完整记录 |
| VS-16 | 发现页 P0 | 仅在 `W1-R1`（建议含 R2 架构收口）完成后启动 |

### 5.2 验收矩阵（`W1-R1` 最低必测）

| 场景 | 窗口/条件 | 期望 |
|---|---|---|
| 订阅主页 Medium 单栏 | 720×520 | 源列表全宽、无右侧 EmptyPane；添加源/选择源可用 |
| 订阅跨断点 | 720→960/1280，路由 6/7 | 路由归一化到 5，文章/阅读列保留，不空白 |
| 订阅跨断点反向 | 1280/960→720，路由 5 有文章/阅读 | 逐级回 6/7，内容保留；返回栈正确 |
| 搜索双栏 | 960 选中结果 | 右侧显示详情；缩窄→独立详情；拉宽→回双栏；返回回搜索 |
| 导航与入口 | 每页 + 维护入口 | 全部页面可达（书签/三规则）；导航高亮唯一且正确；无死回调 |
| 阅读浮层/键 | 换源/目录/菜单打开 | Space/PageUp/PageDown 不翻页；Esc 顺序符合 §4.7；Alt+Left 与 Esc 同语义 |
| 再按一次返回 | 阅读页无浮层 | 第一次提示「再按一次返回书架」，2.5s 内第二次才退出 |
| 未保存确认 | 书源/规则编辑修改后返回/切换/Esc | 出现「放弃修改？」，继续编辑保留内容，放弃才丢弃 |
| 删除确认 | 规则删除、独立书签页删除；阅读抽屉移除书签 | 规则/独立书签页需确认，取消不改数据；阅读抽屉移除书签按 `XY-DESIGN-006 §2.2` 直接移除并同步状态 |
| 会话收尾 | 阅读→Ctrl+, / 书源管理 | 离开即结束会话并保存进度；重新打开同书不累计停留时间 |
| 快捷键/恢复 | Backspace/Alt+Right/重启 | 输入框内 Backspace 不返回；Alt+Right 前进正确；重启恢复上次路由/阅读锚点 |
| Import 最小窗 | 720×520 + 提示条 | 可滚动到底部按钮，不裁剪 |
| 自动化 | `cargo fmt/check/test` + 切片单测 | 两个 workspace fmt 通过；新基线 `xy-reader-*` 测试与切片单测通过；数量写入实现记录 |

### 5.3 验收命令（实施后执行并记录真实输出）

```bash
export PATH="$HOME/.cargo/bin:$PATH"
# 根 workspace 格式与测试
cargo fmt --check
cargo test --workspace
# 新基线五个 crate 测试（口径单独记录）
cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host
# UI 切片独立 workspace
cd apps/reader-slice
cargo fmt --check
cargo check
cargo test
cargo build
```

- 文档记录必须分别写清「新基线 crate 数」与「根 workspace 合计数」，不得混用；界面实测记录尺寸、数据目录、窗口/操作路径、截图路径与通过/失败结论。

---

## 6. 已知边界与不做事项

1. 本次只形成审查与整改方案，不修改业务代码、不修复上述缺陷。
2. `XY-DESIGN-006 §7` 已登记的共享 Feature 未提供能力（换源校验/选项/分组、缓存统计/逐章缓存/重新分段、阅读日志、书签页号映射、字距/页宽/边距/自动翻页等）继续按缺口处理；其中 `turn-mode` 若本轮无法实现真实交互，必须在实现记录登记并改为明确不可用，不得保留空转控件。
3. Compact `<600dp` 底部导航受桌面最小窗口 720×520 限制仍不在桌面实测范围；Android 壳另行验收。
4. 真实网络/JS 书源、Windows 实机 DPR/多显示器、自动化架构门禁全量落地仍在原计划中推进；本整改只完成现有 UI 壳与文档口径的闭环。
5. 视觉项 `R3-04` 中订阅源图标卡片网格可随 VS-17 或后续视觉收口处理，但必须在实现记录中有明确去向，不默认“已符合”。

---

## 7. 本次文档登记

- 新增：`docs/engineering/XY-AUDIT-002_UI规范审查报告与W1整改方案_v1.0.md`（本文件）。
- 同步：`00-项目文档总索引.md` 升 `v4.24`，登记本审查文档与 `W1-R` 整改前置关系；`README.md` 当前状态同步为「W1 基础完成，审查发现 P0，待 W1-R 整改」。
- 后续实施：按 §4 分 `W1-R1`～`W1-R4` 提交，并在 `XY-IMPL-020 §12` 与索引/README 记录实际结果。

---

## 8. 整改完成记录（2026-12-25）

- `W1-R1`（P0）、`W1-R2`（除 `R2-02` 页面模型分组）、`W1-R3`（含体验建议去向登记）、`W1-R4` 已实施并验证；完整改动文件、测试口径、界面实测截图与遗留项见 `XY-IMPL-020 §12` 与 `docs/test/evidence/w1-r/`。
- 复核结论：原 7 项 P0 全部关闭；P1 中 `R2-01/03/04/05/06` 关闭；P2 可访问性/视觉项关闭或登记去向；`XY-ENG-002` 已配套 `tools/ui_gate.py` 切片级检查。
- **VS-17 收口补充（2026-12-25）**：`R2-02` 根壳页面模型分组已完成（`app.slint` 819→623 行，9 个页面 global，冻结上限降至 760，见 `XY-IMPL-022 §2`）；订阅源图标卡片网格已完成（`SubscriptionSourcesPage.slint`，见 `XY-IMPL-022 §6` 与 `XY-DESIGN-006 §7`）。W1-R 遗留至此全部关闭（P5「我的」与 S9 归属仍按总计划后续处理，不属 W1-R）。
- **VS-18 补充（2026-12-25）**：维护页缓存概览/分 kind 明细/二次确认在既有 `MaintenanceUi`、既有 `Maintenance`(11) 页内落地，不新增 Route；`MaintenanceUi` 12 属性/11 回调（根壳仍 6/6），`app.slint` 623→630 行，`ui_gate.py` `errors=0 warnings=0`，详见 `XY-IMPL-023`。
