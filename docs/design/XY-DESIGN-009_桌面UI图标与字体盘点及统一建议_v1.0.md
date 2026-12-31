# XY-DESIGN-009 桌面 UI 图标与字体盘点及统一建议

- 文档编号：`XY-DESIGN-009`
- 版本：`v1.1`（2027-01-01 按外部评审与源码复核修订口径、补齐 tint/固定高度/字重清单并拆分实施批次）
- 日期：2027-01-01
- 状态：**只读盘点 · 待确认 · 未实施**（不修改现有代码、原型和既有规范）
- 盘点范围：`apps/reader-desktop/ui` 下全部 `.slint` 文件（58 个），重点为当前 Windows 桌面端界面
- 关联文档：`XY-DESIGN-005`（§15 页面改版用户确认决策）、`XY-PLAN-034`（§9 用户确认记录）、`docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`（WIN-002）

---

## 1. 结论摘要

1. **设置入口现状**：左侧导航只有书架、发现、订阅、首页 4 个目的地 + 底部主题切换，没有独立“设置”导航项；`读` 是顶栏右上角的“我的”头像按钮（`components/AppTopBar.slint:73-81`），点击后在账号菜单中才有 `⚙ 设置`（`app.slint:728`）。因此“把设置从读字图标换一个”建议统一为 **`⚙` 齿轮**：在 72px 导航底部固定设置项，或把顶栏 `读` 头像直接替换为 `⚙`；`读` 仅保留为品牌/首页装饰，不再承担功能入口。
2. **图标不是一套体系，而是多套混用**：`PaperIcon` 矢量图标（40 个 glyph，但实际只有 37 个不同图形）+ 文本/Unicode 符号图标 + 中文单字徽标 + 按钮文字内嵌符号 + 5 个未注册 `PaperIcon` 路径（空白）+ 1 个文本缺字符号 `⏸` + 未建应用图标资源。52 处 `PaperIcon` 均显式传入 `tint`（17 种表达式），但浅色主题下 `Theme.muted` 在 `surface-tint`/`accent-soft` 上的对比度仅 `2.89/2.98:1`，低于非文本图标 `3:1` 目标。
3. **字体统一性问题比表面更大**：15 个字号 Token 之外，还有 565 个 `Text` 中 **204 个未写 `font-family`**（回退系统默认字体）、**29 个 `LineEdit` 全部未接入字体/颜色主题**、3 个 `TextEdit` 全部未设颜色（其中 1 个连字族/字号也未设）；另有 2 处 `17px` 字面量属于阅读正文默认字号、6 种字距和 **17 种字重写法（3 个字面值 + 14 种条件/参数表达式，共 228 处）**。全部 565 个 `Text` 均显式设置了 `color`，颜色体系本身已 Token 化；颜色/字族/缩放的真正缺口在标准输入控件。
4. **Windows 缺字风险仍在**：WIN-002 已记录 `Noto Sans CJK SC` 缺少大量符号字形、Windows 下无有效逐字符回退；当前大量按钮文字直接拼 `▶ ⏸ ■ ● ✓ ‹ › ☰ ▦` 等符号，存在再次出现方框缺字的风险。
5. **固定高度文本容器存在缩放裁切风险**：同时使用字面 `height: Npx` 与 `Theme.font-*` 的 `Text` 共 **140 个**，其中高度 `≤16px` 的 **35 个**（`16px` 33 个、`14px` 2 个），在 `115%` `font-scale` 下已无垂直余量。
6. **应用图标缺失**：`apps/reader-desktop` 下无 `.ico / .png / .svg / .icns` 文件，`build.rs` 只编译 Slint，未嵌入 Windows exe / 窗口 / 任务栏图标。

---

## 2. 盘点方法与口径

- 统计来源：`apps/reader-desktop/ui/**/*.slint` 全量静态扫描 + 关键组件人工核对；统计脚本见附录 §7，可复现下表全部计数。
- 统计口径：
  - `Text` 按组件块（`\bText\s*\{` 起、花括号配对）计数，共 565 个（含 1 个 `RuleLabel inherits Text` 派生组件）；其中 204 个块内未出现 `font-family:`；全部 565 个块内均出现 `color:`；
  - `font-family` 按全组件赋值计数（含 `Text`、`TextInput`、`TextEdit` 等所有组件），共 **368 处**；`Text` 内 361 处、`Text` 外 7 处。4.1 同时给出两个口径，避免混算；
  - 字号按 `font-size:` 赋值计数，共 576 处、23 种写法（15 个 `Theme.font-*` Token + 8 类字面量/条件/参数透传）；
  - 字重按 `font-weight:` 赋值统计：共 228 处、17 种写法（3 个字面值 + 14 种条件/参数表达式）；大量普通正文省略 `font-weight`，走默认 400，不计入 228；
  - 图标按 `glyph:` / `icon:` 字面量、动态三元表达式、`PaperIcon` 路径表和 `Text` 中的符号字符四路交叉统计；`PaperIcon` 调用按 `\bPaperIcon\s*\{` 组件块计数，共 52 处；
  - 固定高度 `Text` 指同一 `Text` 块内同时存在字面 `height: Npx;` 与 `font-size: Theme.font-*;`，共 140 个；
  - 输入控件按 `LineEdit` / `TextEdit` / `TextInput` 组件块统计。
- 本文只列现状与建议，**不代表任何改动已实施**。

---

## 3. 图标体系盘点

### 3.1 矢量基础组件 `PaperIcon`

位置：`components/PaperIcon.slint`。

- 统一 24×24 viewbox 的 `Path` 图标；
- 描边 `stroke-width: 1.8px`，`stroke-line-cap: round`，`stroke-line-join: round`，无填充；
- 默认 `icon-size: 18px`，`tint: Theme.ink-secondary`；
- 注册 glyph 共 **40 个**，但其中 3 组路径完全相同，**实际只有 37 种图形**（见 3.3）。

### 3.2 全部 40 个已注册 glyph 与当前用途

