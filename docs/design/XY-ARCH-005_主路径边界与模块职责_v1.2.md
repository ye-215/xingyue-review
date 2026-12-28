# XY-ARCH-005：主路径边界与模块职责 v1.2

> 性质：自上而下的主路径边界设计（只定边界，不画细节）
> 输入依据：`XY-DESIGN-004 v1.2`（页面主路径）、`XY-ARCH-003 v1.1`（结构体系）、`XY-ARCH-004 v1.0`（多平台分档）、`XY-ENG-001 v1.0`（命名规范）、`XY-SPEC-006 v1.0`（数据库设计）
> 日期：2026-12-24
> 同步文档：`XY-DESIGN-004 v1.2`、`XY-SPEC-007 v2.1`、`XY-SPEC-003 v1.3`、`XY-PLAN-006 v1.0`
> 边界状态：设计基线；后续 UseCase、接口、迁移和 UI 均不得越过本文职责边界

---

## 0. 设计目标与停止线

本文只确定：

- 首版主路径做什么、不做什么；
- 每个页面和模块负责什么、不负责什么；
- 跨模块通过哪些 Core 端口交互；
- 每类数据归谁所有，哪些是用户数据、派生数据、缓存或敏感数据；
- 分层依赖允许和禁止的方向。

本文**不确定**：

- 页面具体布局、颜色、间距、动画；
- 数据库具体列、索引、DDL 和迁移 SQL；
- 解析/抓取/排版算法、线程模型、缓存淘汰算法；
- 具体函数签名、参数结构和序列化格式；
- P2 扩展能力的实现细节。

> 边界设计的原则：**先把“谁负责、依赖谁、数据归谁、什么不做”定清楚，再进入下层实现。**

---

## 1. 本轮纳入的主路径

只纳入 `XY-DESIGN-004` 中 P0 主路径，以及直接支撑 P0 的最小 P1：

| 编号 | 主路径 | 级别 | 边界范围 | 不纳入 |
|---|---|---|---|---|
| **A** | 书源就绪 | P0 | 书源管理入口 → 导入 Legado JSON → 校验/去重 → 基础编辑/启用/停用/分组 → 保存 | WebDAV 订阅、规则调试、源登录、扫码/高级批量规则 |
| **B** | 找书加书架 | P0 | 发现/搜索 → 书籍详情 → 加入书架 → 更新目录 → 书架可见/分组定位（含书架分组切换与搜索筛选） | 换源、批量下载、系列收纳、首页模块管理、不加入书架的临时阅读 |
| **C** | 阅读续读 | P0 | 书架（或启用的首页最近阅读）→ 打开书 → 加载目录/正文 → 保存进度 → 再次进入恢复 | TTS/朗读、高亮富文本、笔记高级编辑、离线批量下载 |
| **D** | 订阅阅读 | P0 | 订阅入口 → 添加/导入订阅源 → 拉取条目 → 条目列表 → 打开条目（文章/音频/视频/漫画）→ 对应阅读、播放或查看 → 已读/进度保存 | 规则订阅、源登录、源变量、重定向策略、收藏夹高级管理 |
| **E1** | 基础阅读设置 | P0 | 设置 / 阅读页 Aa → 字号、字体、行距、翻页、阅读主题（纸张/护眼/深色）/夜间 → 持久化 → 阅读页生效 | 应用外观定制、主题包、高级排版/漫画设置 |
| **E2** | 基础维护 | P1 | 设置入口 → 缓存清理 / 本地备份恢复 / 书签与阅读记录入口 / 规则管理入口（替换净化/TXT/词典，仅入口） | WebDAV、主题包、AI、Web 服务、文件管理、关于/退出、高级规则编辑 |

> 首页口径：`XY-DESIGN-003 v0.4` 已确定书架为默认首屏、首页可隐藏，因此首页当前按 P1 处理；只有改为默认首屏时，才把“最近阅读/继续阅读 + 推荐入口 + 下拉刷新”升为 P0。
> 分类口径：换源为 P1（不属于 P2，但不进入当前 P0）；本地导入/添加 URL 当前为 P1；详情页 P0 先加入书架再进入阅读。

### 1.1 首页的当前口径

当前 `XY-DESIGN-003 v0.4` 已确定 **书架为默认首屏、首页可隐藏**，因此首页整体按 **P1** 处理，不阻塞 A–D 主路径，也不纳入当前 P0 验收。

若将来改为默认首屏，首页最小边界升级为：**最近阅读/继续阅读 + 一个可用的推荐入口 + 下拉刷新**；统计详情、阅读目标、WebDAV 卡片、首页模块管理、自定义集合仍不进入该边界。

---

## 2. 页面职责边界

### 2.1 书架

| 项目 | 边界 |
|---|---|
| **负责** | 展示书架书籍；分组切换与分组管理（虚拟只读「全部/默认」、自定义分组 CRUD/重排/删除）；书架内搜索/筛选；选择模式批量移动/批量删除；置顶与「全部」非选择态拖拽排序；书籍只读信息面板；书架入口换源（复用候选搜索与切换）；打开书籍阅读；接收其他页面的加入书架结果；触发更新目录 |
| **不负责** | 书源导入与规则解析；搜索页的全局搜索；详情页字段编辑；章节正文抓取实现；进度落库实现 |
| **对外依赖** | `BookRepository`、`ChapterRepository`、`ReadingProgressRepository`、`BookGroupRepository`、导航路由 |
| **不包含** | 私密书架、系列收纳、批量下载、导入导出书架、AI 自动分组；`M2` 布局设置（视图模式/网格列数/封面比例/排序/未读角标）归 P2 |

### 2.2 发现

| 项目 | 边界 |
|---|---|
| **负责** | 展示已启用书源的发现入口；按源/分组筛选；展开分类；打开分类书单；点书进入详情；发现搜索；源置顶/取消置顶与基础信息编辑（名称/备注/分组/探索开关，VS-16） |
| **不负责** | 书源规则编辑、书源启停、源登录；正文抓取与解析；书籍加入书架的持久化 |
| **对外依赖** | `ExploreRepository`（经本域用例）、`ExploreSourceEdit`/`UpdateExploreSource`、`SetExploreSourcePinned`、导航 |
| **不包含** | 源删除/禁用/登录、规则调试、完整发现源管理、P2 高级筛选 |

### 2.3 搜索与书籍详情

| 项目 | 边界 |
|---|---|
| **负责** | 输入关键词、选择搜索范围、展示结果；展示书籍详情；触发加入书架；触发更新目录；加入书架后从详情进入阅读 |
| **不负责** | 书架列表管理；阅读进度保存；书源规则实现；正文排版渲染 |
| **对外依赖** | `SearchRepository`、`BookRepository`、`ChapterRepository`、`BookSourceRepository`（只读）、导航路由 |
| **不包含** | 换源（P1）、评论/段评、AI 简介、复杂筛选与排序扩展 |

> 搜索页与详情页可以同属一个 Feature 边界，也可以拆成两个 Feature；但**详情页只消费 `BookDetail` 读模型，不拥有书籍持久化逻辑**。P0 口径：详情页先加入书架，再进入阅读；不加入书架的临时阅读不纳入本轮边界。

### 2.4 阅读

