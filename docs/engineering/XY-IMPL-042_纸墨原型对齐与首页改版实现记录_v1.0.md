# XY-IMPL-042：纸墨原型对齐与首页改版实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-26 |
| 范围 | `apps/reader-slice/ui/components/AppNavigation.slint`、`ui/app.slint`、`ui/pages/HomePage.slint`、`ui/theme.slint`、`src/bindings/home.rs`；`docs/design/XY-ARCH-008`、`XY-DESIGN-005`；新增双栏方案 A 原型 |
| 依据 | `XY-ARCH-008 v1.0`（桌面 4 项侧栏 + 顶栏头像账户菜单）、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0`、`ui-prototype-paper-ink-v2.html`（纸墨原型 v9） |
| 原则 | 只改 UI 视觉、布局与入口形态；阅读页保持用户修改版不动；不接后端逻辑、不改持久化/schema |
| 用户决定 | ① 桌面端“我的”入口按原型改为 4 项侧栏 + 顶栏头像账户菜单，窄屏/移动端保留 5 项；② 发现/订阅/书源管理三页双栏布局先制作原型供决定，确认前不改三页列结构；③ 首页按助手建议重排视觉，保留设置目标/阅读记录/推荐源切换为次级入口，不伪造未落地统计指标 |

## 1. 背景与目标

对照纸墨原型 v9 与当前 `apps/reader-slice` 后，用户确认桌面导航与首页先按原型对齐；发现/订阅/书源三页的双栏结构先出方案 A 原型，待用户拍板后再改代码。本轮同步把两项决定写入设计文档，避免后续实现口径漂移。

## 2. 已实施项

### 2.1 文档同步

- **`XY-ARCH-008 v1.0` §4.2**：新增“桌面端「我的」入口形态（2026-12-26 纸墨原型对齐确认）”——Rail/侧栏仅保留书架/发现/订阅/首页 4 个阅读目的地，第 5 个“我的”由顶栏头像账户菜单承载 9 个入口（书源管理/规则/字典规则/设置/备份/外观/缓存/诊断/应用信息）；窄屏/移动保留第 5 项；`TopDestination::Settings=4`、`Route::Maintenance` 与跨断点状态不变，只变入口形态，复用既有 Route/回调。§11.1 增补说明并追加变更记录。
- **`XY-DESIGN-005 v1.0`**：§1.3 后新增桌面/窄屏“我的”入口确认说明；§2.1 P5 行后新增“2026-12-26 双栏原型待确认”，指向 `docs/design/ui-prototype-paper-ink-dualpane-v1.html` 方案 A，明确确认前不改发现/订阅/书源三页列结构；变更记录追加行。

### 2.2 桌面导航与账户菜单

- **`components/AppNavigation.slint`**：Rail/侧栏分支删除 `NavEntryRail { label: "我的" }`，只保留书架/发现/订阅/首页 4 项；Compact 底部导航保留 5 项（含“我的”）；同步组件头注释。
- **`ui/app.slint` 账户菜单**：浮层调整为 300×456、`x: root.width - 328px; y: 58px`；移除“我的/本机读者·本地数据”标题头；改为 9 个 `AccountMenuItem`（第 3 项后分隔线）：
  - 书源管理 → `SearchUi.open-sources()`；规则 → `RuleUi.open-rules(0)`；字典规则 → `RuleUi.open-rules(2)`；
  - 设置/备份/外观/缓存/诊断/应用信息 → `MaintenanceUi.open-maintenance()`；点击后先置 `account-menu-open=false`（收起浮层）。
  - 已知边界：后 6 项共用现有合并的“设置与维护”页，暂无独立设置/关于页，这是复用既有 Route、不新增页面的折中。

### 2.3 首页改版（纸墨原型 v9 结构）

- **`ui/pages/HomePage.slint`** 重写：
  - 新增 `HomeListRow`（62px 小封面+标题+副标题+箭头，支持 `muted-row`）、`HomeStatCard`（136px，7 根装饰柱形底纹，不表示真实趋势）、`HomeRecommendCard`（168px，上 92px `cover-spine-color(item.index)` 封面块+标题/副标题）、`HomeLink`（次级文字入口）。
  - 双栏条件为 `root.width >= 900px`，左/右列 54%/46%、间距 18。
  - 左列：继续阅读白纸卡（有 recent 高 184，`CONTINUE READING`、标题/副标题、分隔线、“继续阅读”“查看书架”，空态高 168）；三格统计卡（今日阅读=`today`；阅读目标=`goal-summary`+`goal-progress`，点击展开目标编辑表单；数据概览=`stats`）；最近阅读标题 + 记录数>0 时“全部记录 ›”，recent 行放 `PaperPanel`，records 仅在非空时显示。
  - 右列：本地读者深绿卡高 136（3 个胶囊：最近 N 本/推荐 N 本/本地数据）；今日一句卡高 108（“阅读签”暖色胶囊+引文+署名）；编辑推荐标题 + 去发现 ›；次级入口 `source-label · 切换`（cycle source）与“刷新”；推荐卡 2 列网格。
  - 全部使用 `Theme` Token，无硬编码颜色/字号。
  - 修复首版实机发现的标题副标题被下一卡片裁切：顶部标题区高度 48→62px。
- **`src/bindings/home.rs`**：`home_today` 由 `"今日阅读 {} · {} 字"` 改为 `"{} · {} 字"`，避免与统计卡标题“今日阅读”重复；未改接口字段。

### 2.4 双栏方案 A 原型（仅原型，未改代码）

- 新建单文件自包含 HTML `docs/design/ui-prototype-paper-ink-dualpane-v1.html`，沿用纸墨令牌/侧栏/顶栏/字体体系，内置 3 个视图：
  - **发现**：左侧来源列表（搜索框、全部/示例/在线 chips、3 个来源卡片含 6/8 分类胶囊/停用态/选中态）；右侧选中源详情（来源信息三格、8 个分类卡片网格、分类书单 3 本书）。
  - **订阅**：左侧订阅源列表（全部/未读/失败 chips、4 个源卡片含未读数/失败/已读）；右侧文章列表（源标题/RSS URL/更新频率/未读数、刷新/更多、全部/未读/已读 chips、3 篇文章卡片）。
  - **书源管理**：左侧书源列表（搜索框、全部/已启用/已停用、5 个书源卡片带开关，旧站快照关闭）；右侧选中书源详情（已启用胶囊、规则校验 5 状态、基本设置表单：名称/分组/地址/备注、发现分类开关、重置/保存修改）。
  - “书架/首页”显示“沿用现行纸墨原型”，`go('sources')` 可从发现页“管理书源”或脚本切换。
- 用 Chromium+Playwright 以 1280×800 渲染，控制台零错误，截图归档至 `docs/test/evidence/ui-dualpane-prototype-20261226/`（`dual-discover.png`、`dual-subscription.png`、`dual-sources.png`）。

## 3. 验证结果

| 项 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`app.slint=668 行；errors=0 warnings=0`（上限 760） |
| `cargo check` / `cargo build` | 通过（`cargo build` 首次受并行会话 `crates/xy-text` 临时 WIP 影响失败，其修复后重试 `Finished dev profile`） |
| `cargo test` | `apps/reader-slice`：20 passed，0 failed |
| 1280×800 实机 | 书架：侧栏 4 项生效；首页：双栏结构、标题不再裁切、空态与 3 张推荐卡正常；头像菜单：9 项+分隔线展开正常，“书源管理”跳转成功且菜单自动收起 |
| 720×520 最小尺寸 | 首页单列可滚动，卡片无重叠/溢出裁切 |
| 证据目录 | `docs/test/evidence/ui-prototype-align-20261226/`（`home-1280x800.png`、`account-menu-1280x800.png`、`home-720x520.png`）；双栏原型证据 `docs/test/evidence/ui-dualpane-prototype-20261226/` |

## 4. 未完成 / 待确认

1. **双栏方案 A 待用户决定**：发现/订阅/书源管理三页是否改用该双栏布局；确认前不改这三页代码列结构（仍为规范双栏版，与原型旧单栏稿不同）。
2. **桌面账户菜单后 6 项共用“设置与维护”页**：若需完全对应原型的独立设置/备份/外观/缓存/诊断/应用信息入口，需另行确认是否新增独立页面/切片。
3. **首页/全站既有视觉差异未在本轮处理**：全站字符图标→线性图标、书架分组胶囊→下划线页签、书架卡片进度/状态/时间字段、发现/订阅/书源/规则视觉贴原型（等双栏确认）、搜索历史/工具按钮、首页缺失统计指标的数据切片（本周、累计读完、连续天数、进度百分比等）、收藏/书源分组管理/调试书源页面。
4. **Compact 底部 5 项导航**：代码已保留，但桌面切片窗口最小宽度 720 未触发 Compact 形态，需在 Android/移动端验收时复验；本轮 720×520 实机验证的是窄宽单列首页布局。
5. 首页“全部记录 ›”暂映射 `open-home-book-detail(0)`（仅 records>0 显示），待有独立记录页后替换。

## 5. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-26 | 首版：记录桌面导航/账户菜单/首页改版、双栏方案 A 原型、验证结果与待确认项 |