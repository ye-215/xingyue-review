# XY-ARCH-005：主路径边界与模块职责 v1.1

> 性质：自上而下的主路径边界设计（只定边界，不画细节）
> 输入依据：`XY-DESIGN-004 v1.1`（页面主路径）、`XY-ARCH-003 v1.1`（结构体系）、`XY-ARCH-004 v1.0`（多平台分档）、`XY-ENG-001 v1.0`（命名规范）、`XY-SPEC-006 v1.0`（数据库设计）
> 日期：2026-12-24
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
| **负责** | 展示书架书籍；分组切换；书架内搜索/筛选；打开书籍阅读；接收其他页面的加入书架结果；触发更新目录 |
| **不负责** | 书源导入与规则解析；搜索页的全局搜索；详情页字段编辑；章节正文抓取实现；进度落库实现 |
| **对外依赖** | `BookRepository`、`ChapterRepository`、`ReadingProgressRepository`、`BookGroupRepository`、导航路由 |
| **不包含** | 私密书架、系列收纳、批量下载、拖拽排序、导入导出书架、AI 自动分组 |

### 2.2 发现

| 项目 | 边界 |
|---|---|
| **负责** | 展示已启用书源的发现入口；按源/分组筛选；展开分类；打开分类书单；点书进入详情；发现搜索 |
| **不负责** | 书源规则编辑、书源启停、源登录；正文抓取与解析；书籍加入书架的持久化 |
| **对外依赖** | `ExploreRepository`、`BookSourceRepository`（只读）、`BookDetail` 导航、`Search` 导航 |
| **不包含** | 源置顶/删除/登录、规则调试、发现源管理、P2 高级筛选 |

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
| **负责** | 提供规则/设置/工具入口；E1 基础阅读设置（字号/字体/行距/翻页/阅读主题/夜间）；E2 缓存清理、本地备份/恢复、书签与阅读记录入口、规则管理入口；书源管理入口 |
| **不负责** | 书源管理页面本身的逻辑（归 Source Feature）；规则解析/执行实现（P1 后续边界）；阅读排版渲染；缓存文件读写实现；网络/数据库直接操作 |
| **对外依赖** | `SettingsRepository`、`CacheRepository`、`BackupPort`、`BookmarkRepository`、`ReadingRecordRepository`、`BookSourceRepository`（只读入口） |
| **不包含** | WebDAV 远程同步、AI 对话、主题包、Web 服务、文件管理、关于/退出、高级规则编辑、实验室功能 |

> 「我的」只做入口聚合，不拥有一套独立的业务数据；如果拆掉「我的」直接进设置，不影响主路径。替换净化/TXT 目录/词典规则按 P1 归 E2 入口，规则数据归 Source 域，当前 P0 不实现列表/编辑 UI，具体 Feature 与数据表在 P1 设计阶段确定。

### 2.7 首页

> 当前产品基线：书架为默认首屏、首页可隐藏（`XY-DESIGN-003 v0.4`），因此首页当前按 **P1** 处理；只有改为默认首屏时，才把最近阅读/继续阅读 + 推荐入口 + 下拉刷新升为 P0。

| 项目 | 边界 |
|---|---|
| **负责** | 展示最近阅读/继续阅读；点击回到阅读；展示可用的推荐入口；把用户导向发现/详情/书架 |
| **不负责** | 自行维护书籍、进度、统计的权威数据；首页模块管理；自定义集合；WebDAV 状态卡；阅读目标 |
| **对外依赖** | `ReadingProgressRepository`、`BookRepository`（只读读模型）、`Explore` 导航、`Reading` 导航、`ReadingSessionRepository`（P1 统计） |
| **不包含** | 首页模块管理、Banner/榜单模块配置、自定义模块、Dashboard 个性化、备份状态卡 |

---

## 3. Feature 模块与职责

| Feature | 职责边界 | 允许依赖 | 禁止依赖 |
|---|---|---|---|
| `feature/source` | 书源列表、导入、去重、基础编辑、启停、分组 | `BookSourceRepository`、`BookSourceImportPort`、uikit | 书架/阅读/订阅的内部状态 |
| `feature/bookshelf` | 书架展示、分组切换、筛选、更新目录触发 | `BookRepository`、`BookGroupRepository`、`ChapterRepository` | 书源规则实现、阅读渲染实现 |
| `feature/search` | 搜索入口、结果展示、搜索范围/历史 | `SearchRepository`、导航 | 书架内部状态 |
| `feature/bookdetail` | 详情展示、加入书架、加入书架后进入阅读 | `BookRepository`、`ChapterRepository`、`BookSourceRepository`（只读） | 直接写数据库、抓取正文实现、不加入书架的临时阅读 |
| `feature/explore` | 发现入口、分组、分类书单 | `ExploreRepository`、导航 | 书源编辑/登录内部逻辑 |
| `feature/reader` | 目录、正文展示、翻页、进度保存/恢复、设置入口 | `BookRepository`、`ChapterRepository`、`ReadingProgressRepository`、`ChapterContentPort`、`ReaderSettingsRepository` | 其他 Feature 的内部状态、平台渲染内部实现 |
| `feature/subscription` | 订阅源、条目列表、按条目类型打开（文章/音频/视频/漫画）、已读/进度 | `SubscriptionRepository`、`FeedFetchPort`、`ArticleContentPort` | 订阅解析实现、平台播放器内部 |
| `feature/settings` | E1 基础阅读设置；E2 缓存清理、本地备份恢复、书签/记录入口、规则管理入口；工具入口 | `SettingsRepository`、`CacheRepository`、`BackupPort`、`BookmarkRepository`、导航 | 书源管理实现、规则解析执行、数据库直接 |
| `feature/home` | 最近阅读、推荐入口 | `ReadingProgressRepository`、`BookRepository`（读模型）、导航 | 统计写入内部逻辑、模块管理逻辑 |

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
- **Search/Explore 域**：`SearchQuery`、`SearchResult`、`ExploreEntry`、`ExploreCategory`；
- **Subscription 域**：`SubscriptionSource`、`FeedArticle`、`FeedReadState`；
- **Reader 域**：`ReaderSettings`、`ReadingSession`；
- **Settings/System 域**：`AppSettings`、`BackupManifest`、`CacheScope`。