| # | glyph | 当前用途（源码出现） | 备注 |
|---:|---|---|---|
| 1 | `!` | 加载失败/警告空态：`DiscoverPanels.slint:385,391`、`SubscriptionPanels.slint:578,583`、`ExploreBooksPage.slint:128,133` | 三角形感叹号 |
| 2 | `§` | 规则中心：`BookshelfPage.slint:649` | 单一用途 |
| 3 | `¶` | 重新分段：`ReaderPage.slint:1082` | 单一用途 |
| 4 | `×` | 关闭/清空/删除：`ReaderCacheSheet.slint:173`、`ReaderLogSheet.slint:162`、`ReaderSearchSheet.slint:213`、`ReaderSettingsSheet.slint:401`、`BookshelfPage.slint:615`、`ReaderPage.slint:1068,1122` | 同时有文本 `×` 重复实现，见 3.6 |
| 5 | `…` | 加载中空态：`DiscoverPanels.slint:385`、`SubscriptionPanels.slint:578`、`ExploreBooksPage.slint:128` | 与 `⋯` 路径完全相同，但语义是“加载中” |
| 6 | `‹` | 阅读设置返回：`ReaderSettingsSheet.slint:373`、`ReaderPage.slint:945` | 左侧翻页/返回 |
| 7 | `›` | 进入/下一页：`ReaderFontSettings.slint:295`、`ReaderSettingsSheet.slint:55`、`HomePage.slint:78`、`ReaderPage.slint:999`、`SearchPage.slint:203`、`DiscoverPanels.slint:205` | 同时用于展开/收起切换（`⌃/›`） |
| 8 | `←` | 返回：`SourcePanels.slint:386`、`MaintenancePage.slint:69`、`ReaderPage.slint:764`、`RulePage.slint:345`、`SearchPage.slint:81`、`SourcePage.slint:93`、`SubscriptionArticlesPage.slint:47`、`SubscriptionReaderPage.slint:36`、`SubscriptionResourcePage.slint:65`、`SubscriptionStagePage.slint:116` | 同时有 `← 搜索 / ← 书架` 等文字内嵌写法，见 3.6 |
| 9 | `↕` | 阅读设置“翻页模式”：`ReaderSettingsSheet.slint:446` | 单一用途 |
| 10 | `↗` | 阅读页外链/在浏览器打开：`ReaderPage.slint:835` | 单一用途 |
| 11 | `↻` | 刷新：`DiscoverPanels.slint:200`、`SubscriptionPanels.slint:489`、`ExploreBooksPage.slint:70`、`ReaderPage.slint:1077` | 同时有文本 `↻` 重复实现，见 3.6 |
| 12 | `⇄` | 换源：`ReaderPage.slint:1076` | 单一用途 |
| 13 | `⇧` | 置顶/添加/备份：`app.slint:729`、`BookshelfPage.slint:613,646`、`DiscoverPanels.slint:195` | 语义过多（见 3.8） |
| 14 | `⇩` | 离线缓存/置顶状态：`ReaderPage.slint:1079`、`DiscoverPanels.slint:195` | 语义混用 |
| 15 | `−` | 阅读排版/缓存步进减少：`ReaderLayoutSettings.slint:206` | 同时有文本 `−`、`进度 −`、`− 64`，见 3.6 |
| 16 | `≋` | 订阅导航/订阅源标识：`AppNavigation.slint:175,237`、`SubscriptionPanels.slint:228,449,469` | 单一用途 |
| 17 | `≡` | 阅读设置“排版”、日志：`ReaderSettingsSheet.slint:436`、`ReaderPage.slint:1083` | 与 `▣` 路径完全相同 |
| 18 | `⋮` | 更多/菜单：`BookshelfPage.slint:457`、`ReaderPage.slint:797,1361,1542` | 纵向三点 |
| 19 | `⋯` | 更多/菜单：`SourcePanels.slint:438`、`SubscriptionPanels.slint:192,496`、`DiscoverPage.slint:170` | 与 `…` 路径完全相同 |
| 20 | `⌂` | 首页导航：`AppNavigation.slint:176,238` | 单一用途 |
| 21 | `⌃` | 展开状态：`DiscoverPanels.slint:205` | 与 `⌄/›` 混用为展开状态 |
| 22 | `⌄` | 收起/分类下拉：`DiscoverPanels.slint:580`、`ReaderPage.slint:871` | 单一用途为主 |
| 23 | `⌕` | 搜索：`SearchPage.slint:105`、`ReaderPage.slint:1015`、`ReaderSearchSheet.slint:236`、`BookshelfPage.slint:453`、`DiscoverPanels.slint:65`、`SourcePanels.slint:257` | 单一用途 |
| 24 | `ⓘ` | 应用信息/关于：`app.slint:733` | 单一用途 |
| 25 | `▣` | 字典规则：`app.slint:726` | 与 `≡` 路径完全相同 |
| 26 | `▤` | 书架导航、查看详情、书源管理、空态封面：`AppNavigation.slint:173,235`、`BookshelfPage.slint:611`、`BookshelfPage.slint:512`、`DiscoverPanels.slint:632`、`app.slint:724` | 语义过多（见 3.8） |
| 27 | `▦` | 网格视图/缓存/分组管理：`app.slint:731`、`BookshelfPage.slint:644`、`DiscoverPanels.slint:651` | 与文本 `▦` 重复实现 |
| 28 | `▶` | 内容播放：`SubscriptionStagePage.slint:195` | 仅描边不填充 |
| 29 | `◈` | 发现源选中/空态、书源管理、诊断：`DiscoverPanels.slint:148,506`、`BookshelfPage.slint:648`、`app.slint:732` | 与 `◎` 路径完全相同；语义过多 |
| 30 | `◉` | 底部导航“我的”（Compact）：`AppNavigation.slint:177` | 桌面导航无此项 |
| 31 | `◎` | 发现导航、精确搜索、空态、资源/书单：`AppNavigation.slint:174,236`、`SearchPage.slint:85`、`ContentCards.slint:154`、`DiscoverPanels.slint:391,651`、`SubscriptionPanels.slint:591`、`ExploreBooksPage.slint:141`、`SubscriptionResourcePage.slint:105` | 与 `◈` 路径完全相同；语义过多 |
| 32 | `◐` | 外观/阅读主题：`app.slint:730`、`ReaderSettingsSheet.slint:426` | 单一用途 |
| 33 | `☀` | 切换浅色/明亮：`AppNavigation.slint:247,256` | 主题切换 |
| 34 | `☰` | 目录/规则/书架管理/分组筛选/列表视图：`ReaderPage.slint:1021,1384`、`SearchPage.slint:90`、`BookshelfPage.slint:645`、`app.slint:725` | 与文本 `☰` 重复实现 |
| 35 | `☾` | 切换深色：`AppNavigation.slint:247,256` | 主题切换 |
| 36 | `⚙` | 设置：`ReaderPage.slint:1026,1370`、`app.slint:728` | 设置入口现状不统一，见 5.1 |
| 37 | `⚲` | 听书：`ReaderPage.slint:1493` | 单一用途 |
| 38 | `✎` | 编辑发现源：`DiscoverPanels.slint:199` | 单一用途 |
| 39 | `✓` | 确认/选中：`ReaderSettingsSheet.slint:100`、`ReaderSourceGroupSheet.slint:102,159,265,319`、`ReaderSourceOptionSheet.slint:41`、`SubscriptionPanels.slint:234`、`ReaderPage.slint:1570,1586,1602,1618`、`SourcePanels.slint:112` | 同时有文本 `✓` 重复实现，见 3.6 |
| 40 | `✦` | 替换净化：`ReaderPage.slint:1078` | 单一用途 |

### 3.3 路径完全重复的 glyph（40 个 glyph → 37 种图形）

| glyph 组 | 路径位置 | 实际用途冲突 |
|---|---|---|
| `…` / `⋯` | `PaperIcon.slint:27` / `:41` | 前者是“加载中”，后者是“更多菜单”，视觉无区分 |
| `≡` / `▣` | `PaperIcon.slint:39` / `:46` | 前者是“排版/日志”，后者是“字典规则” |
| `◈` / `◎` | `PaperIcon.slint:50` / `:51` | 前者是“书源/发现源/诊断”，后者是“发现/资源/搜索/空态” |

另：`☰`（`:54`）与 `≡/▣` 都是三横线，仅第三横线长度不同，视觉上高度相似。

### 3.4 动态 glyph 分支（全部）

| 位置 | 表达式 | 结果 |
|---|---|---|
| `components/AppNavigation.slint:37,51,97` | `root.icon` | 传入导航图标（`▤/◎/≋/⌂/◉`） |
| `components/AppNavigation.slint:247,256` | `root.theme-dark ? "☀" : "☾"` | 主题切换 |
| `components/AppTopBar.slint:117` | `root.glyph` | 账号菜单图标 |
| `components/ContentCards.slint:183` | `root.glyph` | 空态图标默认 `◎` |
| `components/DiscoverPanels.slint:109` | `root.glyph` | 空态图标 |
| `components/DiscoverPanels.slint:195` | `root.entry.is-pinned ? "⇩" : "⇧"` | 置顶状态 |
| `components/DiscoverPanels.slint:205` | `root.expanded ? "⌃" : "›"` | 展开/收起 |
| `components/PaperControls.slint:89` | `root.glyph` | 通用图标按钮 |
| `components/ReaderSettingsSheet.slint:45` | `root.glyph` | 设置菜单行 |
| `pages/BookshelfPage.slint:56` | `root.glyph` | 书架菜单项 |
| `pages/ReaderPage.slint:74,108` | `root.glyph` | 阅读页操作/菜单行 |
| `pages/ReaderPage.slint:1081` | `root.bookmarked-current ? "★" : "☆"` | **未注册路径，显示空白** |

### 3.5 缺路径 glyph 与缺字文本符号（5 + 1，性质不同）

#### 3.5.1 已调用但未注册 `PaperIcon` 路径的 glyph（5 个）

| glyph | 位置 | 结果 | 修复方向 |
|---|---|---|---|
| `存` | `components/ReaderSettingsSheet.slint:451` | 只排除了 `字/文`，`存` 走 `PaperIcon`，无匹配路径 → 空白 32×32 图标位 | 补矢量路径（缓存/存储）或改用已注册 `⇩`/新增数据库图标 |
| `▸` | `pages/BookshelfPage.slint:610` | 上下文菜单“打开”图标空白 | 补矢量路径或改用 `›`/`▶` |
| `ℹ` | `pages/BookshelfPage.slint:612` | 上下文菜单“书籍信息”图标空白 | 补矢量路径或统一用 `ⓘ` |
| `★` | `pages/ReaderPage.slint:1081` | 阅读菜单“移除书签”图标空白 | 补实心书签路径 |
| `☆` | `pages/ReaderPage.slint:1081` | 阅读菜单“添加书签”图标空白 | 补空心书签路径 |

#### 3.5.2 以文本渲染、存在缺字风险的符号（1 个）

| 符号 | 位置 | 结果 | 修复方向 |
|---|---|---|---|
| `⏸` | `pages/ReaderPage.slint:1381` | 非 `PaperIcon`，以 `Text` 文本渲染；暂停时缺少字体符号风险（WIN-002） | 补 `⏸`/暂停矢量路径并改用 `PaperIcon`，不是往 `PaperIcon` 路径表加一个 Unicode 字符 |

另：`SourcePanels.slint:112` 的 `mark` 属性返回 `"✓" / "部分" / "—"`，是状态文字而非 `PaperIcon`；`—` 也不在 `PaperIcon` 路径表中（如作为图标使用会空白，当前按文字显示）。

> 口径说明：P0 的“缺字/空白修复”包含上述 **5 个未注册 `PaperIcon` 路径 + 1 个文本符号 `⏸`**；两者修法不同（补路径表 vs 文本改矢量），不合并表述为“6 个未注册 glyph”。

### 3.6 文本/单字/符号图标完整清单

#### 3.6.1 品牌与单字

| 位置 | 内容 | 性质 | 建议 |
|---|---|---|---|
| `AppNavigation.slint:142` | `阅` | 品牌印章 `BrandSeal` | 保留为品牌字标（可继续用 `font-serif`） |
| `HomePage.slint:362` | `阅` | 首页书封装饰字 | 保留为装饰字 |
| `HomePage.slint:441,461,491` | `阅` / `记` / `读` | 首页功能徽章 | 若为功能入口建议矢量；若为编辑装饰可保留但统一字牌规则 |
| `SearchPage.slint:194` | `阅` | 搜索结果占位封面 | 保留为封面占位字 |
| `SearchPage.slint:215` | `?` | 搜索空态装饰 | 建议改 `⌕` 或统一空态图标 |
| `AppTopBar.slint:74` | `读` | “我的”头像按钮 | **建议替换为 `⚙`（设置）或独立菜单图标，`读` 退出功能入口** |
| `ReaderSettingsSheet.slint:431,441` | `字` / `文` | 阅读设置“字体/简繁”图标 | 与矢量图标混排；建议全矢量或统一字牌 |
| `ReaderSettingsSheet.slint:451` | `存` | “缓存”图标 | 未注册，当前空白，必须修复 |
| `HomePage.slint:187`、`BookshelfPage.slint:213` | `星阅` | 装饰性刊名 | 属文字品牌，不是图标 |

