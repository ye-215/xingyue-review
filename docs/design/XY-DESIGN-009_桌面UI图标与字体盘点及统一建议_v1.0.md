# XY-DESIGN-009 桌面 UI 图标与字体盘点及统一建议

- 文档编号：`XY-DESIGN-009`
- 版本：`v1.0`
- 日期：2027-01-01
- 状态：**只读盘点 · 待确认 · 未实施**（不修改现有代码、原型和既有规范）
- 盘点范围：`apps/reader-desktop/ui` 下全部 `.slint` 文件（58 个），重点为当前 Windows 桌面端界面
- 关联文档：`XY-DESIGN-005`、`XY-PLAN-034`、`docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`（WIN-002）

---

## 1. 结论摘要

1. **设置入口现状**：左侧导航只有书架、发现、订阅、首页 4 个目的地 + 底部主题切换，没有独立“设置”导航项；`读` 是顶栏右上角的“我的”头像按钮（`components/AppTopBar.slint:73-81`），点击后在账号菜单中才有 `⚙ 设置`（`app.slint:728`）。因此“把设置从读字图标换一个”建议统一为 **`⚙` 齿轮**：在 72px 导航底部固定设置项，或把顶栏 `读` 头像直接替换为 `⚙`；`读` 仅保留为品牌/首页装饰，不再承担功能入口。
2. **图标不是一套体系，而是多套混用**：`PaperIcon` 矢量图标（40 个 glyph，但实际只有 37 个不同图形）+ 文本/Unicode 符号图标 + 中文单字徽标 + 按钮文字内嵌符号 + 4 个未注册 glyph（空白）+ 未建应用图标资源。
3. **字体统一性问题比表面更大**：15 个字号 Token 之外，还有 565 个 `Text` 中 **204 个未写 `font-family`**（回退系统默认字体）、**29 个 `LineEdit` 中 28 个完全未做字体/颜色主题化**、3 个 `TextEdit` 中 1 个完全未样式化；另有 2 处 `17px` 字面量属于阅读正文默认字号、6 种字距和 17 种字重条件表达式。
4. **Windows 缺字风险仍在**：WIN-002 已记录 `Noto Sans CJK SC` 缺少大量符号字形、Windows 下无有效逐字符回退；当前大量按钮文字直接拼 `▶ ⏸ ■ ● ✓ ‹ › ☰ ▦` 等符号，存在再次出现方框缺字的风险。
5. **应用图标缺失**：`apps/reader-desktop` 下无 `.ico / .png / .svg / .icns` 文件，`build.rs` 只编译 Slint，未嵌入 Windows exe / 窗口 / 任务栏图标。

---

## 2. 盘点方法与口径

- 统计来源：`apps/reader-desktop/ui/**/*.slint` 全量静态扫描 + 关键组件人工核对。
- 统计口径：
  - `Text` 按组件块（`Text { ... }`）计数，共 565 个；其中 204 个块内未出现 `font-family:`；
  - 字号按 `font-size:` 赋值计数，共 576 处、23 种写法（15 个 `Theme.font-*` Token + 8 类字面量/条件/参数透传）；
  - 字重按 `font-weight:` 字面值与条件表达式统计（大量普通正文省略 `font-weight`，走默认 400）；
  - 图标按 `glyph:` / `icon:` 字面量、动态三元表达式、`PaperIcon` 路径表和 `Text` 中的符号字符四路交叉统计。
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

### 3.5 已调用但未注册路径的 glyph

| glyph | 位置 | 结果 |
|---|---|---|
| `存` | `components/ReaderSettingsSheet.slint:451` | 只排除了 `字/文`，`存` 走 `PaperIcon`，无匹配路径 → 空白 32×32 图标位 |
| `▸` | `pages/BookshelfPage.slint:610` | 上下文菜单“打开”图标空白 |
| `ℹ` | `pages/BookshelfPage.slint:612` | 上下文菜单“书籍信息”图标空白 |
| `★` / `☆` | `pages/ReaderPage.slint:1081` | 阅读菜单“添加/移除书签”图标空白 |
| `⏸` | `pages/ReaderPage.slint:1381` | 非 `PaperIcon`，以文本渲染；暂停时缺少字体符号风险（WIN-002） |

另：`SourcePanels.slint:112` 的 `mark` 属性返回 `"✓" / "部分" / "—"`，是状态文字而非 `PaperIcon`；`—` 也不在 `PaperIcon` 路径表中（如作为图标使用会空白，当前按文字显示）。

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

> 风险：WIN-002 已记录 `Noto Sans CJK SC` 缺符号字形，Windows 下曾出现方框缺字（`docs/test/evidence/windows-real-machine-20261228/01_issue_register.md:46-66`）。上述文字内嵌符号应全部改为 `PaperIcon` + 文本组合，不应依赖系统字体回退。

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

### 3.9 应用图标缺失