| 项目 | 边界 |
|---|---|
| **负责** | 打开书籍；展示目录；加载当前章节；翻页/滚动阅读；保存和恢复阅读进度；展示阅读设置入口；触发章节缓存 |
| **不负责** | 书源规则解析；书架列表管理；设置页持久化实现；缓存清理策略；TTS/高亮/笔记处理管线 |
| **对外依赖** | `BookRepository`、`ChapterRepository`、`ReadingProgressRepository`、`ChapterContentPort`、`ReaderSettingsRepository`、`ReadingSessionRecorder`（P1） |
| **不包含** | 听书、背景音乐、复杂标注、内容处理、书内搜索历史管理（P1 可后补） |

### 2.5 订阅

| 项目 | 边界 |
|---|---|
| **负责** | 展示订阅源列表；添加/导入订阅源；刷新订阅；展示条目列表；按条目类型（文章/音频/视频/漫画）打开对应阅读、播放或查看能力；保存已读与条目进度；展示订阅源失败/空状态 |
| **不负责** | RSS/Atom 解析实现；网络抓取实现；数据库迁移；规则订阅、源登录、源变量、重定向策略 |
| **对外依赖** | `SubscriptionRepository`、`FeedFetchPort`、`ArticleContentPort`、导航路由 |
| **不包含** | 规则订阅、OPML 高级分组之外的扩展、源登录、音频/视频播放器深度控制（按条目类型路由到平台播放能力，边界属于 Platform 适配） |

> 订阅域在模型上是多态的（文章/图片/音频/视频/漫画）；本轮边界要求同一套“源 → 条目 → 打开 → 已读/进度”链路，不要求为每种媒体实现独立业务模块。

### 2.6 设置 / 我的

| 项目 | 边界 |
|---|---|
| **负责** | 提供规则/设置/工具入口；E1 基础阅读设置（字号/字体/行距/翻页/阅读主题/夜间）；应用外观基础设置（VS-19：主题模式/全局字体缩放三档/封面显示/书架密度）；E2 缓存概览/分类清理（VS-18）、本地备份/恢复、书签与阅读记录入口、规则管理入口；书源管理入口 |
| **不负责** | 书源管理页面本身的逻辑（归 Source Feature）；规则解析/执行实现（归 Source/Data 与替换净化适配，VS-09/10 已落地）；阅读排版渲染；缓存文件读写实现；网络/数据库直接操作；应用外观不覆盖阅读正文主题/字号 |
| **对外依赖** | `SettingsRepository`、`SystemThemeSource`、`CacheRepository`、`BackupPort`、`BookmarkRepository`、`ReadingRecordRepository`、`BookSourceRepository`（只读入口） |
| **不包含** | WebDAV 远程同步、AI 对话、主题包、Web 服务、文件管理、关于/退出、高级规则编辑、实验室功能 |

> 「我的」只做入口聚合，不拥有一套独立的业务数据；如果拆掉「我的」直接进设置，不影响主路径。替换净化/TXT 目录/词典规则按 P1 归 E2 入口，规则数据归 Source 域；规则管理/替换净化/诊断导出已由 VS-09/10/15 落地，缓存查看与分类清理已由 VS-18 落地（`MaintenancePage` 缓存概览/分 kind 明细/二次确认，`Other` 仅展示），词典查词应用归 VS-21。

### 2.7 首页

> 当前产品基线：书架为默认首屏、首页可隐藏（`XY-DESIGN-003 v0.4`），因此首页当前按 **P1** 处理；只有改为默认首屏时，才把最近阅读/继续阅读 + 推荐入口 + 下拉刷新升为 P0。

| 项目 | 边界 |
|---|---|
| **负责** | 展示最近阅读/继续阅读（≤3 本）；点击回到阅读（打开失败提示且不跳转）；今日阅读目标设置、今日阅读时长/字数与进度；展示可用的推荐入口并按稳定 `source_key` 筛选（刷新失败保留旧推荐与选中源）；把用户导向发现/详情/书架 |
| **不负责** | 自行维护书籍、进度、统计的权威数据；首页模块管理；自定义集合；WebDAV 状态卡；连续天数卡片与「关闭显示首页」开关（`XY-PLAN-007 v1.3 §9` 待确认） |
| **对外依赖** | `ReadingProgressRepository`、`BookRepository`（只读读模型）、`ReadingSessionRepository`（统计读/今日汇总）、`SettingsRepository`（阅读目标）、`LocalDateProvider`（按本地日期取今日）、`BookDiscoveryPort`（推荐源）、`Explore` 导航、`Reading` 导航 |
| **不包含** | 首页模块管理、Banner/榜单模块配置、自定义模块、Dashboard 个性化、备份状态卡 |

---

## 3. Feature 模块与职责

| Feature | 职责边界 | 允许依赖 | 禁止依赖 |
|---|---|---|---|
| `feature/source` | 书源列表、导入、去重、基础编辑、启停、分组 | `BookSourceRepository`、`BookSourceImportPort`、uikit | 书架/阅读/订阅的内部状态 |
| `feature/bookshelf` | 书架展示、分组切换与分组管理、筛选、选择模式批量编辑、拖拽排序、书籍信息、书架入口换源、更新目录触发 | `BookRepository`、`BookGroupRepository`、`ChapterRepository`、`ReadingProgressRepository`（经 Core 用例） | 书源规则实现、阅读渲染实现、直连 SQL/Platform |
| `feature/search` | 搜索入口、结果展示、搜索范围/历史 | `SearchRepository`、导航 | 书架内部状态 |
| `feature/bookdetail` | 详情展示、加入书架、加入书架后进入阅读 | `BookRepository`、`ChapterRepository`、`BookSourceRepository`（只读） | 直接写数据库、抓取正文实现、不加入书架的临时阅读 |
| `feature/explore` | 发现入口、分组、分类书单、源置顶与发现页源基础编辑 | `ExploreRepository`、`UpdateExploreSource`（经 Core 用例）、`SetExploreSourcePinned`、导航 | 书源编辑/登录内部逻辑、直接读写 `SourceStore` |
| `feature/reader` | 目录、正文展示、翻页、进度保存/恢复、设置入口 | `BookRepository`、`ChapterRepository`、`ReadingProgressRepository`、`ChapterContentPort`、`ReaderSettingsRepository` | 其他 Feature 的内部状态、平台渲染内部实现 |
| `feature/subscription` | 订阅源、条目列表、按条目类型打开（文章/音频/视频/漫画）、已读/进度 | `SubscriptionRepository`、`FeedFetchPort`、`ArticleContentPort` | 订阅解析实现、平台播放器内部 |
| `feature/settings` | E1 基础阅读设置与应用外观基础设置（VS-19：主题模式/全局字体缩放/封面显示/书架密度）；E2 缓存概览/分类清理与缓存状态（VS-18）、本地备份恢复、书签/记录入口、规则管理入口；工具入口 | `SettingsRepository`、`SystemThemeSource`、`CacheRepository`、`BackupPort`、`BookmarkRepository`、导航 | 书源管理实现、规则解析执行、数据库直接 |
| `feature/home` | 最近阅读（≤3 本）、今日阅读目标与进度、推荐入口与 `source_key` 筛选、刷新失败保旧 | `ReadingProgressRepository`、`BookRepository`（读模型）、`ReadingSessionRepository`（经 `LoadReadingHome`）、`SettingsRepository`（经目标用例）、`BookDiscoveryPort`（经搜索用例）、导航 | 统计写入内部逻辑、模块管理逻辑、连续天数/首页显隐开关（待确认） |
| `feature/dictionary` | 词典查词展示态与命令（`DictionaryFeature`：`lookup/retry/clear`）；`DictionaryState { query, result, error, status }`、`DictionaryStatus { Idle, Loading, Ready }` | `LookupDictionary`（Core 用例） | 直接访问规则表/执行器、UI 状态、其他 Feature 内部状态 |