#### 3.6.2 独立 `Text` 渲染的符号图标（非按钮 label）

| 位置 | 符号 | 用途 | 备注 |
|---|---|---|---|
| `ContentCards.slint:245` | `☰` / `▦` | 列表/网格视图切换 | `PaperIcon` 已支持却用文本 |
| `SearchPage.slint:23` | `✓ ` 前缀 | 搜索分组选中 | 文本拼接 |
| `SearchPage.slint:116` | `×` | 清空搜索 | `PaperIcon` 已支持却用文本 |
| `BookshelfPage.slint:252,307` | `✓` | 书架选择态 | 文本渲染 |
| `ReaderCacheSheet.slint:82,88`、`ReaderCacheSettings.slint:53,61` | `−` / `+` | 缓存步进 | `−` 已有矢量；`+` 未注册 |
| `ReaderFontSettings.slint:286`、`ReaderLayoutSettings.slint:225` | `+` | 字号/增量控制 | 文本渲染 |
| `ReaderPage.slint:1381` | `↻` / `⏸` | 换源校验运行/暂停 | 文本渲染，`⏸` 未注册 |
| `ReaderText.slint:270` 等 | `查词/复制` | 选词操作条文字 | 非图标，仅记录 |

#### 3.6.3 按钮/标签文字内嵌的符号（完整）

| 位置 | 文本 | 类别 |
|---|---|---|
| `page_ui.slint:112`、`BookDetailPage.slint:7` | `← 搜索` | 返回箭头 |
| `BookGroupsPage.slint:49`、`BookmarksPage.slint:44`、`ImportPage.slint:44` | `← 书架` | 返回箭头 |
| `ExploreBooksPage.slint:52` | `← 发现` | 返回箭头 |
| `ReaderFontSettings.slint:241` | `‹ 字体列表` | 返回箭头 |
| `ReaderFontSettings.slint:407` | `‹ 字体` | 返回箭头 |
| `ReaderFontSettings.slint:199` | `详情 ›` | 进入箭头 |
| `HomePage.slint:432` | `全部记录 ›` | 进入箭头 |
| `HomePage.slint:547` | `去发现 ›` | 进入箭头 |
| `SearchSessionBar.slint:39` | `▶ 继续搜索` | 播放符号 |
| `SearchSessionBar.slint:43` | `⏸ 暂停` | 暂停符号 |
| `SearchSessionBar.slint:50` | `■ 停止` | 停止符号 |
| `SearchPage.slint:65` | `▶ 继续`、`⏸ 暂停`、`▶ 开始搜索`、`▶ 重新搜索` | 播放控制符号 |
| `SubscriptionStagePage.slint:30` | `进度 −` | 减号 |
| `StorageSettingsPanel.slint:71`、`:75` | `− 64`、`+ 64` | 加减号 |
| `MaintenancePage.slint:202,207,212` | `跟随系统 ✓`、`浅色 ✓`、`深色 ✓` | 选中勾 |
| `MaintenancePage.slint:228,233,238` | `小 90% ✓`、`标准 100% ✓`、`大 115% ✓` | 选中勾 |
| `MaintenancePage.slint:253` | `已开启 ✓` | 选中勾 |
| `MaintenancePage.slint:268,272` | `舒适 ✓`、`紧凑 ✓` | 选中勾 |
| `NetworkSettingsCard.slint:55,59,63` | `跟随系统 ✓`、`直连 ✓`、`手动代理 ✓` | 选中勾 |
| `RulePage.slint:373,377,381` | `● 替换净化`、`● TXT 目录规则`、`● 字典规则` | 选中圆点 |
| `BookmarksPage.slint:117`、`ReaderPage.slint:1201,1213` | 说明文案中的 `⋮` | 属于正文提示，不是功能图标，建议保持文字或统一转成外链说明 |

> 风险：WIN-002 已记录 `Noto Sans CJK SC` 缺符号字形，Windows 下曾出现方框缺字（`docs/test/evidence/windows-real-machine-20261228/01_issue_register.md:46-66`）。本节（3.6.3）与 3.6.2 中的 `▶ ⏸ ■ ● ✓ ‹ › ☰ ▦` 已在 WIN-002 同类符号范围或高风险集合中，列为 **P0 必修**；其余 `←`、`×`、`−`、`+`、`›` 等虽在旧真机截图中部分正常，仍应在 P1 全部改为 `PaperIcon` + 文本组合，不依赖系统字体回退。

### 3.7 图标尺寸与按钮容器盘点

- `PaperIcon.icon-size` 实际使用 **8 档**：`12px`（`ReaderSettingsSheet:101` 勾选）、`14px`（多处菜单/开关）、`15px`（`DiscoverPanels:110`）、`16px`（`BookshelfPage:56`、`DiscoverPanels:65`）、`18px`（默认，按钮/菜单/搜索）、`20px`（导航/阅读坞/空态/卡片）、`22px`（ReaderPage 标题/关闭）、`24px`（`BookshelfPage:512` 封面占位）。
- `PaperIconButton` 共 **38 处**：
  - `size` 取值：`32`（`ExploreBooksPage:69`）、`34`（`DiscoverPage:172`、`SubscriptionPanels:491,498`、`SourcePanels:388,440`）、`36`（`SubscriptionStagePage:118`、`SubscriptionResourcePage:67`、`SubscriptionArticlesPage:49`、`SourcePage:93`、`SubscriptionPanels:194`）、默认 `38`（其余）；
  - 圆角固定 `12px`、内部 `PaperIcon` 固定 `18px`（`PaperControls.slint:74-93`），小尺寸按钮会出现图标偏大。
- 其他自定义图标容器尺寸：
  - 视图切换 `30×30`（`ContentCards.slint:235-236`）；
  - 顶栏头像 `34×34`（`AppTopBar.slint:62-64`）；
  - 空态图标容器 `42×42`（`ContentCards.slint:171-172`）；
  - 阅读页操作圆按钮 `46×46`（`ReaderPage.slint:63-64`）；
  - 阅读菜单图标底 `32×32`（`ReaderPage.slint:102`、`ReaderSettingsSheet.slint:35`）。

### 3.8 语义重复/混用清单

| glyph | 同时承担的含义 |
|---|---|
| `▤` | 书架导航、查看详情、书源管理、空态占位封面、规则列表（`▣`） |
| `◎` | 发现导航、精确搜索、搜索空态、资源/书单空态、内容卡片默认图标 |
| `◈` | 发现源选中、未选源引导、书源管理、诊断 |
| `☰` | 阅读目录、搜索分组、规则管理、书架管理、分组筛选、列表视图 |
| `⋮` / `⋯` / `…` | 菜单/更多/加载中三种概念，其中 `⋯` 与 `…` 同形 |
| `⇧` / `⇩` | 置顶、取消置顶、添加书籍、备份、离线缓存 |

### 3.9 应用图标缺失与落地约束

- 现状：`apps/reader-desktop` 目录下没有 `.ico / .png / .svg / .icns` 图标资源；`apps/reader-desktop/build.rs` 仅执行 `slint_build::compile("ui/app.slint")`，`Cargo.toml` 的 `[build-dependencies]` 只有 `slint-build = "=1.19.1"`，未嵌入 Windows 图标资源；当前不存在 exe 图标、窗口图标、任务栏固定图标资源方案。
- 资源规格建议：
  - 源文件：1024×1024 透明底 PNG/SVG 母版，复用品牌“阅”字或星阅图形标识（小尺寸下保留单字轮廓，不叠加细线装饰）；
  - Windows `.ico` 至少包含 `16 / 20 / 24 / 32 / 48 / 64 / 128 / 256` 八个尺寸（256 使用 PNG 压缩帧）；
  - 运行时窗口图标可用 256×256 透明 PNG（或由同一母版导出）。
- Windows exe 资源嵌入方向：
  - 方案 A（常规）：引入 Windows-only build-dependency（`embed-resource` 或 `winres`/`winresource`），在 `build.rs` 中生成/编译 `.rc`，嵌入 `IDI_ICON1 ICON "assets/icon.ico"` 及版本信息；
  - 方案 B（不新增依赖）：`build.rs` 在 `target_os = "windows"` 下调用工具链 `rc.exe` 生成 `.res` 并交给链接器；实现更脆弱、依赖构建机工具链路径，不推荐作为首选；
  - 约束：项目此前存在“不新增依赖 / 不改 `Cargo.lock`”的约束（见 WIN-002 修复边界），采用方案 A 前必须先确认是否允许新增构建依赖并更新锁文件；本文只给方向，不改 `Cargo.toml`。
- 窗口/任务栏运行时图标：
  - 已核实本项目锁定的 `slint = 1.19.1` 中 `Window` 内置 `in property <image> icon;`（`i-slint-compiler-1.19.1/builtin_elements.rs:2285-2286`，本机 cargo 缓存源码），可直接在根 `Window` 绑定 `icon: @image-url("assets/icon-256.png")`，无需 Win32 `WM_SETICON` 或新增依赖；
  - exe 资源图标负责资源管理器/任务栏固定项，`Window.icon` 负责窗口标题栏与运行时切换，两者应同时配置、同源导出。