- `apps/reader-desktop` 目录下没有 `.ico / .png / .svg / .icns` 图标资源；
- `apps/reader-desktop/build.rs` 仅执行 `slint_build::compile("ui/app.slint")`，未嵌入 Windows 资源；
- 当前不存在 exe 图标、窗口图标、任务栏固定图标资源方案。

---

## 4. 字体与文字样式盘点

### 4.1 字族定义

`theme.slint:51-52`：

| Token | 值 | 显式使用次数 | 主要使用场景 |
|---|---|---:|---|
| `Theme.font-ui` | `"Noto Sans CJK SC"` | 273 | 正文、控件、导航、提示、表单 |
| `Theme.font-serif` | `"Noto Serif CJK SC"` | 91 | 页面标题、书名、封面占位、编辑性标题 |
| 特殊动态值 | `""`（系统字体） | 3+ 处 | 字体选择器预览真实字体：`ReaderFontSettings.slint:120,127,313`、`ReaderFontDetail.slint:56,57`，属阅读字体选择器，不算 UI 字族混用 |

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
| **合计** | **29** | — | **28 个完全无字体/颜色设置，1 个仅字号** |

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

### 4.6 字重统计与表达式

| 字重 | 说明 |
|---|---|
| `400` | 大量正文省略 `font-weight` 走默认 400；显式 400 主要出现在条件表达式 |
| `500` | 独立字面值仅 2 处；另有 10 处 `root.active ? 700 : 500` 等条件分支 |
| `600` | 显式字面值约 90 处 |
| `700` | 显式字面值约 113 处，较多用于 10–13px 小字（偏重） |
| 条件/参数表达式 | 约 17 种写法，包含：`root.active ? 600 : 500`、`root.active ? 700 : 400`、`root.active ? 700 : 500`（10 处）、`root.tab == 0 ? 700 : 500`、`root.tab == 1 ? 700 : 500`、`root.item.selected ? 700 : 600`、`root.can-next-chapter ? 600 : 400`、`root.can-prev-chapter ? 600 : 400`、`item.is-volume ? 700 : (item.is-current ? 700 : 400)`、`Math.mod(root.switch-menu-options, 2/4/8/16) ... ? 600 : 500`、`root.title-weight`（CoverArt 参数） |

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

### 4.8 文字颜色角色

页面和组件未发现散落硬编码颜色（硬编码色值全部集中在 `theme.slint`），主要文字颜色：

- `Theme.ink`：主标题、正文强调；
- `Theme.ink-secondary`：次要正文、菜单常规项；
- `Theme.muted`：说明、元信息、禁用态；
- `Theme.accent` / `Theme.accent-strong`：选中/强调；
- `Theme.surface`：强调色底上的反白文字；
- `Theme.danger` / `Theme.success`：错误/成功状态；
- 阅读页：`Theme.reader-fg / reader-muted / reader-accent / reader-danger` 等按阅读主题函数取色。

颜色体系本身已 Token 化，问题主要在字族、字重、字号档位与标准控件未接入 Theme。

### 4.9 `font-scale` 覆盖缺口

- 15 个 `Theme.font-*` Token 全部乘 `font-scale`；
- 但以下对象不随 `font-scale` 变化：
  - 29 个 `LineEdit`（28 个无字体设置，1 个虽用了字号 Token 但仍是标准控件默认字体渲染）、`RulePage.slint:214` 的 `TextEdit`；
  - 全部 `PaperIcon.icon-size`（固定 px，共 8 档）；
  - 头像/空态/按钮容器尺寸（固定 px）；
- 部分 `Text` 容器采用固定高度（如 `height: 16px` 配 `font-micro`、`height: 22px` 配 `font-body`、`height: 32px` 配 `font-page` 等），字号放大到 115% 时存在裁切风险，需统一收口时专项复核。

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
- 建议 **所有“设置”统一使用 `⚙`**（`PaperIcon` 已存在，无需新增路径）：
  - 方案 A（推荐，配合已确认的 72px 全页面导航）：在 72px 导航栏底部固定 `⚙` 设置项，带 tooltip“设置”；
  - 方案 B：保留右上角入口，但把 `读` 头像替换为 `⚙` 圆形图标按钮，菜单标题由“我的”调整为“设置与更多”；
  - 阅读页的设置按钮继续使用 `⚙`；
  - `读` 字仅保留在品牌、首页装饰徽章、书封占位中，不再作为功能图标。

### 5.2 图标统一规范

1. **唯一来源**：功能图标只允许使用 `PaperIcon`（或后续统一的矢量图标组件），禁止在 `label`、`Text` 中拼符号当图标。
2. **补齐路径/替换语义**：
   - 未注册的 `存`、`▸`、`ℹ`、`★`、`☆`、`⏸` 补齐矢量路径，或分别替换为已有语义图标；
   - 消除重复路径：`…/⋯` 保留一个（加载中用动效/加载图标或另建 spinner；菜单统一 `⋯`）、`≡/▣` 合并、`◈/◎` 拆成两个真正不同图形；
   - 建立完整动作图标库：返回、前进、上下、关闭、搜索、刷新、编辑、筛选、更多、添加、删除、设置、列表、网格、播放、暂停、停止、书签（实心/空心）、信息、缓存/数据库、听书等。