模型约束：

- Core 模型不包含数据库 Entity、平台路径、HTTP/WebView 类型；
- 外部 Legado JSON 字段名不进入 Core 模型；
- `Book` 不携带 `durChapter*` 进度字段，进度由 `ReadingProgress` 独立表达；
- 订阅条目模型支持内容类型区分，但不把各媒体平台播放器模型放进 Core。

### 4.2 Core 端口边界

端口按能力声明，不在此层展开方法参数：

| 端口 | 归属边界 | 负责 |
|---|---|---|
| `BookSourceRepository` | Source/Data | 书源查询、启用/停用、分组、保存、删除 |
| `BookSourceImportPort` | Source/Data | Legado JSON 兼容导入预检与导入结果 |
| `BookRepository` | Library/Data | 书架书籍增删查、详情读模型 |
| `BookGroupRepository` | Library/Data | 书架分组与归属 |
| `ChapterRepository` | Library/Data | 章节目录查询与保存 |
| `ReadingProgressRepository` | Reader/Data | 当前章节与位置保存/读取 |
| `SearchRepository` | Search/Data | 关键词搜索、搜索历史、结果读模型 |
| `ExploreRepository` | Explore/Data | 发现入口、分类与书单读模型 |
| `SubscriptionRepository` | Subscription/Data | 订阅源、条目、已读/进度 |
| `FeedFetchPort` | Subscription/Data | 订阅抓取与解析能力端口 |
| `ArticleContentPort` | Subscription/Data | 条目正文/媒体内容加载 |
| `ChapterContentPort` | Reader/Data | 章节正文加载与缓存命中 |
| `ContentCacheRepository` | Cache/Data | 正文/文章/图片等内容缓存元数据、缓存命中与按 key 清理；不得触碰用户表 |
| `ReaderSettingsRepository` | Reader/Data | 全局/书籍阅读设置 |
| `ReadingSessionRecorder` | Statistics/Data | 阅读会话记录与统计聚合（P1） |
| `CacheRepository` | Data/Platform | 缓存范围统计与清理入口（聚合/调度 `ContentCacheRepository` 与文件缓存的清理范围） |
| `BackupPort` | Data/Platform | 本地备份导出/恢复（P1） |
| `SettingsRepository` | Data/Platform | 非敏感设置读写 |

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
| 发现/搜索 | 搜索历史 | 发现入口/书单临时结果 | — | Search/Explore |
| 订阅 | 订阅源、已读记录、收藏 | 订阅条目缓存/正文缓存 | 源登录态（P2） | Subscription |
| 统计 | 阅读会话明细 | 日/书聚合统计 | — | Statistics |
| 设置 | 设置项 | 缓存 | 密码/Token/凭证引用 | Settings/Platform |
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
→ 设置持久化、缓存清理、本地备份恢复、入口跳转
```

边界要求：

- 清缓存只走 `CacheRepository`/`ContentCacheRepository` 范围，不能触碰用户表；
- 备份/恢复使用版本化 manifest，导入幂等；
- 替换净化/TXT/词典规则只做 P1 入口聚合，规则数据归 Source 域，具体 Feature/数据表在 P1 设计阶段补充；
- 阅读记录入口依赖统计切片，未落地前允许只保留入口边界，不伪造数据。

---

## 8. 本轮不做与优先级边界

### 8.1 非本轮 P1（后续切片，不属于 P2）

以下能力已明确归 P1，不进入当前 P0 边界，也不得混入 P2 口径：

- 换源；
- 书架长按管理（置顶/删除/书籍信息）、分组管理、本地导入/添加 URL；
- 首页最近阅读/继续阅读、统计、推荐入口、源切换；
- 替换净化、TXT 目录规则、词典规则；
- 阅读记录与书签入口（依赖统计/书签数据落地）。

### 8.2 P2 边界

以下能力不进入本轮设计边界，不得以“顺便做”为由进入当前 Feature：

- 首页模块管理、自定义集合、Dashboard 个性化、阅读目标、WebDAV 卡片；
- WebDAV 远程同步、备份；
- AI 对话、AI 分组、AI 摘要；
- TTS/朗读、配音、BGM、语音角色；
- 私密书架/生物识别、系列收纳、批量下载、拖拽排序、书架导入导出；
- 订阅规则订阅、源登录、源变量、布局切换、重定向策略、分享/外部浏览器、朗读、视频播放器增强；
- 发现源登录/删除/规则调试；
- 高亮标签规则、文件管理、Web 服务、关于/退出、主题包、实验室功能；
- 段评、复杂搜索筛选/高级排序。

> 例外：若某个 P2 能力被当前主路径验收直接依赖，必须先走设计变更记录，补充到本文对应边界，再实现。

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