### 3.10 图标 `tint` 与主题映射

- `PaperIcon` 默认 `tint: Theme.ink-secondary`，但全 UI **52 处 `PaperIcon` 调用全部显式传入 `tint`（无一处走默认）**，共 **17 种表达式**；说明颜色由各调用点自行决定，缺少统一映射规则。
- 按表达式汇总（共 52 处）：

| tint 表达式 | 次数 | 典型场景 |
|---|---:|---|
| `Theme.muted` | 9 | 顶栏账号图标、搜索框、空态、书架/首页菜单项、上下文菜单 |
| `root.reader-fg` | 9 | 阅读页顶栏返回/菜单、底栏搜索/目录/设置、弹层关闭等 |
| `root.muted` | 6 | 阅读设置/缓存/搜索/日志浮层中的弱化图标、关闭/箭头 |
| `root.panel` | 5 | 阅读主题/书源分组/来源选项的勾选态（面板反白） |
| `root.fg` | 4 | 阅读设置行、步进按钮、返回/关闭 |
| `root.reader-accent` | 4 | 阅读菜单选中态勾选、听书置顶态 |
| `root.active ? Theme.accent : Theme.ink-secondary` | 3 | 左侧/底部导航项（`AppNavigation.slint:37,51,97`） |
| `Theme.accent` | 2 | 订阅源图标、书架空态封面 |
| `root.reader-muted` | 2 | 阅读页外链“在浏览器打开”、章节下拉 |
| `root.selected ? Theme.surface : Theme.accent` | 1 | 发现源选中态（`DiscoverPanels.slint:145`） |
| `root.primary ? Theme.surface : root.active ? Theme.accent : Theme.ink-secondary` | 1 | `PaperIconButton` 主/激活/常规三态（`PaperControls.slint:86`） |
| `root.swatch-bg`、`root.active ? root.panel : root.fg`、`root.active ? Theme.reader-swatch-light : root.accent`、`root.switch-group-active ? root.reader-accent : root.reader-fg`、`item.pinned ? root.reader-accent : root.reader-muted`、`Theme.content-stage-ink` | 各 1 | 阅读配色勾选、菜单激活/当前分组/置顶、订阅舞台播放图标 |

> 说明：`root.fg / root.muted / root.panel / root.accent` 在阅读相关浮层中实际绑定 `Theme.reader-fg(theme-index) / reader-muted / reader-panel / reader-accent`；`Theme.content-stage-ink` 用于视频暗色舞台。语义色来源可归为四组：全局 `Theme.*`、`PaperIconButton` 状态色、阅读四主题色、订阅舞台反白色。

- **浅色/深色对比度核验**（WCAG 相对亮度，非文本 UI 图标按 `3:1` 作为最低目标）：

| 主题 | tint | `paper-bg` | `surface` | `surface-soft` | `surface-tint` | `accent-soft` |
|---|---|---:|---:|---:|---:|---:|
| 浅色 | `Theme.ink-secondary` | 6.38 | 6.96 | 6.22 | 5.68 | 5.86 |
| 浅色 | `Theme.muted` | 3.24 | 3.54 | 3.16 | **2.89** | **2.98** |
| 浅色 | `Theme.accent` | 6.52 | 7.12 | 6.36 | 5.81 | 5.99 |
| 深色 | `Theme.ink-secondary` | 9.42 | 8.60 | 7.63 | 6.75 | 5.94 |
| 深色 | `Theme.muted` | 5.62 | 5.13 | 4.55 | 4.03 | 3.54 |
| 深色 | `Theme.accent` | 8.32 | 7.59 | 6.74 | 5.96 | 5.25 |

- 结论：
  - 深色主题下三个全局图标色在所有底色上均 `≥3.54:1`，无对比度硬缺口；
  - 浅色主题下 `Theme.muted` 在 `surface-tint`（2.89）与 `accent-soft`（2.98）低于 3:1，在 `surface-soft`（3.16）仅勉强过线；`Theme.muted` 只应用于 `paper-bg` / `surface` 上的弱化图标，不要放在 `surface-tint` / `accent-soft` 上；
  - 阅读四主题（米白/护眼/墨夜/豆沙）在 `reader-panel` 上：`reader-fg` 8.55–14.37、`reader-muted` 4.26–6.18、`reader-accent` 5.84–8.38，均通过 3:1。
- 建议统一映射：
  - 默认/次级图标：`Theme.ink-secondary`；
  - 弱化图标：`Theme.muted`（仅限 `paper-bg`/`surface` 底，若需放在 `surface-tint`/`accent-soft` 改回 `ink-secondary`）；
  - 选中/强调：`Theme.accent`；
  - 强调底反白：`Theme.surface`；
  - 禁用态：建议新增独立 `Theme.disabled` Token（当前无专门禁用色，实施时确认）；
  - 阅读区域：只用 `reader-fg / reader-muted / reader-accent / reader-panel` 及其组合，不再混用全局 `Theme.*`。

---

## 4. 字体与文字样式盘点

### 4.1 字族定义

`theme.slint:51-52` 定义 `Theme.font-ui` 与 `Theme.font-serif`。按**全部组件**统计显式 `font-family:` 赋值共 **368 处**；按**组件范围**对账如下：

| 字族 | 全组件 | 其中 `Text` | 其中 `Text` 外 | 说明 |
|---|---:|---:|---:|---|
| `Theme.font-ui`（`"Noto Sans CJK SC"`） | 273 | 266 | 7 | 7 处为 `TextInput` 5 处（`DiscoverPanels:73`、`ReaderSearchSheet:253`、`SourcePanels:268`、`SourceRuleForm:49,80`）+ `TextEdit` 2 处（`SourceImportDialog:70`、`SourceRuleForm:110`） |
| `Theme.font-serif`（`"Noto Serif CJK SC"`） | 91 | 91 | 0 | 页面标题、书名、封面占位、编辑性标题 |
| 系统字体动态值（`""` 或三元表达式） | 4 | 4 | 0 | `ReaderFontSettings.slint:120,127`（`root.downloaded && !root.is-system ? Theme.font-serif : ""`）与 `ReaderFontDetail.slint:56,57`（`root.font.is-system ? "" : Theme.font-serif` / `""`）；属阅读字体选择器预览，不算 UI 字族混用 |
| **合计** | **368** | **361** | **7** | `Text` 内 361 = 266 + 91 + 4；全组件 368 = 273 + 91 + 4 |

> 口径对齐：v1.0 的 `4.1` 将全组件 `font-ui` 273、`font-serif` 91 与“系统字体 3+ 处（实际 4 处）”混写，导致与 `4.4` 的 `Text` 361 对不上；按 §7 脚本复核后，正确对账为 **全组件 368 = 273 + 91 + 4**，`Text` 内 **361 = 266 + 91 + 4**，`Text` 外 **7 = `TextInput` 5 + `TextEdit` 2**。

### 4.2 全部 15 个字号 Token（均 × `font-scale`）

| Token | 定义 | 基准 px | 使用次数 | 所在文件数 | 典型用途 |
|---|---|---:|---:|---:|---|
| `font-tiny` | `10px * font-scale` | 10 | 85 | 20 | 标签、角标、密集说明、元信息 |
| `font-micro` | `11px * font-scale` | 11 | 70 | 25 | 次要说明、行内提示、分组小标题 |
| `font-caption` | `12px * font-scale` | 12 | 209 | 44 | 表单标签、说明、元信息（使用最多） |
| `font-small` | `13px * font-scale` | 13 | 61 | 21 | 菜单项、列表、次要按钮 |
| `font-body` | `14px * font-scale` | 14 | 23 | 14 | 主控件、正文 UI |
| `font-item` | `15px * font-scale` | 15 | 12 | 6 | 展开导航、菜单项标题 |
| `font-subtitle` | `16px * font-scale` | 16 | 19 | 11 | 卡片/弹层小标题 |
| `font-section` | `17px * font-scale` | 17 | 38 | 17 | 区块标题 |
| `font-heading` | `18px * font-scale` | 18 | 10 | 7 | 分区标题、封面标题 |
| `font-icon` | `19px * font-scale` | 19 | 5 | 5 | 图标位文字/阅读页状态文字 |
| `font-icon-lg` | `20px * font-scale` | 20 | 4 | 3 | 阅读面板标题、书名 |
| `font-page` | `22px * font-scale` | 22 | 15 | 12 | 页面/书名/详情标题 |
| `font-display` | `26px * font-scale` | 26 | 13 | 12 | 页面主标题 |
| `font-title` | `26px * font-scale` | 26 | 2 | 2 | 仅 `SubscriptionResourcePage:134` 封面、`SourcePage:237` 空态标题；与 `font-display` 同值重复 |
| `font-hero` | `34px * font-scale` | 34 | 1 | 1 | `HomePage.slint:362` 书封装饰“阅” |

- 字号使用总计：**576 处**（Token 567 处 + 非 Token 9 处）。
- `10–12px` 使用量：`85 + 70 + 209 = 364` 处，占约 **63%**。
- 字族、字号显式设置之外，仍有大量 `Text` 未指定字族（见 4.4）。

### 4.3 非 Token 字号与特殊字号（全部 9 项）