3. **尺寸规范**：
   - 图标光学校正尺寸收拢为 4 档：`16 / 18 / 20 / 24px`；
   - `PaperIconButton` 容器收拢为 3 档：`32 / 36 / 40px`（或 32/36/38），圆角对应 10/12/12px，内部图标随容器取 `16 / 18 / 20px`，不要固定 18px；
   - 导航 72px 栏内图标统一 `20px`，菜单行 `18px`，紧凑状态/勾选 `14px`，封面/空态大图标 `24px`。
4. **语义唯一映射（建议）**：
   - 书架=`▤`、发现=`◎`、订阅=`≋`、首页=`⌂`、设置=`⚙`、主题=`☾/☀`；
   - 搜索=`⌕`、更多=`⋯`、关闭/清除=`×`、返回/上一级=`←`、下一级=`›`、展开/收起=`⌄/⌃`；
   - 刷新=`↻`、换源=`⇄`、编辑=`✎`、删除=`×`（或垃圾桶新图标）、确认=`✓`、警告=`!`、信息=`ⓘ`；
   - 书源=`◈`、空态/发现占位=`◎`（与 5.2 第 2 项配合拆分后确定）；
   - 缓存/存储=`⇩` 或新增数据库/堆叠图标。
5. **文本内嵌符号全部改为组合控件**：`← 搜索`、`← 书架`、`← 发现`、`‹ 字体列表`、`‹ 字体`、`详情 ›`、`全部记录 ›`、`去发现 ›`、`▶ 继续搜索`、`⏸ 暂停`、`■ 停止`、`▶ 继续`、`▶ 开始搜索`、`▶ 重新搜索`、`进度 −`、`− 64`、`+ 64`、`● ...`、`跟随系统 ✓` 等，采用“`PaperIcon` + 文本”结构；状态勾选可改为统一的 `PaperIcon` 勾或选择标记，避免依赖符号字体。
6. **应用图标**：补充 `icon.ico` 等资源，并在 Windows 构建中嵌入 exe / 窗口 / 任务栏图标；复用品牌“阅”或“星阅”图形标识。

### 5.3 字体统一规范

1. **字族规则**：
   - `Theme.font-ui`：所有界面控件、导航、正文、说明、输入框统一默认字族；
   - `Theme.font-serif`：仅页面主标题、弹窗/面板标题、书名/封面占位、品牌与编辑性刊名使用；
   - 消除 204 个缺 `font-family` 的 `Text`；为 `LineEdit` / `TextEdit` 建立统一封装或统一设置 `font-family/font-size/color`，确保跟随主题和 `font-scale`。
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
5. **缩放规则**：`font-scale` 必须覆盖所有文本与输入控件；图标光学校正尺寸不随字号缩放（或按独立 UI 缩放策略处理）；固定高度文本容器改为随字号 token 计算或避免硬裁切。
6. **字体来源**：明确 Windows 下 Noto Sans/Serif CJK 的提供方式；若无法保证，需在 `Theme` 中改用 Windows 可用字族或随包携带授权字体。
7. **修正单点缺失**：为 `BookDetailPage.slint:155`、`ReaderPage.slint:1379` 等未指定字族的位置补齐 `Theme.font-serif`/`Theme.font-ui`。

### 5.4 建议实施顺序与验收项

1. **P0 图标可用性**：补齐/替换 6 个未注册 glyph，消除空白图标；将全部文字内嵌符号（3.6.3 清单）改为矢量图标组件，杜绝 Windows 缺字方框。
2. **P0 字族与输入控件**：清理 204 个缺 `font-family` 的 `Text`；统一 29 个 `LineEdit`、3 个 `TextEdit` 的字体/颜色/缩放；补齐 `BookDetailPage`、`ReaderPage` 单点缺字族问题。
3. **P1 图标体系**：合并三组重复路径，重定 `▤/◎/◈/☰/⋮/⇧/⇩` 语义，收拢图标与按钮尺寸，补应用 `.ico`。
4. **P1 字体层级**：将 15 档字号收敛到 10 角色档，统一页面/弹窗/面板标题字号，规范字重与字距；明确 Windows 字体来源。
5. **验收**：Windows 真机与 Linux 下分别检查浅色/深色主题、90%/100%/115% 字号缩放、长文本/窄窗截断、无空白图标、无缺字方框、输入框字族/颜色/缩放一致、所有页面设置入口统一为 `⚙`。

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
- 历史问题依据：`docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`（WIN-002）

> 备注：本文件仅盘点现状并提出建议，未修改任何代码、现有原型或既有规范条文；实施需另行确认 `XY-DESIGN-005` / `XY-PLAN-034` 的相关约束后再落地。