### 3.1 Feature 隔离规则

- Feature 之间**禁止直接 import 页面/状态/ViewModel**；
- 跨 Feature 只通过：
  1. App Host 的导航路由；
  2. Core 的 UseCase/端口；
  3. 只读领域模型。
- 一个 Feature 不得直接操作另一个 Feature 的持久化存储；
- 导航参数不携带数据库 Entity，传 ID/只读模型。

---

## 4. Core 边界：领域模型与端口

### 4.1 领域模型边界

以下模型只定义“是什么/不变量”，不在边界文档中规定字段与序列化：

- **Source 域**：`BookSource`、`BookSourceGroup`、`SourceRuleSet`；
- **Library 域**：`Book`、`Chapter`、`BookGroup`、`ReadingProgress`、`Bookmark`；
- **Search/Explore 域**：`SearchQuery`、`SearchResult`、`ExploreEntry`、`ExploreCategory`、`ExploreBook`、`ExploreBookPage`、`ExploreSourceEdit`；
- **Subscription 域**：`SubscriptionSource`、`FeedArticle`、`FeedReadState`；
- **Reader/Statistics 域**：`ReaderSettings`、`ReadingSession`、`DailyReadingTotals`、`ReadingGoal`、`GoalProgress`（VS-20：今日聚合与目标进度）；
- **Dictionary 域（VS-21）**：`DictionaryQuery { text }`（`parse` 仅 trim，空串返回 `ReadingError::InvalidInput("请选择要查询的文字")`）；`DictionaryMatch { rule_id, rule_name, title, definition, source }`；`DictionaryRuleFailure { rule_id, rule_name, message }`（可序列化，作为 `ReadingError::RuleFailed { failures }` 载荷）；`DictionaryLookupResult { query, matched: Option<DictionaryMatch>, attempted_rules: u32 }`（`attempted_rules=0` 表示无启用规则；`matched=None` 且 `attempted_rules>0` 为正常未命中）；
- **Settings/System 域**：`AppSettings`、`BackupManifest`、`CacheScope`、`AppearanceSettings`、`ThemeMode`、`FontScale`、`ShelfDensity`、`SystemTheme`（VS-19，应用外观基础设置与系统主题语义）；`LocalDateProvider`（VS-20 共享时间端口）；
- **Cache 域**：`CacheKind`、`CacheKindSummary`、`CacheOverview`、`CacheClearResult`（VS-18，内容缓存统计/清理模型）。

模型约束：

- Core 模型不包含数据库 Entity、平台路径、HTTP/WebView 类型；
- 外部 Legado JSON 字段名不进入 Core 模型；
- `Book` 不携带 `durChapter*` 进度字段，进度由 `ReadingProgress` 独立表达；
- 订阅条目模型支持内容类型区分，但不把各媒体平台播放器模型放进 Core。

### 4.2 Core 端口边界

端口按能力声明，不在此层展开方法参数：

| 端口 | 归属边界 | 负责 |
|---|---|---|
| `BookSourceRepository` | Source/Data | 书源查询、启用/停用、分组、保存、删除；`set_manual_order`/`set_source_pinned` 单事务置顶排序（只改 `manual_order`，不改 `updated_at`） |
| `BookSourceImportPort` | Source/Data | Legado JSON 兼容导入预检与导入结果 |
| `RuleRepository` | Source/Data | 替换净化 / TXT 目录 / 词典三类规则的 CRUD、排序与启停（VS-09 落地） |
| `BookRepository` | Library/Data | 书架书籍增删查、详情读模型、整书原子替换（书+目录+进度+书签+本地映射）；`set_book_pinned`（同事务取 max 写置顶值，取消写 0 不改 `updated_at`）、`set_books_manual_order`（单事务重排普通值域 `1..=BOOK_PIN_BASE-1`）、`delete_books`（单事务级联批量删除） |
| `BookGroupRepository` | Library/Data | 书架分组与归属：虚拟「全部/默认」汇总 `list_group_summaries`、自定义分组 CRUD/重排/删除、批量移动/默认归属查询；保留名/空名/超长名校验在 Core/Platform 双重约束（VS-17 落地） |
| `ChapterRepository` | Library/Data | 章节目录查询与保存 |
| `BookmarkRepository` | Library/Reader/Data | 书签切换、列表、跳转定位、删除（VS-08 落地，重定位见 VS-11/13/17） |
| `LocalBookFileRepository` | Library/Data | 本地书文件映射保存与查询（VS-13 落地） |
| `LocalTxtParserPort` | Library/Platform | 本地 TXT 读取、编码识别与按规则分章（VS-13 落地） |
| `ReadingProgressRepository` | Reader/Data | 当前章节与位置保存/读取 |
| `ChapterContentPort` | Reader/Data | 章节正文加载与缓存命中 |
| `ChapterLayoutPort` | Reader/Platform | 章节排版/分页布局（Core 端口，平台排版实现） |
| `ChapterTextFilterPort` | Reader/Data | 替换净化执行：标题/正文过滤，不改写原始缓存（VS-10 落地） |
| `ContentCacheRepository` | Cache/Data | 正文/文章/图片/音视频等内容缓存元数据、缓存命中与按 key 清理；`clear_chapter_cache` 兼容委托 `CacheRepository::clear(Some(Chapter))`；不得触碰用户表（VS-18 调整） |
| `ReaderSettingsRepository` | Reader/Data | 全局/书籍阅读设置 |
| `BookDiscoveryPort` | Search/Explore/Data | 实际落地的找书端口：搜索、详情、目录、URL 解析/加入书架（VS-04/VS-13/VS-14 使用）；P1 起四方法带 `&SourceRequestContext`（取消/超时），`search_books` 返回 `SearchBooksResult { items, failures }`（部分失败/全部失败均保留结构化 `SourceFailure`），`fetch_chapters(source_key, book_url, toc_url, ctx)` 防串源，`detail_key` 不透明、`source_key=BookSource.source_url` |
| `SearchRepository` | Search/Data | 目标读模型：搜索历史/结果（规划中，逐步由 `BookDiscoveryPort` 承接） |
| `ExploreRepository` | Explore/Data | 发现入口（仅 enabled+explore）、分类与书单读模型；`force_refresh` 跳过缓存，失败保留旧缓存并返回结构化错误（VS-16 落地） |
| `SubscriptionRepository` | Subscription/Data | 订阅源、条目、已读/进度 |
| `FeedFetchPort` | Subscription/Data | 订阅抓取与解析能力端口；P4 起 Host 注入 `CompositeFeedFetch`：`fixture://` 源走夹具，其余走 `xy-reader-net::feed::RealFeedFetch`（M5-3 自 platform `source_bridge` 迁入新网络层：`NetHttpFetcher::fetch_net` + 新 `parse_feed` 解析 RSS 2.0/Atom 1.0/RDF，20s/8MB/2 attempts，非 2xx/坏 XML 映射固定可读 `SourceFailed` 且不回落夹具；`RefreshSubscription` 失败时保留旧条目/已读/进度并记录 `user_message()` 友好状态）；`enclosure`/`media:*` 暂未映射 |
| `ArticleContentPort` | Subscription/Data | 条目正文/媒体内容加载 |
| `ReadingSessionRepository` | Statistics/Data | 阅读会话写入、汇总重建（记录表 `ReadingSessionRecorder` 为同一职责的落地名）；VS-20 新增 `load_daily_totals(device_id, stat_date)` 与 `list_existing_book_totals(device_id, limit)`（先过滤已删书再截断） |
| `CacheRepository` | Cache/Data | 缓存统计与清理入口（VS-18 落地）：`DefaultCacheRepository` 聚合 `CacheStore`（含 `list_all_cache_entries`）与 `BlobStore`；`overview()` 只读元数据聚合 6 类（未知归 `Other`）；`clear(Option<CacheKind>)` 先 Blob 后删行、失败即停并保留该行返回 `Storage`（带阶段与 key），`Some(Other)` 返回 `InvalidInput`；`ClearChapterCache`/`MaintenanceFeature::clear_chapter_cache` 委托 `clear(Some(Chapter))`；不管理 `cache_entries`（归 `ExploreCacheStore`）与用户表 |
| `BackupPort` | Data/Platform | 本地备份导出/恢复、manifest 校验（VS-06 落地） |
| `DiagnosticsPort` | Diagnostics/Platform | 诊断快照计数采集与报告写入（VS-15 落地，只读聚合，不含正文/规则） |
| `SettingsRepository` | Settings/Data | 非敏感设置读写（`app_settings`）：VS-19 `load_appearance/save_appearance` 写 `"appearance.settings"`，与 `"reader.settings"` 隔离；VS-20 增 `load_reading_goal/save_reading_goal`（`"reading.goal"`）与 `load_stats_local_date_offset_min/save_stats_local_date_offset_min`（`"stats.local_date_offset_min"`，缺失/损坏/越界返回 `None` 触发重算）；缺省默认、外观损坏拒绝、`Clock` 写 `updated_at`；`DefaultSettingsRepository` 复用 `ReaderSettingsStore`，不另造专用 Repository |
| `SystemThemeSource` | Settings/Platform | `current_theme() -> SystemTheme { Light, Dark, Unknown }`；`DesktopSystemThemeSource` Windows 读取 `AppsUseLightTheme` 注册表值，非 Windows/读取失败返回 `Unknown`；System 模式仅 `Dark` 判深，`Light/Unknown` 浅色（VS-19 落地，Feature 不写平台判断） |
| `LocalDateProvider` | Shared/Platform | VS-20：`local_date(at_ms) -> YYYY-MM-DD`、`current_offset_minutes() -> i32`；`DefaultLocalDateProvider` 用系统本地时区，测试用 `FixedOffsetLocalDateProvider`；用于日汇总重建、今日查询与偏移标记比较，禁止 SQL `unixepoch`/`localtime` 归日 |
| `DictionaryRepository` | Dictionary/Data | VS-21：`lookup(query) -> Result<DictionaryLookupResult, ReadingError>`；`xy-reader-store::DefaultDictionaryRepository` 注入 `Arc<dyn RuleRepository>` 与内部 `DictionaryRuleExecutor`（trait 已上移 `xy-reader-model`，store 重导出），读取 `RuleKind::Dict` 启用规则按 `sort_order ASC, name ASC`（Rust 字符串字节序）执行，禁用跳过、首条命中短路、失败收集为 `RuleFailed`，无启用规则返回 `attempted_rules=0`；P4 起 Host 注入 `CompositeDictionaryExecutor`：`fixture://dict` 规则走 `FixtureDictionaryExecutor`（无网络示例词），其余规则走 `xy-reader-rule::RealDictionaryExecutor`（M5-3 迁入新规则层：`http(s)` GET 模板 + XY-IR 显示规则 + 注入 `JsPool`/`HostRuleBridge`，错误压为可读短句不泄露 snippet），不伪造释义 |