| 位置 | 写法/值 | 性质 |
|---|---|---|
| `page_ui.slint:308` | `page-font-size: 17px` | 阅读正文默认字号，由阅读设置/Binder 投影，不是 UI 字号体系 |
| `pages/ReaderPage.slint:192` | `page-font-size: 17px` | 同上，阅读页属性默认值 |
| `app.slint:531` | `page-font-size: ReaderUi.page-font-size` | 透传，不算样式定义 |
| `components/CoverArt.slint:33` | `font-size: root.title-size` | 封面占位字号由调用方传入；调用方混用 `font-tiny/small/heading/page/title` |
| `components/PaperControls.slint:31` | `root.compact ? font-caption : font-small` | 按钮规则内条件：12 / 13px |
| `components/DiscoverPanels.slint:31` | `root.compact ? font-micro : font-caption` | 条件：11 / 12px |
| `pages/BookshelfPage.slint:261` | `root.compact ? font-small : font-body` | 条件：13 / 14px |
| `pages/BookshelfPage.slint:300` | `root.compact ? font-small : font-subtitle` | 条件：13 / 16px |
| `pages/BookshelfPage.slint:301` | `root.compact ? font-tiny : font-micro` | 条件：10 / 11px |

> 结论：UI 层非 Token 的字面字号只有阅读正文 `17px` 两处；大部分字号已使用 Token，但 Token 档位本身过密（15 档，含同值重复和图标字号混用）。

### 4.4 未指定 `font-family` 的 `Text`（204 / 565）

全 UI `Text` 组件块 **565 个**，其中 **204 个没有 `font-family:`**，会回退系统/Slint 默认字体，与显式 `Theme.font-ui/serif` 的文本混排。

| 文件 | 未指定字族的 `Text` 数 |
|---|---:|
| `pages/MaintenancePage.slint` | 31 |
| `pages/RulePage.slint` | 24 |
| `components/ReaderDictionarySheet.slint` | 20 |
| `pages/ReaderPage.slint` | 19 |
| `components/ReaderFontDetail.slint` | 16 |
| `components/ReaderFontSettings.slint` | 12 |
| `components/StorageSettingsPanel.slint` | 12 |
| `components/NetworkSettingsCard.slint` | 11 |
| `components/ReaderSourceGroupSheet.slint` | 11 |
| `pages/BookDetailPage.slint` | 11 |
| `pages/BookmarksPage.slint` | 7 |
| `pages/ImportPage.slint` | 7 |
| `pages/BookGroupsPage.slint` | 6 |
| `components/ReaderSourceOptionSheet.slint` | 5 |
| `components/ConfirmDialog.slint` | 3 |
| `components/ReaderCacheSettings.slint` | 2 |
| `components/ReaderCacheSheet.slint` | 2 |
| `components/ReaderText.slint` | 2 |
| `pages/BookshelfPage.slint` | 2 |
| `components/EmptyPane.slint` | 1 |
| **合计** | **204** |

典型遗漏位置：

- `pages/BookDetailPage.slint:155`：书名标题未指定 `font-family: Theme.font-serif`；
- `pages/ReaderPage.slint:1379`：“换源”标题未指定字族；
- `pages/ReaderPage.slint:1381,1408,1428,1440,1447,1476,1501,1510,1518,1526,1568,1584,1600,1616,1633,1774,1780,1788` 等多处状态/按钮文字；
- `pages/RulePage.slint` 24 处、`pages/MaintenancePage.slint` 31 处标题/说明/提示；
- 其余按上表文件分布。

### 4.5 标准输入控件字体/主题缺口

#### `LineEdit`（共 29 个）

| 文件 | 数量 | 行号 | 字体/主题设置情况 |
|---|---:|---|---|
| `pages/RulePage.slint` | 12 | 208,210,212,237,239,241,244,246,248,251,253,263 | 全部未设置字体、字号、颜色 |
| `pages/DiscoverPage.slint` | 3 | 47,49,51 | 全部未设置 |
| `components/SubscriptionAddDialog.slint` | 3 | 45,47,49 | 全部未设置 |
| `pages/ImportPage.slint` | 2 | 122,169 | 全部未设置 |
| `pages/HomePage.slint` | 2 | 415,416 | 全部未设置 |
| `pages/BookGroupsPage.slint` | 2 | 60,108 | 全部未设置 |
| `pages/SearchPage.slint` | 1 | 106 | 未设置 |
| `pages/ReaderPage.slint` | 1 | 1459 | 未设置 |
| `pages/BookDetailPage.slint` | 1 | 194 | 未设置 |
| `components/ReaderSourceGroupSheet.slint` | 1 | 126 | 仅设置 `font-size: Theme.font-caption`，无字族/颜色 |
| `components/NetworkSettingsCard.slint` | 1 | 69 | 未设置 |
| **合计** | **29** | — | **全部无字族/颜色：28 个连字号也未设，1 个仅设 `font-size`** |

影响：输入框走 `std-widgets` 默认字体/字号/前景色，不跟随 `Theme.font-ui`、不跟随 `font-scale`，深色主题下也可能出现默认控件配色不匹配。

#### `TextEdit`（共 3 个）

| 位置 | 样式情况 |
|---|---|
| `components/SourceImportDialog.slint:66` | 已设 `font-family: Theme.font-ui`、`font-size`，未统一颜色/边框 |
| `components/SourceRuleForm.slint:107` | 已设 `font-family: Theme.font-ui`、`font-size`，未统一颜色/边框 |
| `pages/RulePage.slint:214` | 未设置字体、字号、颜色 |

#### 可见 `TextInput`（5 个 + 1 个隐藏复制缓冲）

- 已设置 `font-family/font-size/color`：`DiscoverPanels.slint:70`、`ReaderSearchSheet.slint:249`、`SourcePanels.slint:265`、`SourceRuleForm.slint:46,77`；
- 非视觉隐藏缓冲：`ReaderText.slint:285`（剪贴板暂存，不参与视觉统一）；
- 可见的 `TextInput` 字体基本到位，但外层输入框容器仍有各自高度/圆角写法。

### 4.6 字重统计与 17 种写法全表

- 全 UI 显式 `font-weight:` 共 **228 处**，去重后 **17 种写法** = **3 个字面值**（`500` / `600` / `700`）+ **14 种条件/参数表达式**；普通正文省略 `font-weight` 走默认 `400`，不计入 228。
- `700` 113 处、`600` 90 处、`500` 2 处；大量 600/700 落在 10–13px 小字上，字重偏重（见 4.2）。

| # | 写法 | 出现次数 | 位置 |
|---:|---|---:|---|
| 1 | `700` | 113 | 全 UI（页面标题、书名、按钮强调等） |
| 2 | `600` | 90 | 全 UI（小标题、选中项、按钮等） |
| 3 | `500` | 2 | `components/AppTopBar.slint:123`、`pages/BookshelfPage.slint:57` |
| 4 | `root.active ? 700 : 500` | 10 | `AppNavigation:43`、`DiscoverPanels:32`、`ReaderCacheSheet:53`、`ReaderLayoutSettings:147`、`ReaderScriptSettings:26`、`SourceRuleForm:29`、`SubscriptionPanels:66`、`BookshelfPage:81`、`DiscoverPage:82`、`ReaderPage:147` |
| 5 | `root.active ? 700 : 400` | 1 | `components/AppNavigation.slint:102` |
| 6 | `root.title-weight` | 1 | `components/CoverArt.slint:34`（参数透传） |
| 7 | `root.tab == 0 ? 700 : 500` | 1 | `components/ReaderSourceGroupSheet.slint:199` |
| 8 | `root.tab == 1 ? 700 : 500` | 1 | `components/ReaderSourceGroupSheet.slint:220` |
| 9 | `root.active ? 600 : 500` | 1 | `components/SourcePanels.slint:93` |
| 10 | `root.item.selected ? 700 : 600` | 1 | `components/SubscriptionPanels.slint:122` |
| 11 | `root.can-prev-chapter ? 600 : 400` | 1 | `pages/ReaderPage.slint:977` |
| 12 | `root.can-next-chapter ? 600 : 400` | 1 | `pages/ReaderPage.slint:983` |
| 13 | `item.is-volume ? 700 : (item.is-current ? 700 : 400)` | 1 | `pages/ReaderPage.slint:1182` |
| 14 | `Math.mod(root.switch-menu-options, 2) >= 1 ? 600 : 500` | 1 | `pages/ReaderPage.slint:1568` |
| 15 | `Math.mod(root.switch-menu-options, 4) >= 2 ? 600 : 500` | 1 | `pages/ReaderPage.slint:1584` |
| 16 | `Math.mod(root.switch-menu-options, 8) >= 4 ? 600 : 500` | 1 | `pages/ReaderPage.slint:1600` |
| 17 | `Math.mod(root.switch-menu-options, 16) >= 8 ? 600 : 500` | 1 | `pages/ReaderPage.slint:1616` |

> 合计校验：113 + 90 + 2 + 10 + 13×1 = 228；去重 17 种（3 个字面值 + 14 种表达式）。v1.0 写“约 17 种写法”未列全，此处按 §7 脚本逐条列出。

### 4.7 字距（`letter-spacing`，全部 7 处 / 6 个值）

| 位置 | 值 | 用途 |
|---|---|---|
| `components/AppNavigation.slint:217` | `1.5px` | 品牌英文 `XINGYUE READER` |
| `components/ReaderScriptSettings.slint:67` | `1px` | 简繁/说明性英文/眉题 |
| `pages/ReaderPage.slint:782` | `1px` | 阅读页页眉书名 |
| `pages/BookshelfPage.slint:213` | `1.2px` | 封面占位文字 |
| `pages/BookshelfPage.slint:226` | `0.4px` | 书架眉题 |
| `pages/HomePage.slint:106` | `0.8px` | 首页英文眉题 |
| `pages/HomePage.slint:335` | `1.4px` | 首页 `CONTINUE READING` 眉题 |

### 4.8 文字颜色角色与缺口边界

页面和组件未发现散落硬编码颜色（硬编码色值全部集中在 `theme.slint`），主要文字颜色：

- `Theme.ink`：主标题、正文强调；
- `Theme.ink-secondary`：次要正文、菜单常规项；
- `Theme.muted`：说明、元信息、禁用态；
- `Theme.accent` / `Theme.accent-strong`：选中/强调；
- `Theme.surface`：强调色底上的反白文字；
- `Theme.danger` / `Theme.success`：错误/成功状态；
- 阅读页：`Theme.reader-fg / reader-muted / reader-accent / reader-danger` 等按阅读主题函数取色。

核对结论：

- **全部 565 个 `Text` 块内均显式设置 `color:`，未指定 color 的数量为 0**；颜色体系对 `Text` 已 Token 化，问题不在 `Text` 漏设颜色。
- 真正缺少颜色主题化的是标准输入控件：**29 个 `LineEdit` 全部无 `color:`**；**3 个 `TextEdit` 全部无 `color:`**（`SourceImportDialog.slint:66` 与 `SourceRuleForm.slint:107` 仅设字族/字号，`RulePage.slint:214` 未设字族/字号/颜色）；5 个可见 `TextInput` 均已设置字族/字号/颜色，1 个隐藏复制缓冲（`ReaderText.slint:285`）不参与视觉统一。
- 因此 P1 的输入控件任务应同时补 `font-family / font-size / color`，而不是把 `Text` 的颜色缺失列为问题。

### 4.9 `font-scale` 覆盖缺口与固定高度 `Text` 量化清单

- 15 个 `Theme.font-*` Token 全部乘 `font-scale`；
- 但以下对象不随 `font-scale` 变化：
  - 29 个 `LineEdit`（全部无字族/颜色，28 个无字号设置，1 个仅用字号 Token 但仍按标准控件默认字体渲染）、`RulePage.slint:214` 的 `TextEdit`；
  - 全部 `PaperIcon.icon-size`（固定 px，共 8 档）；
  - 头像/空态/按钮容器尺寸（固定 px）。
- **固定高度 `Text` 量化**：同一 `Text` 块内同时出现字面 `height: Npx;` 与 `font-size: Theme.font-*;` 的共 **140 个**；其中高度 `≤16px` 的 **35 个**（`16px` 33 个、`14px` 2 个），按字号配对为：`16px + font-micro` 15、`16px + font-caption` 15、`16px + font-tiny` 3、`14px + font-micro` 1、`14px + font-tiny` 1。
- `≤16px` 的 35 个按文件分布：

| 文件 | 数量 | 行号 | 高度 / 字号 Token |
|---|---:|---|---|
| `pages/RulePage.slint` | 14 | 207,209,211,213,219,236,238,240,243,245,247,250,252,255 | 全部 `16px / font-caption` |
| `components/ReaderLayoutSettings.slint` | 6 | 294,328,337,389,432,449 | `16px / font-micro` 5（328 为 `font-tiny`） |
| `components/ReaderFontSettings.slint` | 3 | 255,273,456 | `16px / font-micro` 2（456 为 `font-tiny`） |
| `components/ReaderCacheSettings.slint` | 2 | 85,127 | `16px / font-micro` |
| `components/ReaderCacheSheet.slint` | 2 | 76,195 | 76 为 `14px / font-micro`；195 为 `16px / font-micro` |
| `components/ReaderSettingsSheet.slint` | 2 | 497,656 | `16px / font-micro` |
| `components/ContentCards.slint` | 1 | 141 | `14px / font-tiny` |
| `components/ReaderLogSheet.slint` | 1 | 137 | `16px / font-micro` |
| `components/ReaderSearchSheet.slint` | 1 | 186 | `16px / font-micro` |
| `components/SourceImportDialog.slint` | 1 | 51 | `16px / font-caption` |
| `components/SourceRuleForm.slint` | 1 | 117 | `16px / font-micro` |
| `pages/ReaderPage.slint` | 1 | 1408 | `16px / font-tiny` |
| **合计** | **35** | — | `font-micro` 16、`font-caption` 15、`font-tiny` 4 |

- 风险判断：`font-scale = 1.15` 时 `font-tiny` 约 11.5px、`font-micro` 约 12.65px、`font-caption` 约 13.8px；与 16px 固定高度相比垂直余量极小或为零，`font-caption` 在 100% 时也已接近行高上限，存在裁切/截断风险。建议在 P1 逐项改用最小高度/内边距或由字号 Token 推导高度（不写死 16px），并在 90%/100%/115% 三档下用截图核验。

### 4.10 Windows 字体可用性前提

- `theme.slint:51-52` 写死 `Noto Sans CJK SC` / `Noto Serif CJK SC`；
- `apps/reader-desktop` 下未发现随包 UI 字体文件，`build.rs` 未复制字体；
- CI 配置中仅 Linux CI 安装 `fonts-noto-cjk`（`.github/workflows/ci.yml:59`），Windows 真机是否内置/安装这两套字体未在仓库中保证；
- 若目标 Windows 机器缺少 Noto CJK，所有显式设置的字体也会静默回退，**“统一字体”落地前必须先确定字体来源**（随包携带 / 系统要求 / 换 Windows 自带字族）。

### 4.11 层级不一致案例

| 组件类型 | 现状值 | 代表位置 |
|---|---|---|
| 页面主标题 | `26px serif 700` | `AppTopBar.slint:36-44`（main-mode）、`MaintenancePage.slint:72-76`、`SearchPage.slint:82`、`BookmarksPage.slint:47-51`、`BookDetailPage.slint:49-53`、`ImportPage.slint:46-50`、`BookGroupsPage.slint:50`、`RulePage.slint:348-352`、`SourcePage.slint:95-99`、`SubscriptionResourcePage.slint:72-76` |
| 页面/详情标题 | `22px serif 700` | `BookshelfPage.slint:518,715`、`SubscriptionReaderPage.slint:37`、`SubscriptionStagePage.slint:287,480`、`SubscriptionResourcePage.slint:150`、`SourcePanels.slint:417`、`ExploreBooksPage.slint:61`、`HomePage.slint:336` |
| 页面/资源标题 | `19px serif 700` | `SubscriptionArticlesPage.slint:56`、`SubscriptionPanels.slint:481`、`ExploreBooksPage.slint:80` |
| 阅读面板/书名 | `20px serif 700` 或 `20px serif 600` 带 `letter-spacing:1px` | `ReaderSettingsSheet.slint:388-392`、`ReaderPage.slint:778-782` |
| 弹窗/编辑标题 | `22px serif 700` | `SubscriptionAddDialog.slint:43`、`DiscoverPage.slint:41`、`SourceImportDialog.slint:46`、`SubscriptionResourcePage.slint:72-76` |
| 书封占位字号 | `font-tiny/small/heading/page/title` 混用 | `CoverArt.slint:12` 及 `ContentCards.slint:125`、`BookDetailPage.slint:144`、`SubscriptionPanels.slint:361`、`SubscriptionStagePage.slint:269`、`SubscriptionResourcePage.slint:134` |

---

## 5. 统一方案建议（待确认）

### 5.1 设置入口与 `读` 字图标

- `读` 当前是“我的”头像入口（`AppTopBar.slint:73-81`），不是设置图标；菜单内的设置项已经用 `⚙`（`app.slint:728`）；
- **72px 口径对齐前提**：2027-01-01 用户已确认“**所有页面的导航都采用 `72px`**”，依据为 `XY-DESIGN-005 §15` 与 `XY-PLAN-034 §9`；当前实现仍为 `80px`（宽屏展开 `248px`），实施时收敛。既有的《书架页_搜索框左置方案》HTML 原型是决策前的现状参照，侧栏为 `80px` 且底部只有主题切换、没有 `⚙`，**不代表导航最终形态**；后续重做该原型时应同步为 `72px`，并按下方选定的方案补设置入口。
- 建议 **所有“设置”统一使用 `⚙`**（`PaperIcon` 已存在，无需新增路径）：
  - 方案 A（推荐，配合已确认的 72px 全页面导航）：在 72px 导航栏底部固定 `⚙` 设置项，带 tooltip“设置”；
  - 方案 B：保留右上角入口，但把 `读` 头像替换为 `⚙` 圆形图标按钮，菜单标题由“我的”调整为“设置与更多”；
  - 阅读页的设置按钮继续使用 `⚙`；
  - `读` 字仅保留在品牌、首页装饰徽章、书封占位中，不再作为功能图标。

### 5.2 图标统一规范