Data 层内部数据源窄端口（不是 Core 契约，由 Platform 实现、Data 仓储使用）：`BookStore`、`ChapterStore`、`BookGroupStore`、`BookmarkStore`、`ReadingProgressStore`、`LocalBookStore`、`RuleStore`、`BackupStore`、`BlobStore`、`CacheStore`（VS-18 新增 `list_all_cache_entries` 查询）、`ReaderSettingsStore`（同时供 `DefaultReaderSettingsRepository` 与 `DefaultSettingsRepository` 使用，`app_settings` 整表进备份，VS-20 起含 `"reading.goal"` 与 `"stats.local_date_offset_min"`）、`ReadingSessionStore`（VS-20 增 `load_daily_totals`/`list_existing_book_totals`）、`SourceStore`、`SubscriptionStore`、`ExploreCacheStore`（VS-16 新增，仅读写 `cache_entries`，非内容缓存）；M5-3 起上述 Data 窄端口实现全部归 **`xy-reader-store::SqliteReaderStore`**（原 `xy-reader-data` 与 platform 的 DB/备份/blob/诊断迁入）；`SqliteReaderStore` 持有 `Arc<dyn LocalDateProvider>`（缺省回退 `xy-reader-store::DefaultLocalDateProvider`，系统实现仍可经壳层注入 `xy-reader-platform::DefaultLocalDateProvider`）供会话写入/重建/备份恢复共用。原 Platform `source_bridge/` 已删除：`LegacySourceDiscovery`/`LegacyChapterSource` 仅留在 `xy-reader-app/src/test_support/legacy_bridge/` 作回退对照（依赖 optional `test-support` 的旧 `xy-domain/net/source/js`，M5-5 删除）；真实词典执行器迁至 `xy-reader-rule::RealDictionaryExecutor`（`HttpFetcher`+`JsPool` 由壳层/测试组合根注入）；真实订阅 `RealFeedFetch` 迁至 `xy-reader-net::feed`（实现 Core `FeedFetchPort`）；`xy-reader-platform` 仅保留 `clock/local_date/system_theme`、`lifecycle.rs`（驱动 `xy-reader-model::AppScope`）与 `browser/` 降级占位，不再含数据库/网络/规则/JS 实现与旧 `xy-*` 依赖。**Host/壳层路由保持**：`CompositeBookDiscovery` 按启用真实源动态二选一（否则夹具、失败不回落）、`HostChapterSourceRouter` 做本地/夹具/在线三路正文路由、`CompositeDictionaryExecutor`/`CompositeFeedFetch` 对词典与订阅做 `fixture://`/真实双轨（`XY-IMPL-029`/`030`，M5-3 `XY-IMPL-039` 完成执行器迁移）；无真实源/夹具书仍走夹具；另有 Data 内部执行器窄端口 `DictionaryRuleExecutor`（VS-21，`execute(&DictRule, &str) -> Result<Option<DictionaryMatch>, String>`，保持 `Err(String)` 签名；`FixtureDictionaryExecutor` 仅识别 `url_rule == "fixture://dict"` 的「星阅」「剑」「剑意」，其余词正常未命中，其他规则在夹具实现中返回离线占位错误，由 Host 路由在有真实规则时改由 `RealDictionaryExecutor` 执行）。

端口约束：

- 端口只暴露领域语义，不暴露 SQL、文件路径、HTTP 请求细节；
- Repository 不跨域持有其他域的写权限；需要组合写入时由 UseCase 编排；
- 缓存与用户数据使用不同端口/范围，不能用 `CacheRepository` 操作用户数据；
- `BookSourceImportPort` 承担兼容映射，不允许把 Legado 原始 JSON 透传到 UI。

---

## 5. 数据归属边界