1. **唯一来源**：功能图标只允许使用 `PaperIcon`（或后续统一的矢量图标组件），禁止在 `label`、`Text` 中拼符号当图标。
2. **补齐路径/替换符号（5 + 1 分开处理）**：
   - **5 个未注册 `PaperIcon` 路径**（`存`、`▸`、`ℹ`、`★`、`☆`）补矢量路径，或分别替换为已有语义图标（`ℹ`→`ⓘ`、`▸`→`›`/`▶`、`存`→缓存/存储图标）；优先修掉空白图标位；
   - **1 个文本缺字符号 `⏸`**（`ReaderPage.slint:1381`）补暂停矢量图形并改用 `PaperIcon`，不依赖字体；
   - 消除重复路径：`…/⋯` 保留一个（加载中用动效/加载图标或另建 spinner；菜单统一 `⋯`）、`≡/▣` 合并、`◈/◎` 拆成两个真正不同图形；
   - 建立完整动作图标库：返回、前进、上下、关闭、搜索、刷新、编辑、筛选、更多、添加、删除、设置、列表、网格、播放、暂停、停止、书签（实心/空心）、信息、缓存/数据库、听书等。
3. **尺寸与颜色规范**：
   - 图标光学校正尺寸收拢为 4 档：`16 / 18 / 20 / 24px`；
   - `PaperIconButton` 容器收拢为 3 档：`32 / 36 / 40px`（或 32/36/38），圆角对应 10/12/12px，内部图标随容器取 `16 / 18 / 20px`，不要固定 18px；
   - 导航 72px 栏内图标统一 `20px`，菜单行 `18px`，紧凑状态/勾选 `14px`，封面/空态大图标 `24px`；
   - `tint` 按 3.10 的映射收口：默认 `Theme.ink-secondary`、强调 `Theme.accent`、反白 `Theme.surface`、弱化 `Theme.muted`（仅限 `paper-bg`/`surface` 底）、阅读区域只用 `reader-*`；禁止在 `surface-tint`/`accent-soft` 上使用 `Theme.muted`（浅色对比度 2.89/2.98）。
4. **语义唯一映射（建议）**：
   - 书架=`▤`、发现=`◎`、订阅=`≋`、首页=`⌂`、设置=`⚙`、主题=`☾/☀`；
   - 搜索=`⌕`、更多=`⋯`、关闭/清除=`×`、返回/上一级=`←`、下一级=`›`、展开/收起=`⌄/⌃`；
   - 刷新=`↻`、换源=`⇄`、编辑=`✎`、删除=`×`（或垃圾桶新图标）、确认=`✓`、警告=`!`、信息=`ⓘ`；
   - 书源=`◈`、空态/发现占位=`◎`（与 5.2 第 2 项配合拆分后确定）；
   - 缓存/存储=`⇩` 或新增数据库/堆叠图标。
5. **文本内嵌符号全部改为组合控件**：
   - **P0 优先**：3.6.2/3.6.3 中 `▶ ⏸ ■ ● ✓ ‹ › ☰ ▦` 高风险符号（覆盖 `ContentCards` 视图切换、`SearchSessionBar`、`SearchPage`、`ReaderFontSettings` 返回/详情、`MaintenancePage`/`NetworkSettingsCard` 勾选、`RulePage` 圆点等），采用 `PaperIcon` + 文本结构，消除 Windows 缺字方框；
   - **P1 全量收口**：处理 3.6.2 剩余项与 3.6.3 中未被 P0 覆盖的 `←`（`← 搜索`、`← 书架`、`← 发现`）、`×`、`−`/`+`（`进度 −`、`− 64`、`+ 64`、字号/缓存步进）等符号；凡按钮/标签文本中仍混排 P0 符号的（如 `▶ 继续搜索`、`⏸ 暂停`、`■ 停止`、`详情 ›`、`‹ 字体列表`、`跟随系统 ✓`），整体改为 `PaperIcon` + 文本组合；状态勾选统一 `PaperIcon` 勾或选择标记；
   - 搜索框清空按钮统一为独立 `button` + `PaperIcon` `×`（对应当前 `SearchPage.slint:116` 的文本 `×`；旧 HTML 原型 `<button>` 嵌 `<label>` 的语义问题一并修正）。
6. **应用图标**：补充多尺寸 `icon.ico`（`16/20/24/32/48/64/128/256`）与 256px 透明 PNG，exe 资源与运行时窗口图标分别落地（`build.rs` 嵌入方案与 `Window.icon` 详见 3.9）；实现前确认是否允许新增构建依赖，复用“阅/星阅”品牌图形，保持小尺寸可辨识。

### 5.3 字体统一规范

1. **字族规则**：
   - `Theme.font-ui`：所有界面控件、导航、正文、说明、输入框统一默认字族；
   - `Theme.font-serif`：仅页面主标题、弹窗/面板标题、书名/封面占位、品牌与编辑性刊名使用；
   - 消除 204 个缺 `font-family` 的 `Text`；为 29 个 `LineEdit`、3 个 `TextEdit` 建立统一封装或统一设置 `font-family/font-size/color`，确保跟随主题和 `font-scale`（`Text` 的 `color` 已 0 缺失，不需重扫）。
2. **建议字号角色表（由 15 档收拢为 10 个角色档 + 1 个装饰档）**：

| 角色 | 字族 | 建议字号/字重 | 使用范围 |
|---|---|---|---|
| 展示/封面装饰 | serif | 34 / 700 | 仅书封装饰“阅”等（现有 `font-hero`） |
| 页面主标题 | serif | 26 / 700 | 各页一级标题，统一现有 `26/22/19` 混用 |
| 弹窗/面板标题 | serif | 20 / 700 | 对话框、设置抽屉、阅读面板、书名 |
| 区块标题 | serif 或 ui | 17 / 600 | 设置分组、内容分区 |
| 条目/卡片标题 | serif 或 ui | 15 / 600–700 | 书名、卡片标题、展开导航 |
| 正文/主要控件 | ui | 14 / 400–600 | 主按钮、输入框、正文 UI |
| 次要控件/列表 | ui | 13 / 400–500 | 菜单项、列表行、次要按钮 |
| 说明/标签 | ui | 12 / 400 | 说明文字、表单标签 |
| 辅助元信息 | ui | 11 / 400 | 时间、来源、计数、辅助说明 |
| 角标/眉题 | ui | 10 / 600 | 仅标签、角标、英文眉题 |

> 合并 `font-display` 与 `font-title`（均为 26px）；取消 `16/18/19/22px` 作为通用相邻档，或仅在明确角色中保留（如现有 `font-page 22` 若保留，需限定为“详情书封大标题”单一用途）；`font-icon 19`、`font-icon-lg 20` 不再用于图标尺寸（图标改由 `icon-size` 管理）。

3. **字重规则**：
   - 400：正文、说明、表单元信息；
   - 500：列表/导航常态；
   - 600：按钮/分组标签/强调小标题；
   - 700：页面标题、书名、展示/封面标题；
   - 11px 及以下不再使用 700；13px 以下避免大面积 700。
4. **字距规则**：仅品牌英文（`1.5px`）和英文眉题（建议固定 `1.2px`）使用非零字距，其余统一 `0`；取消 `0.4/0.8/1.0/1.4px` 等零散值。
5. **缩放与固定高度**：`font-scale` 必须覆盖所有文本与输入控件；图标光学校正尺寸不随字号缩放（或按独立 UI 缩放策略处理）；4.9 列出的 **35 个 `≤16px` 固定高度 `Text`**（优先 `RulePage.slint` 14 个、`ReaderLayoutSettings.slint` 6 个）改为最小高度/内边距或按字号 Token 推导高度，禁止写死 16px 硬裁切。
6. **字体来源**：明确 Windows 下 Noto Sans/Serif CJK 的提供方式；若无法保证，需在 `Theme` 中改用 Windows 可用字族或随包携带授权字体。
7. **修正单点缺失**：为 `BookDetailPage.slint:155`、`ReaderPage.slint:1379` 等未指定字族的位置补齐 `Theme.font-serif`/`Theme.font-ui`。

### 5.4 建议实施顺序与验收项（拆分批次）

#### P0 可用性修复：缺字与空白图标（范围最小、优先合入）

1. 补齐 5 个未注册 `PaperIcon` 路径（`存`、`▸`、`ℹ`、`★`、`☆`）或替换为已注册图标，消除空白图标位；
2. `⏸`（`ReaderPage.slint:1381`）改为矢量暂停图标，不再以文本渲染；
3. 替换 3.6.2/3.6.3 中 WIN-002 高风险按钮/标签内嵌符号 `▶ ⏸ ■ ● ✓ ‹ › ☰ ▦`，统一为 `PaperIcon` + 文本组合；
4. **验收**：Windows 真机打开书架上下文菜单、阅读书签菜单、阅读设置缓存行、换源校验、搜索会话条、维护页选项等，无空白图标、无方框缺字；浅色/深色主题均通过。

#### P1 主题一致性与输入基线：字族、输入控件、固定高度与剩余符号

1. 清理 204 个缺 `font-family` 的 `Text`，补齐 `BookDetailPage.slint:155`、`ReaderPage.slint:1379` 等单点；`Text` 颜色已 0 缺失，不需重做；
2. 统一 29 个 `LineEdit`、3 个 `TextEdit` 的字族/字号/颜色/边框（全部补 `color`），确保跟随 `Theme.font-ui` 与 `font-scale`；
3. 按 3.10 映射统一 52 处 `PaperIcon.tint`，移除浅色 `Theme.muted` 在 `surface-tint`/`accent-soft` 上的低对比用法；阅读区域只用 `reader-*`；
4. 修复 4.9 的 35 个 `≤16px` 固定高度 `Text`（优先 `RulePage` 14 个、`ReaderLayoutSettings` 6 个），在 90%/100%/115% 下无裁切；
5. 将 3.6.2 与 3.6.3 剩余文字符号全部改为 `PaperIcon` + 文本组合；清空按钮统一为独立按钮 + `PaperIcon` `×`；
6. **验收**：Windows/Linux 浅色/深色、90%/100%/115% 字号缩放、长文本/窄窗截断检查；无文字符号依赖、输入框字族/颜色/缩放一致、图标对比度 `≥3:1`、无固定高度裁切。

#### P2 设计系统收口：图标语义、字号层级、应用图标与字体来源

1. 合并 3 组重复路径，重定 `▤/◎/◈/☰/⋮/⇧/⇩` 语义，收拢图标与按钮尺寸（4 档图标、3 档容器）；
2. 将 15 档字号收敛到 10 角色档，合并 `font-display`/`font-title`（均 26px），统一页面/弹窗/面板标题层级，规范 17 种字重写法与 6 种字距；
3. 落地应用图标（多尺寸 `.ico` + exe 资源嵌入 + `Window.icon` 运行时图标），先确认构建依赖约束；
4. 明确 Windows 下 Noto Sans/Serif CJK 的提供方式，必要时改为系统可用字族或随包授权字体；
5. **验收**：图标/字号/字重 Token 与角色表一致，无未注册 glyph、无语义重复；Windows 资源管理器与窗口标题栏显示一致应用图标；所有页面设置入口统一为 `⚙` 并符合 72px 导航决策。

### 5.5 与既有 HTML 试样的衔接说明

- **定位差异**：《书架页_搜索框左置方案》是 72px 决策前的现状参照（80px 侧栏、底部仅主题切换、无 `⚙`），用于验证书架搜索框左置的布局，不是导航最终形态；实施与后续重做原型均以 72px + 选定设置入口为准。
- **图标示意**：旧 HTML 原型里的搜索、清空、更多、导航、主题等图标为手写 SVG，不是 `PaperIcon` 路径；原型应标注“图标仅为示意，最终以 `PaperIcon` 为准”，或在重做时替换为同一套路径。
- **更多按钮**：旧原型“更多”为 `fill="currentColor"` 实心圆点，`PaperIcon` 的 `⋮/⋯` 是 1.8px 描边，视觉重量不同；实施统一为 `⋯` 后，原型可同步演示“三组重复路径合并”的效果。
- **清空按钮语义**：旧原型用 `<button>` 嵌套在 `<label>` 内；当前 Slint 对应 `SearchPage.slint:116` 的文本 `×`，两处合并为一条实施项：独立 `button` + `PaperIcon` `×`。
- **同步范围**：以上条目只影响原型说明与后续实施，不改变本文现状盘点、`XY-DESIGN-005`/`XY-PLAN-034` 既有决策；旧原型文件本轮未修改。

---

## 6. 依据文件索引

- 图标基础：`apps/reader-desktop/ui/components/PaperIcon.slint`
- 图标按钮/控件：`apps/reader-desktop/ui/components/PaperControls.slint`
- 导航与顶栏：`apps/reader-desktop/ui/components/AppNavigation.slint`、`components/AppTopBar.slint`
- 主题 Token：`apps/reader-desktop/ui/theme.slint`
- 阅读页：`apps/reader-desktop/ui/pages/ReaderPage.slint`、`components/ReaderSettingsSheet.slint`、`components/ReaderFontSettings.slint`、`components/ReaderFontDetail.slint`
- 维护/规则/书源：`pages/MaintenancePage.slint`、`pages/RulePage.slint`、`pages/SourcePage.slint`、`components/SourcePanels.slint`、`components/SourceRuleForm.slint`、`components/StorageSettingsPanel.slint`、`components/NetworkSettingsCard.slint`
- 书架/详情/搜索/首页：`pages/BookshelfPage.slint`、`pages/BookDetailPage.slint`、`pages/SearchPage.slint`、`pages/HomePage.slint`、`pages/BookmarksPage.slint`、`pages/BookGroupsPage.slint`、`pages/ImportPage.slint`
- 订阅：`components/SubscriptionPanels.slint`、`components/SubscriptionAddDialog.slint`、`pages/Subscription*Page.slint`
- 决策依据：`docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md`（§15 全页面导航 72px 等用户确认）、`docs/plan/XY-PLAN-034_已登记页面改版整合方案_v1.0.md`（§9 用户确认记录）
- 构建与资源：`apps/reader-desktop/build.rs`、`apps/reader-desktop/Cargo.toml`（`slint = "=1.19.1"`、`slint-build = "=1.19.1"`）；Slint 1.19.1 `Window.icon` 依据本机 cargo 缓存源码 `i-slint-compiler-1.19.1/builtin_elements.rs:2285-2286`
- 历史问题依据：`docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`（WIN-002）

---

## 7. 可复现统计脚本（附录）

在仓库根目录执行（依赖仅 Python 3 标准库）：

```bash
cd apps/reader-desktop/ui
python3 /tmp/ui_audit.py
```

脚本 `ui_audit.py`：

```python
import collections, pathlib, re

def blocks(s, pat):
    for m in re.finditer(pat, s):
        i, depth = m.end() - 1, 0
        for j in range(i, len(s)):
            if s[j] == '{': depth += 1
            elif s[j] == '}':
                depth -= 1
                if depth == 0: break
        yield s.count('\n', 0, m.start()) + 1, s[i:j + 1]

files = sorted(pathlib.Path('.').rglob('*.slint'))
texts = []
fam, weight, tint = collections.Counter(), collections.Counter(), collections.Counter()
fixed, le, te = [], 0, 0
for p in files:
    s = p.read_text()
    for ln, b in blocks(s, r'\bText\s*\{'):
        texts.append((p, ln, b))
        mh = re.search(r'(?<![\w-])height\s*:\s*(\d+)px\s*;', b)
        mf = re.search(r'\bfont-size\s*:\s*Theme\.(font-[\w-]+)\s*;', b)
        if mh and mf: fixed.append((p, ln, int(mh.group(1))))
    for m in re.finditer(r'\bfont-family\s*:\s*([^;]+);', s): fam[' '.join(m.group(1).split())] += 1
    for m in re.finditer(r'\bfont-weight\s*:\s*([^;]+);', s): weight[' '.join(m.group(1).split())] += 1
    for _, b in blocks(s, r'\bPaperIcon\s*\{'):
        mt = re.search(r'\btint\s*:\s*([^;]+);', b)
        tint[' '.join(mt.group(1).split()) if mt else '(default)'] += 1
    le += sum(1 for _ in blocks(s, r'\bLineEdit\s*\{'))
    te += sum(1 for _ in blocks(s, r'\bTextEdit\s*\{'))

print('Text:', len(texts), 'missing font-family:', sum(not re.search(r'\bfont-family\s*:', b) for _,_,b in texts),
      'missing color:', sum(not re.search(r'\bcolor\s*:', b) for _,_,b in texts))
print('font-family total:', sum(fam.values()), dict(fam))
print('font-weight total:', sum(weight.values()), 'distinct:', len(weight))
print('fixed-height Text (literal height px + Theme.font-*):', len(fixed), 'height<=16:', sum(h<=16 for *_,h in fixed))
print('LineEdit:', le, 'TextEdit:', te)
print('PaperIcon uses:', sum(tint.values()), 'tint variants:', len(tint))
```

预期输出（2027-01-01 当前源码）：

- `Text: 565 missing font-family: 204 missing color: 0`
- `font-family total: 368`（`font-ui` 273、`font-serif` 91、系统字体动态值 4）
- `font-weight total: 228 distinct: 17`
- `fixed-height Text (...): 140 height<=16: 35`
- `LineEdit: 29 TextEdit: 3`
- `PaperIcon uses: 52 tint variants: 17`

> 口径说明：脚本按花括号配对解析组件块，支持单行与多行写法；`Text` 计数包含 `RuleLabel inherits Text` 派生组件 1 个；`PaperIcon` 计数包含 `PaperControls` 内部 1 个；若后续 UI 代码变更，以重新运行脚本结果为准并同步本文章节。

---

## 8. 修订记录

| 版本 | 日期 | 修订内容 |
|---|---|---|
| v1.0 | 2027-01-01 | 初版：只读盘点桌面 UI 图标与字体并给出统一建议 |
| v1.1 | 2027-01-01 | 按外部评审与源码复核修订：① 字体口径对账改为全组件 `368 = 273 + 91 + 4`、`Text` 内 `361 = 266 + 91 + 4`、`Text` 外 7；② 3.5 拆为 5 个未注册 `PaperIcon` 路径 + 1 个文本符号 `⏸`；③ 新增 3.10 `tint`/主题映射与对比度盘点；④ 4.6 列全 17 种字重写法；⑤ 4.8 明确 565 个 `Text` 颜色缺失为 0、缺口在 `LineEdit`/`TextEdit`；⑥ 4.9 量化 140 个固定高度 `Text`、35 个 `≤16px` 清单；⑦ 5.1 补 72px 决策依据与旧 80px HTML 原型对齐；⑧ 新增 5.5 原型衔接说明；⑨ 应用图标补多尺寸 `.ico`、exe 资源与 `Window.icon` 落地方向；⑩ P0 拆为 `P0 缺字/空白修复`、`P1 主题一致性与输入基线`、`P2 设计系统收口`；⑪ 新增附录统计脚本 |

> 备注：本文件仅盘点现状并提出建议；v1.1 未修改任何代码、现有原型或既有规范条文（仅修订本文件与总索引）；实施需另行确认 `XY-DESIGN-005` / `XY-PLAN-034` 的相关约束后再落地。