| 数据域 | 权威数据（用户） | 派生/缓存 | 敏感数据 | 所有者 |
|---|---|---|---|---|
| 书架/书籍 | 书架书籍、章节目录、进度、书签、笔记 | 搜索结果、分页缓存、封面缓存 | 私密书内容（P2） | Library/Reader |
| 书源 | 书源、书源分组、替换/TXT/词典规则 | 源测试响应缓存 | 登录态/Cookie（P2） | Source |
| 发现/搜索 | 搜索历史 | 发现源分类/书单（`cache_entries`，TTL 30 分钟，非权威派生缓存，不进备份） | — | Search/Explore |
| 订阅 | 订阅源、已读记录、收藏 | 订阅条目缓存/正文缓存 | 源登录态（P2） | Subscription |
| 统计 | 阅读会话明细 | 日/书聚合统计 | — | Statistics |
| 设置 | 设置项 | 内容缓存元数据 `content_cache_entries` + 缓存 Blob（`CacheRepository` 统计/清理，不进备份；`cache_entries` 为发现/搜索派生缓存） | 密码/Token/凭证引用 | Settings/Platform |
| 首页 | 无独立权威数据 | 最近阅读/推荐读模型 | — | Home（只读组合） |

边界规则：

1. **缓存不得反向成为用户数据**：清除缓存后，书架、进度、书源、订阅源、已读/收藏、设置仍完整；
2. **章节正文、封面、音频等大对象不进入结构化表核心列**，数据库只保存逻辑 key/元数据；具体存储由 Platform 决定；
3. **跨平台共享数据语义、schema 版本和迁移格式**；SQLite 驱动/文件路径由 Platform 实现；
4. **事务边界在 Data/UseCase**：只包本地原子写，不包网络请求；导入/刷新失败必须回滚或保留上次有效数据；
5. **敏感信息不进入普通配置表**：登录态、WebDAV 密码、AI Key 通过平台安全存储引用；
6. **本文不规定具体表名字段**；落地时以 `XY-SPEC-006` 为设计依据、以已发布迁移为准增量实现，不要求一次性重建全部表。

---

## 6. 分层依赖边界

```text
App Host
  ├─ Feature
  │    ├─ Core（领域模型/UseCase/端口）
  │    ├─ uikit
  │    └─ libs
  ├─ Data（Repository 实现，依赖 Core 端口 + Platform 数据源端口）
  └─ Platform（SQLite/网络/文件/渲染/系统服务）
```

允许：

- Feature → Core、Data 端口、uikit、libs；
- Data → Core 模型/端口、Platform 数据源端口、libs；
- Platform → Core 定义的端口、libs；
- App Host → 所有层的装配入口。

禁止：

- Feature → Feature 内部实现；
- Feature → Platform 具体实现（数据库/网络/文件 API）；
- Core → Platform/UI/存储/网络；
- Platform → Feature/Core 业务规则；
- Data → Feature；
- uikit → 任意业务域；
- 任何层直接绕过 Repository 端口访问数据库。

---

## 7. 主路径调用边界

### A. 书源就绪

```text
设置/我的 → feature/source → BookSourceImportPort
→ BookSourceRepository → Platform SQLite
→ 导入结果摘要 → 书源列表可查询/可启用/可基础编辑
```

边界要求：

- 兼容解析在 Data/Adapter，`BookSource` 领域模型不出现 Legado 字段；
- 重复导入按 `source_url` 幂等，失败不写入半条书源；
- 书源管理页面不直接调用网络解析实现。

### B. 找书加书架

```text
发现/搜索 → feature/bookdetail → AddBookToShelf UseCase
→ BookRepository + ChapterRepository
→ 书架可查 → 更新目录 → 书架分组切换/搜索筛选定位
```

边界要求：

- 加入书架由单一 UseCase 组合写入，Feature 不直接操作两个 Repository；
- 详情页不负责实现抓取规则，章节抓取通过 Core 端口调用；
- 搜索结果属于派生数据，不能替代书架权威书籍。

### C. 阅读续读

```text
书架（或启用的首页最近阅读）→ OpenBook UseCase
→ ReadingProgressRepository + ChapterRepository + ChapterContentPort
→ feature/reader 展示
→ 退出/翻页 → SaveReadingProgress UseCase → 持久化
```

边界要求：

- 进度以章节 + 字符偏移/锚点表达，不存页码；
- 正文缓存由 `ChapterContentPort` 访问，清理缓存不影响进度；
- 阅读 Feature 不直接操作数据库或平台渲染引擎。

### D. 订阅阅读

```text
feature/subscription → SubscriptionRepository（源）
→ FeedFetchPort（抓取/解析）→ 条目保存
→ 打开条目（文章/音频/视频/漫画）
→ ArticleContentPort → 对应阅读、播放或查看能力
→ 已读/进度写回 SubscriptionRepository
```

边界要求：

- 抓取解析是 Data/Platform 能力，不进入 UI；
- 刷新失败保留上次有效条目和已读状态；
- 收藏、已读是用户数据，不随缓存清理删除。

### E1. 基础阅读设置（P0）

```text
设置 / feature/reader Aa 面板 → feature/settings 或 reader 设置入口
→ ReaderSettingsRepository → Platform SQLite
→ 阅读页即时生效
```

边界要求：

- 字号、字体、行距、翻页、阅读主题（纸张/护眼/深色）/夜间共享同一持久化配置；
- 阅读主题与 UI 外观主题解耦；
- 设置修改通过只读端口读取最新值，不要求全 Feature 实时广播。

### E2. 基础维护（P1）

```text
feature/settings → SettingsRepository / CacheRepository / ContentCacheRepository
→ BackupPort / BookmarkRepository / 阅读记录入口 / 规则管理入口
→ 设置持久化、缓存概览/分类与全量清理（二次确认，失败不假成功）、本地备份恢复、入口跳转
```

边界要求：

- 清缓存只走 `CacheRepository`/`ContentCacheRepository` 范围，不能触碰用户表或 `cache_entries`；统计只读 `content_cache_entries` 元数据，清理先删 Blob 再删行，失败即停并保留当前行；
- 备份/恢复使用版本化 manifest，导入幂等；
- 替换净化/TXT/词典规则入口与规则数据归 Source 域；规则管理/替换净化/诊断导出已落地（VS-09/10/15），缓存查看与分类清理已落地（VS-18），词典查词应用归 VS-21；
- 阅读记录入口依赖统计切片，未落地前允许只保留入口边界，不伪造数据。

---

## 8. 本轮不做与优先级边界

### 8.1 P1 范围（既定切片与后续切片，不属于 P2）

以下能力已明确归 P1，不进入当前 P0 边界，也不得混入 P2 口径：

- **已由 VS-01～VS-21 落地**：阅读续读、基础阅读设置、书源就绪、找书加书架、订阅阅读、基础维护、统计与首页续读、书签、规则管理、替换净化、换源、书架置顶/删除、本地导入/添加 URL、首页补全、导出与诊断；发现页与源置顶（VS-16）；书架分组管理/编辑态批量编辑/拖拽排序/书籍信息/书架入口换源（VS-17）；缓存概览/分 kind 明细/分类与全量清理/失败提示（VS-18）；应用外观基础设置（主题模式/全局字体缩放/封面开关/书架密度，VS-19，不宣称 S14/S21 全量）；首页今日阅读目标设置/进度、刷新失败保旧、同名源按 `source_key`（VS-20，不宣称 P4 全量）；词典查词（候选 A 长按选词 + 就近操作条「复制｜查词」、规则匹配展示与四态浮层，VS-21；P4 起真实规则与夹具双轨已接，见 `XY-IMPL-030`）；
- **尚未落地的 P1**：无（`XY-PLAN-006` VS-16～VS-21 已全部落地）；横切：`XY-PLAN-008` P1～P4 全部落地（Core/Data 契约、Platform 适配与 `QuickJsEvaluator` JS 规则、Host 双轨与 UI 失败提示、真实词典/订阅与旧引擎兼容回归，`XY-IMPL-027`～`030`）；UI 在线异步化已完成（`XY-IMPL-031/032`，连接级取消与主线程耗时/并发压测留 R-2）；M5-1 真实外网 R-1 已通过并支撑 G0-A Go（M5-7 全量复跑待做）；`tools/ui_gate.py` 与 `tools/engine_gate.py` v1.4 已落地，R-5 的完整 11 crate + 2 壳门禁与 CI 实跑归 M5-6；自签证书与 Windows/Android 实机仍未验证；
- **M5-2 名称与依赖映射（2026-12-26，`XY-IMPL-038`）**：`xy-reader-core` 剩余用例 + `xy-reader-feature` + `xy-reader-host` 已合并为 **`xy-reader-app`**；`xy-reader-app` 默认正常依赖只允许 `xy-reader-model`（模型/端口/错误），不依赖 `data/platform/rule/js/net/source` 实现 crate 与旧 `xy-*`；`xy-reader-data`/`xy-reader-platform` 改依赖 `xy-reader-model` 端口；具体存储/平台/新引擎实现由壳层组合根（`apps/reader-slice/src/composition/`，M5-6 改名 `apps/reader-desktop`）经 `ReaderAppParts` 注入；旧三 crate 已移出 workspace members 并归档 tag `archive-e6-m5-2-core-feature-host`@`89eb312`；
- **M5-3 存储与平台收口（2026-12-26，`XY-IMPL-039`，`618605f`）**：`xy-reader-data` 与 platform 的 DB/备份/blob/诊断合并为 **`xy-reader-store`**（默认只依赖 `xy-reader-model`；`compat-ports` 仅过渡承接排版/本地 TXT，M5-4 迁出）；`xy-reader-platform` 去 `source_bridge/` 与旧 `xy-*`、仅保留系统能力+`lifecycle.rs`+`browser/` 占位；`AppScope` 迁 `xy-reader-model`；词典真实执行器迁 `xy-reader-rule`、订阅解析/抓取迁 `xy-reader-net::feed`；生产壳层 Native-only，Legacy 仅 app `test-support` 回退对照（M5-5 删除）；旧 `xy-reader-data` 已移出 members（21 成员）；schema 仍 v11 无 `0012+`；后续 M5-4 迁移 text/local/render 并删除 store `compat`；
- **M5-4 文本/本地/渲染迁移（2026-12-27，`XY-IMPL-055`，`b8b163a`）**：旧 `xy-text`/`xy-local`/`xy-render` 已迁入 **`xy-reader-text` / `xy-reader-local` / `xy-reader-render`**（旧目录删除，归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`）；store `compat-ports` 与 `src/compat/` 删除，store 正常依赖仅 `xy-reader-model`；`xy-reader-platform` 正常依赖改为 `model + text`，不再依赖旧三 crate；`PageFrame`/`ReaderSurface` 与 `LocalBookStore` trait 上移 `xy-reader-model` 并保留兼容重导出；`engine_gate` 升至 v1.4（22 members，9 引擎 crate），根 484 + local 15 通过，Android 11 核心 crate check 通过，UI/`layout.rs` 零 diff，schema v11 不变；切片 `cargo check --tests` 通过，8 GiB 主机基于 `a1c8a89` 补跑全量 24 passed / 2 ignored 通过（`7fd2c3c`）；旧四件与 app `test-support` 的 `Legacy` 回退仍待 M5-5 删除（`platform::source_bridge` 已于 M5-3 删除）；
- **P0 缺口**：发现页（入口/分组/分类书单/发现搜索）→ 已由 **VS-16** 落地；
- 换源、本地导入/添加 URL 当前均按 P1，不纳入当前 P0 最小边界。

### 8.2 P2 边界

以下能力不进入当前设计边界，不得以“顺便做”为由进入当前 Feature：

- 首页模块管理、自定义集合、Dashboard 个性化、WebDAV 卡片；
- WebDAV 远程同步、备份；
- AI 对话、AI 分组、AI 摘要；
- TTS/朗读、配音、BGM、语音角色；
- 私密书架/生物识别、系列收纳、批量下载、书架导入导出；
- 订阅规则订阅、源登录、源变量、布局切换、重定向策略、分享/外部浏览器、朗读、视频播放器增强；
- 发现源登录/删除/规则调试；
- 高亮标签规则、文件管理、Web 服务、关于/退出、主题包、实验室功能、日志中心；
- 段评、复杂搜索筛选/高级排序；
- 在线词典/AI 释义/划词翻译（VS-21 只做本地词典规则应用）。

> 例外：若某个 P2 能力被当前主路径验收直接依赖，必须先走设计变更记录，补充到本文对应边界，再实现。

## 8.3 后续切片映射

| 切片 | 优先级 | 覆盖边界 | 依据 |
|---|---|---|---|
| VS-16 | P0 | 发现页：入口/分组/分类书单/发现搜索/刷新/源置顶（已完成） | §2.2、`XY-PLAN-006` |
| VS-17 | P1 | 书架分组 CRUD、多选、拖拽排序、书籍信息、书架换源（已完成） | §2.1、§8.1 |
| VS-18 | P1 | `CacheRepository` 统计/明细与清理失败提示（已完成） | §2.6、§4.2、§8.1 |
| VS-19 | P1 | 应用外观基础设置、封面/书架设置（与阅读主题解耦） | §2.6、`XY-PLAN-006` |
| VS-20 | P1 | 今日阅读目标（P1）、首页刷新保旧/源定位/最近阅读修复 | §2.7、`XY-PLAN-006` |
| VS-21 | P1 | 词典查词应用（选词入口 + 规则匹配展示） | §2.4、§8.1 |

---

## 9. 边界验收标准

只验收“边界是否成立”，不验收像素与实现细节：

| 编号 | 验收点 |
|---|---|
| A | 合法书源可导入并可见/可启用/可基础编辑；重复导入幂等；非法导入失败且不写脏数据 |
| B | 从发现/搜索/详情加入书架后，书架可查、可分组切换与搜索筛选，目录可更新；详情页不加入书架不进入 P0 阅读 |
| C | 打开书可读；退出重进恢复章节与位置；清缓存不丢进度 |
| D | 添加/导入订阅源后可刷新条目；打开文章/音频/视频/漫画条目后可进入对应能力并保存已读/进度 |
| E1 | 基础阅读设置跨重启保留，阅读主题与 UI 主题解耦 |
| E2 | 清缓存只清缓存；本地备份恢复可找回用户数据；规则/记录入口不伪造数据 |
| 架构 | Feature 无横向依赖；UI 不直连数据库/网络；Core 无平台类型；缓存与用户数据隔离 |
| 范围 | 每个 Feature 的“负责/不负责”与本文一致，P2 未混入本轮 |

---

## 10. 复核记录

复核时间：2026-12-24  
复核范围：对照 `XY-DESIGN-004 v1.1`、`XY-DESIGN-003 v0.4`、`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ENG-001 v1.0`、`XY-SPEC-006 v1.0`。

### 复核结果

1. **主路径覆盖**：A、B、C、D、E1、E2 均已落实到页面、Feature、Core 端口和数据域；A 补书源基础编辑，B 补书架分组切换/搜索筛选，D 补文章/音频/视频/漫画打开分支；
2. **边界闭合**：书架、发现、搜索/详情、阅读、订阅、设置、首页均有“负责/不负责/依赖/不包含”四类边界；
3. **架构一致**：遵循 5 层 + uikit/libs；数据库归 Platform；Repository/SSOT/缓存隔离符合 `XY-ARCH-003/004` 与 `XY-SPEC-006`；补 `ContentCacheRepository` 端口；
4. **未越界画细节**：本文未规定页面布局、视觉参数、DDL、索引、算法、函数签名；具体实现留给下层设计；
5. **已修正的边界点**：
   - 首页当前按 P1 处理（书架为默认首屏），仅改为默认首屏时升级为 P0；
   - E 拆分为 E1 基础阅读设置（P0）与 E2 基础维护（P1）；
   - 详情页明确“先加入书架再进入阅读”，删除临时阅读的 P0 口径；
   - 换源统一为 P1（不属于 P2，不进入当前 P0）；本地导入/添加 URL 当前 P1；
   - 阅读主题、应用外观、主题包分层；
   - 搜索与详情拆为独立 Feature 边界，详情不拥有书籍持久化；
   - Source Feature 与 Settings 入口分离，设置页只做入口聚合；
   - 订阅多态模型纳入领域边界，但播放/查看平台能力留在 Platform 适配；
   - 阅读进度独立于 `Book`，正文缓存独立于用户数据。

复核结论：**通过，可作为后续 UseCase、接口、迁移和页面实现的边界基线。**

---

## 11. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 建立 A–E 主路径的页面、Feature、Core 端口、数据归属与依赖边界；完成复核并记录通过结论 |
| v1.1 | 2026-12-24 | 路径复核修订：E 拆 E1/E2；A 补基础编辑；B 补书架分组/搜索筛选；D 补媒体分支；明确首页当前 P1、详情先加书架、换源 P1、本地导入 P1；补 `ContentCacheRepository` 端口并拆分 P1/P2 边界 |
| v1.2 | 2026-12-24 | 文档同步：补齐已落地/规划端口（Bookmark/Local*/Rule/ChapterTextFilter/ReadingSession/Diagnostics 等）与 Data 内部 Store；将发现页列为 P0 缺口，今日阅读目标与拖拽排序统一为 P1 并映射到 `XY-PLAN-006 v1.0` VS-16～VS-21；登记应用诊断报告导出为 P1 |
| v1.2（同步） | 2026-12-25 | VS-16 落地同步：§2.1 拖拽排序注记归 VS-17；§2.2 纳入源置顶/发现页基础编辑并收口依赖；§3 `feature/explore` 依赖；§4.1 补 `ExploreBook`/`ExploreBookPage`/`ExploreSourceEdit`；§4.2 `ExploreRepository` 落地、`BookSourceRepository` 置顶、`ExploreCacheStore` 与 `CacheRepository` 聚合口径；§5 发现派生缓存归 `cache_entries` |
| v1.2（同步） | 2026-12-25 | VS-17 落地同步：§2.1 书架负责/不包含更新（分组管理、选择批量编辑、拖拽排序、书籍信息、书架入口换源；M2 归 P2）；§3 `feature/bookshelf` 职责与依赖；§4.2 `BookRepository` 置顶/重排/批量删除与 `BookGroupRepository` 分组 CRUD/虚拟汇总边界 |
| v1.2（同步） | 2026-12-25 | VS-18 落地同步：§2.6 维护页负责/边界；§3 `feature/settings` 缓存概览与分类清理；§4.1 登记 Cache 域模型；§4.2 `CacheRepository` 聚合 `CacheStore`（含 `list_all_cache_entries`）+`BlobStore` 口径、`ContentCacheRepository`/`ClearChapterCache` 委托；§5 内容缓存元数据归属；§7 E2 清理/失败语义 |
| v1.2（同步） | 2026-12-25 | VS-19 落地同步：§2.6 设置页负责/依赖补应用外观基础设置与 `SystemThemeSource`；§3 `feature/settings` 职责与允许依赖；§4.1 登记 `AppearanceSettings`/`ThemeMode`/`FontScale`/`ShelfDensity`/`SystemTheme`；§4.2 `SettingsRepository` 外观方法与 `"appearance.settings"` 隔离、新增 `SystemThemeSource` 端口、`ReaderSettingsStore` 双用 |
| v1.2（同步） | 2026-12-25 | VS-20 落地同步：§2.7 首页负责/不负责/依赖（目标、进度、`source_key` 筛选、刷新保旧、最近阅读 ≤3；连续天数与关闭首页开关待确认）；§3 `feature/home` 依赖与职责；§4.1 登记 `DailyReadingTotals`/`ReadingGoal`/`GoalProgress` 与 `LocalDateProvider`；§4.2 扩展 `ReadingSessionRepository`、`SettingsRepository` 并新增 `LocalDateProvider` 端口，Platform Store 持有 provider 在 Rust 按本地日期聚合 |
| v1.2（同步） | 2026-12-25 | VS-21 词典查词落地同步：§3 登记 `feature/dictionary` 职责与依赖（只依赖 `LookupDictionary`）；§4.1 补 Dictionary 域四模型（查询词/命中/失败/结果三态）；§4.2 增补 `DictionaryRepository` 端口与 Data 内部 `DictionaryRuleExecutor`（`FixtureDictionaryExecutor` 仅 `fixture://dict` 示例词，其他规则结构化失败，不伪造释义）；§8.1 标记 VS-21 已落地、`XY-PLAN-006` 既定 VS-16～VS-21 切片全部落地 |
| v1.2（同步） | 2026-12-25 | 真实源接入准备 P1/P2 同步：§4.2 更新 `BookDiscoveryPort` 契约（`SourceRequestContext`/`SearchBooksResult`/`fetch_chapters` 防串源/不透明 `detail_key`），登记 Platform `source_bridge`（`LegacySourceDiscovery`/`LegacyChapterSource`，无 JS，依赖 `xy-domain`/`xy-net`/`xy-source`，Host 接线留 P3）；§8.1 标记 P1/P2 已落地、P2b/P3/P4 待做 |
| v1.2（同步） | 2026-12-25 | 真实源接入准备 P2b 同步：§4.2 Platform `source_bridge` 生产路径注入 `QuickJsEvaluator`（3s/64MB、取消可中断规则 JS、字段级 JS 异常转 `Script`），依赖 allowlist 增加 `xy-js`；§8.1 标记 P2b 已落地、P3/P4 待做；Host/UI 仍夹具 |
| v1.2（同步） | 2026-12-25 | 真实源接入准备 P3 同步：§4.2 登记 Host `CompositeBookDiscovery` 双轨发现（启用真实文本源只走真实、否则夹具、失败不回落）与 `HostChapterSourceRouter` 本地/夹具/在线三路正文；§8.1 标记 P3 已落地（`XY-IMPL-029`），仅 P4 待做；UI 主线程同步调用在线路径列为已知边界 |
| v1.2（同步） | 2026-12-25 | 真实源接入准备 P4 同步：§4.2 登记 `RealDictionaryExecutor`/`RealFeedFetch`、Host `CompositeDictionaryExecutor`/`CompositeFeedFetch` 双轨与 `xy-rule` 直接依赖，更新 `DictionaryRepository`/`FeedFetchPort` 口径；§8.1 标记 P1～P4 全部落地，剩余横切为 UI 主线程异步化与架构门禁 |
| v1.2（同步） | 2026-12-26 | M5-2 应用层合并同步（`XY-IMPL-038`）：§8.1 补名称/依赖映射——`xy-reader-core` 剩余用例 + `xy-reader-feature` + `xy-reader-host` → `xy-reader-app`，app 默认依赖仅 `xy-reader-model`，组合根归壳层 `apps/reader-slice/src/composition/`，data/platform 改依赖 model 端口，旧三 crate 归档 tag `archive-e6-m5-2-core-feature-host`@`89eb312`；`XY-ARCH-008`、`XY-SPEC-003 §2.12/§2.13` 应用层载体同步 |
| v1.2（同步） | 2026-12-27 | M5-4 文本/本地/渲染迁移同步（`XY-IMPL-055`，`b8b163a`）：§8.1 增 M5-4 记录——`xy-text`/`xy-local`/`xy-render` → `xy-reader-text`/`xy-reader-local`/`xy-reader-render`，store `compat-ports` 删除，`xy-reader-platform` 正常依赖改为 `model + text`，`PageFrame`/`ReaderSurface` 与 `LocalBookStore` 上移 model；`engine_gate` v1.4，根 484 + local 15，Android 11 核心 crate check 通过，UI 零 diff，schema v11；切片全量测试待 8 GiB 主机补跑 |
| v1.2（同步） | 2026-12-27 | M5-4 切片全量补跑合入（`7fd2c3c`）：8 GiB 主机基于 `a1c8a89` 执行 `apps/reader-slice` 全量测试通过（`24 passed / 0 failed / 2 ignored`，证据 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`）；§8.1 M5-4 验证边界更新为全量通过，`platform::source_bridge` 已于 M5-3 删除，M5-5 剩余旧四件与 app `test-support` Legacy 退场 |
| v1.2（同步） | 2026-12-27 | 文档一致性复核：§8.1 清除“UI 主线程同步调用未改/架构门禁未开始/真实外网未验证”的过期表述，同步 UI 异步化完成、M5-1 真实外网 R-1 通过、`ui_gate`+`engine_gate` v1.4 落地与 M5-6/R-5 剩余范围；明确 `platform::source_bridge` 已于 M5-3 删除，M5-5 剩余旧四件与 app `test-support` Legacy |
| v1.2（同步） | 2026-12-27 | M5-5 旧引擎与 Legacy 退场当前状态同步（`XY-IMPL-056`，`f98d456`，`remote-m5-5.md`）：§8.1 追加 M5-5 完成事实——11 个旧 `xy-*` crate 与 `EngineBackend::Legacy`/app `test-support/legacy_bridge` 已删除，members=14、`engine_gate` v1.5 旧边 0、`pre-e6-m5` 回退演练通过；根 84 目标 396 passed / 切片 24 passed 2 ignored、UI/schema v11 零改动；历史数字与旧哈希不改写 |
| v1.2（同步） | 2026-12-27 | M5-6 壳改名/`xy-doctor`/门禁与 CI 扩写同步（`XY-IMPL-057`，`task/m5-6-8fe4252`）：§8.1 追加 M5-6 完成事实——`apps/reader-slice` 改名 `apps/reader-desktop`（UI 49 文件哈希一致、`app.slint=741`）、新增根成员 `apps/xy-doctor` 只读诊断（env/schema/migrations/cache/sources/diagnostics，7 项冒烟）、`engine_gate` v1.6（11 crate + 2 壳，members=15，0/0）、`ui_gate` 741 0/0、`cfg(target_os)` 字体选择器迁入 `xy-reader-platform::fonts`；根 88 目标 403 passed / 0 failed（root 1 项 `nobody` 复验）、桌面壳 24/2 ignored；CI 等价命令本机留证（无托管 CI 实跑） |
| v1.2（同步） | 2026-12-28 | UI 后端缺口第三批（XY-PLAN-021 §8）同步：`ChapterTextFilterPort::filter_chapter` 返回的 `FilteredChapterText` 增 `warning` 降级提示字段，`ReplaceRuleTextFilter` 规则读取失败/无效正则或范围规则跳过时透传；`LoadChapter`/`ReaderFeature`/`ReaderUi` 以 `filter_warning`/`filter-warning` 透传到阅读页顶部警告条，不阻断正文也不写回原始缓存；其余端口/依赖边界不变，schema v11 |
| v1.2（同步） | 2026-12-28 | UI 后端缺口第四批（XY-PLAN-021 §9）同步：`CacheRepository::chapter_cached` 只读查询当前书/章缓存真实存在性，Store 复用章节缓存键，App `ChapterCacheExists` 由 Host `chapter_cached` 暴露，阅读缓存浮层不再依赖 `ChapterContent.cached`；维护页投影 `CacheKindRow.enabled`、书架 `active-group-code` 与搜索 `empty-kind` 属 UI 投影增量；端口/依赖边界、schema v11 不变 |

## 同步注记（2026-12-28，UI 后端缺口第五批 P4，`XY-PLAN-021 §10`）

- 导入本地 TXT/URL、维护页概览/清理、诊断导出、阅读搜索统一经 `AsyncTasks` 后台执行，UI 回调只做 busy/代次/反馈槽与投影，提交失败须安全错误回退并复位 loading/busy；`XY-ARCH-011 §1.2/§6.1` 的 UI 线程不阻塞要求在同一批落地。
- 词典查词取消令牌由 UI/Feature 贯通 `DictionaryRepository::lookup_with_cancel` → `DictionaryRuleExecutor::execute_with_cancel` → `HttpFetcher::fetch`，关闭/重试/换词/离页取消在途任务释放 worker。
- 书架本地封面：`show_covers=false` 不读盘；后台仅做 `metadata` 文件探测与缓存/去重，`slint::Image::load_from_path` 因 Slint Image 非 Send 仍在 UI 线程每路径一次解码（如实边界，不宣称完全后台解码）。
- `AsyncTasks` 工作线程创建失败/池断开/提交失败必须显式回退，不再吞掉 `spawn` 返回值；维护 Feature 拆分为 `maintenance.rs`+`maintenance_tasks.rs` 以满足新文件 ≤400 行门禁，职责边界不变；schema v11、依赖与端口边界不变。

## 补充注记（2026-12-28，P5-C，`XY-PLAN-021 §13`）

- 缓存边界：`CacheRepository::clear_book` 聚合 `CacheStore` 与 `BlobStore` 清理指定书缓存，删书/批量删书用例与换源用例在各自事务/流程中调用；`BookStore` 删除书时仍清理 `content_cache_entries` 索引行，不改变 schema v11 与模块依赖。
- 诊断边界：`DiagnosticSnapshot` 扩展为 22 表计数+最近错误摘要，Store 只读采集；`xy-doctor`/报告导出复用同一快照，平台能力矩阵为静态基线说明（不代表本机实测）。
- 发现缓存边界：派生缓存键纳入书源版本与 explore 入口长度指纹，源更新/导入后自然失效；分组筛选/状态校正由 ExploreFeature 处理，不新增仓储端口。
- 书架/导入边界：`AddBookToShelf` 与 `ImportLocalTxtBook` 增加分组依赖用于首次导入归入现有「文学」组；`normalize_legacy_builtin_groups` 仅只读兼容归一旧库 `is_builtin/group_code`，不新增迁移。
