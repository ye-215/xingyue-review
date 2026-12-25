# XY-ARCH-002：功能模块边界与演进规划 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-002 |
| 日期 | 2026-12-23 |
| 状态 | 建议稿（与 `XY-ARCH-001` 配套；尚未落地代码迁移） |
| 范围 | 核心 workspace 各应用服务、`apps/android` 前端 Feature、跨模块数据与缓存边界 |
| 关联文档 | `XY-ARCH-001`、`XY-DESIGN-001`、`XY-DESIGN-003`、`XY-SPEC-001`、`XY-SPEC-003`、`XY-PLAN-005` |

> 本文汇总 2026-12-23 关于内核与前端、阅读排版、源体系及各功能模块的架构讨论，作为 `XY-ARCH-001` 的模块级展开。当前仅作为建议与排期依据，不改变现有发布版本。

## 1. 总原则

1. **逻辑分层必须，物理拆分渐进**
   - 内核与前端解耦：内核不依赖 Slint、窗口、JNI、Activity、文件选择器或 UI 状态；
   - 同仓库、同语言、进程内调用；不拆远程服务，不强行拆多个仓库；
   - 核心 crate 与 `apps/android` 保持单向依赖；先用模块边界，稳定后再提升为独立 crate。
2. **Feature-first 前端**
   - `apps/android` 按用户能力拆 Feature：`shelf / discover / search / book-detail / reader / sources / subscriptions / replace-rules / stats / settings`；
   - Feature 只持有页面状态、交互控制器、视图模型和 Slint 视图；
   - 不继续向 `ui/app.slint`（约 4000 行）、`src/lib.rs`（约 5000 行）、`app_core.rs`（约 3000 行）堆业务逻辑。
3. **端口只服务于 I/O 与慢适配器**
   - 网络、JS、SQLite、文件、渲染器、封面/媒体缓存通过窄 trait 注入；
   - 纯算法（规则、排版、进度映射）直接调用，不做泛化 `Repository<T>`；
   - composition root（建议 `xy-runtime`）统一组装。
4. **原始数据保留，派生结果可重建**
   - 书源原始 JSON、章节原始文本、订阅原始 XML、HTML 等保留；
   - 净化文本、编译规则、排版页面、缩略图等作为派生结果，带版本缓存。

## 2. 推荐目标结构

```text
crates/
├── core/
│   ├── xy-domain/          # 实体、值对象、领域错误
│   ├── xy-contracts/       # 窄端口（可先并入 xy-domain::ports）
│   ├── xy-rule/            # 模板 / DOM / JSONPath / URL / 替换净化纯执行器
│   ├── xy-text/            # 文字 shaping、断行、分页
│   ├── xy-reading/         # 阅读会话、排版编排、书签/标注、阅读记录、统计
│   ├── xy-source/          # 书源定义/导入/编译/引擎/编排/目录/发现/搜索/源健康
│   ├── xy-library/         # 书架、分组、加入/移除、更新检查
│   ├── xy-feed/            # 订阅源、多态内容、OPML、文章/媒体状态
│   └── xy-cache/           # 可选：统一缓存统计与管理（可先放 xy-runtime）
├── platform/
│   ├── xy-local/           # TXT / EPUB 解析、TXT 目录规则
│   ├── xy-net/             # HTTP、RSS/Atom/OPML 纯解析（可拆纯模块）
│   ├── xy-js/              # QuickJS 执行器
│   ├── xy-storage/         # SQLite Repository 实现
│   └── xy-render/          # vello_cpu 光栅与页面缓存
├── runtime/
│   └── xy-runtime/         # composition root / AppServices
└── xy-cli/
apps/android/src/features/  # Feature-first 前端页面与控制器
```

依赖方向：

```text
apps/android / xy-cli / xy-runtime
        ↓
业务应用服务（xy-source / xy-reading / xy-library / xy-feed）
        ↓
xy-rule / xy-text / xy-contracts / xy-domain
        ↑
平台适配器（xy-net / xy-js / xy-storage / xy-render / xy-local）
```

**禁止反向依赖**：`xy-rule` 不依赖 `xy-net`；`xy-source` 不直接依赖 `xy-js` 的具体实现；阅读用例不直接依赖 `xy-storage` / `xy-render` 的具体类型；内核不依赖 Slint。

## 3. 功能模块安排

### 3.1 阅读与排版

**定位**：排版计算属于本地内核，不属于远程服务，也不属于 Slint 页面。

- `xy-text`：文字 shaping、断行、禁则、分页，输出与视图无关的 `PageScene`；
- `xy-reading`：章节会话、重排触发、页码/锚点映射、阅读位置恢复；
- `xy-render`：`PageScene → PageFrame` 光栅与页面缓存（平台专业岛）；
- 前端：提供视口、DPI、安全区、字号/行高/缩进等参数，显示结果并处理手势。

规则：

- 主题拆成“排版参数”和“视觉样式”：字号/行高/段距/字体/视口进入排版缓存键；纯配色切换不重排；
- 排版/光栅不阻塞 UI，长章节在后台分页；
- 阅读位置锚定规范化正文的 `(chapter_idx, char_offset)`，不用页码做持久化；
- 预留 `PageScene` 作为内核与渲染器的稳定契约。

### 3.2 源体系

两类源分开执行，共享基础设施：

- **书源 `BookSource`**：Legado 规则驱动，`Search / Explore / Detail / Toc / Content` 五阶段；
- **订阅源 `FeedSource`**：RSS/Atom/OPML 驱动，刷新、文章/媒体入库、状态管理；
- **辅助规则**：替换净化、TXT 目录规则、字典/标签规则作为共享纯能力，不放进书源引擎。

关键边界：

- `parse_legado_source` 从 `xy-storage` 移到 `xy-source::import`；
- `xy-source` 通过 `HttpFetcher` / `JsEvaluator` 端口执行；
- `SourceCatalogService` 统一管理导入、导出、校验、分组、启停、排序、批量测试；
- `SourceHealth` 统一记录搜索/发现失败，不在前端各存一份；
- 执行上下文按任务隔离，支持超时、取消、并发上限；
- 源错误按阶段结构化（网络/解析/规则/JS/正文过短/取消/超时）。

### 3.3 发现

**定位**：书源浏览型应用服务，不是单源规则引擎。

- 内核：`DiscoverService` 负责可用源筛选、静态/动态分类、分页状态、页缓存、失败冷却；
- 单源单页：调用 `SourceEngine::explore`；
- 前端 `features/discover`：手风琴源列表、分类 Chips、加载更多、空态/错误态；
- 切换源/分类取消旧请求并丢弃迟到结果；打开发现页不并发请求全部源；
- 缓存键：`source_url + category + page + rule_revision`；
- 发现只返回 `BookCandidate`，不提前写书库；
- 当前 `app_core` 的 `load_explore_sources`、`fetch_explore_page`、发现过滤与失败集合迁入服务层。

### 3.4 书架

**定位**：个人书库应用服务，不是数据库表拼接。

- 未来源码 `xy-library`，接口 `LibraryService`；
- 区分 `Book` 元数据与 `ShelfEntry`（加入时间、分组、排序、置顶）；
- 提供列表/过滤/排序、加入/移除、分组管理、批量操作、进度摘要、在线书更新检查；
- 阅读进度由阅读服务写入，书架只聚合查询；消除逐本查进度的 N+1；
- `ShelfPrefs` 拆分：展示偏好（列表/网格/列数/封面比例）留前端设置；分组/排序查询归服务；
- 前端 `features/shelf` 处理选择模式、弹层、Tabs、卡片、网格行映射；
- `已读 xx% · 第 N 章` 等文案由前端 view model 生成。

### 3.5 搜索

**定位**：多源关键词编排应用服务。

- `SearchService`：关键词校验、搜索范围（全部/分组/指定源）、会话、选源、历史、健康反馈；
- `SourceEngine::search_batch`：受控并发、单源超时、取消、关键词/发现回退；
- 新增逐源完成事件流，UI 可边搜边显示、单源重试；
- 保留逐源 `SearchSourceResult` 与 `via` 诊断，不压平成丢来源的列表；
- 同源按 `book_url` 去重；跨源按规范化 `(书名,作者)` 聚合候选时保留全部来源，不粗暴覆盖；
- 搜索历史抽 `SearchHistoryRepository`（去重置顶、上限、单删/清空）；
- 失败统一写 `SourceHealth`，不再由 `app_core` 的 `SEARCH_FAILURES_KEY` 单独维护；
- 前端 `features/search` 只负责输入/IME/范围/历史/逐源结果展示。

### 3.6 详情

**定位**：书籍详情应用服务，与“书源管理里的源详情”严格分开。

- `BookDetailService`：解析 `BookRef`，调 `SourceEngine::detail` / `toc`，合并书架状态与进度；
- 模型 `BookDetail`：书籍元数据、目录、来源名、`in_shelf`、`shelf_book_id`、`progress`、`warnings`；
- 详情成功目录失败允许部分展示，重试目录；
- 缓存 `BookDetail` / 目录，规则或源变更时失效；
- 加入书架委托 `LibraryService`，幂等更新已有行，保留进度/书签/分组；
- 换源：搜索候选源 → 拉取 detail+toc → 章节相似度排序 → 更新来源并保留 `book_id`/进度，失败回滚；
- “开始阅读”委托 `ReadingService`；返回详情时重新读进度；
- 当前 `prepare_online_book`、`persist_opened_book`、`load_opened_from_shelf` 从 `app_core` 下沉；
- 前端 `features/book-detail`（封面、信息、目录预览、换源弹层、操作栏）。

### 3.7 订阅

**定位**：独立于书源的多态 Feed 内容管道。

- RSS/Atom/OPML 纯解析与网络分离；`FeedService` 负责添加/删除、分组、启停、条件刷新（ETag/Last-Modified）、文章/媒体入库、已读/收藏、OPML 导入导出；
- 模型区分 `FeedEntrySummary`、`ContentBody`、`MediaAsset`、`EntryProgress`，列表不加载正文/媒体；
- 刷新失败隔离，不清空已有文章；单源超时/取消/并发限制；定期刷新由平台宿主的调度器触发。

**多态内容**：同一 Feed 的不同条目可以是文章、音频、视频、漫画：

```rust
enum ContentKind { Article, Audio, Video, Comic, Link }
```

- 解析 `enclosure`、Atom enclosure、Media RSS（`media:content/group/thumbnail`）、Podcast 时长、`content:encoded` 图片；
- 类型按条目识别，不强制整个源固定一种类型；
- 音频/视频：返回主资源清单、时长、海报；播放、后台播放由平台适配器负责；
- 漫画：返回有序图片清单/页数；图片解码、缩放与手势由漫画阅读器组件负责；
- 只有外链无法解析时保留 `Link`，可回退外部打开；
- 净化规则只作用于标题/摘要/正文/文字稿，不修改媒体 URL、图片顺序、时长等元数据；
- 原文与媒体大文件存文件系统，SQLite 只存元数据与本地路径；离线下载是用户数据，不算普通缓存。

### 3.8 目录规则

分两类：

1. **在线书源 `ruleToc`**：`xy-source` 编译并执行，负责 `chapterList/chapterName/chapterUrl/nextTocUrl`、翻页、去重、排序、生成 `Chapter`；目录失败可单独重试；更新目录保留进度和书签。
2. **TXT 本地目录规则**：`xy-local` 执行，标题行正则 + 字节区间索引；大文件流式扫描；规则与内置规则建议支持 `Override / Extend` 两种模式，当前 OR 语义需明确；规则变更重建索引并尽量迁移进度。

配套 `TxtTocRuleService`：规则 CRUD、启停、排序、分组、正则校验、样本文本测试报告；`txt_toc_rules` 表已有，补仓储与界面。目录规则只决定章节边界，不负责正文净化。

### 3.9 替换净化

**定位**：跨书源/本地/订阅的统一文本后处理链路。

- 书源自带 `ruleContent.replaceRegex`：随源编译，局部净化；
- 全局 `ReplaceRule`：用户规则，按 `sort_order` 稳定执行，按目标范围过滤；
- `ReplaceTarget` 覆盖书籍标题、章节标题、目录标题、正文、搜索展示、订阅标题/摘要/正文；
- 目标范围绝不能匹配章节 URL、图片/音频/视频地址、目录定位、页数等结构字段；
- 纯执行器移入 `xy-rule::replace`；`ReplaceRuleService` 管 CRUD、校验、排序、快照、测试、导入导出；
- 规则集带 `revision`，净化后缓存键包含该版本；规则修改后旧净化缓存失效；
- 原始文本保留，净化是派生结果；净化后过短回退原文并告警；
- 前端 `features/replace-rules`：列表、启停、排序、编辑、作用范围、测试预览、导入导出；
- 当前设置页“替换净化”是占位，需接完整管理页。

### 3.10 书签与标注

**定位**：阅读标注模块，归 `xy-reading`/`AnnotationService`。

- 书签锚定 `Anchor { chapter_idx, char_offset }`，不保存页码；
- 摘录保存字符附近正文上下文，不写“第 N 页”；
- 书签与高亮共用备注、颜色、删除、列表逻辑；
- `BookmarkRepository` 列表按章/偏移排序，删除书时级联清理；
- 排版变化重新映射页码；正文变化用摘录窗口恢复锚点，失败回退章节开头并提示；
- 当前 `UiContext::reader_add_bookmark` / `reader_delete_bookmark` 应下沉到服务，阅读页只保留弹层与按钮状态。

### 3.11 阅读记录与统计

**定位**：阅读会话统计模块，区分 `Progress`（读到哪）与 `ReadingRecord`（读了多久/多少）。

- 模型：`ReadingSession`（起止、活跃时长、页/字数、起止锚点）、`ReadingDayStat`（按日、按书聚合）；
- 只统计阅读页前台活跃时间；切后台/锁屏/长时间无操作暂停；30～60 秒或翻页/切章增量落盘，支持杀进程恢复未结束会话；
- 字数建议按首次覆盖正文字数去重，口径固定写入规格；
- 连续天数由日聚合实时计算，不存易漂移计数器；跨午夜切分到本地自然日；
- 首页统计卡（今日/本周/连续天数）+ 最近阅读（取进度/`last_read_at`）+ S9 统计详情（7/30/全部、按日柱状、按书列表）；
- 仅本地保存、不上传；内核返回毫秒数，文案格式化归前端；
- 当前 T34 未实现，首页仍是占位，需补表迁移与 `ReadingRecordService`。

### 3.12 缓存管理

**定位**：基础设施管理模块，分类统计与安全清理，不合并为一锅端。

分类：

- 内存：页面排版/光栅缓存、书源正文内存缓存、编译规则缓存；
- 磁盘：章节缓存 `chapter_cache`、封面/图片缓存、HTTP 响应缓存、订阅媒体缓存；
- **离线下载不是普通缓存**，单独管理并保护，不能随“清缓存”删除。

服务：

```rust
CacheCategory / CacheStat / CacheStore / CacheManager
CacheManager::{stats, clear(category), clear_clearable(), prune_all(policy)}
```

- 统一注册适配器（PageCache、ContentCache、chapter_cache、文件缓存目录）；
- 缓存键包含规则/净化版本、排版参数、字体、视口、主题等；
- 内存 LRU 限额；磁盘 TTL + 配额；原子写文件；
- 清理协调并发任务，不导致阅读/抓取崩溃；清章节缓存不影响书架/进度/书签；
- 前端设置页“缓存管理”：总占用、分类大小、单类/全部清理（二次确认）、说明不影响用户数据；
- 当前设置页缓存清理为占位，优先接入已有三类缓存。

## 4. 前端 Feature 总表

| Feature | 主要页面/能力 | 后端服务 |
|---|---|---|
| `shelf` | 书架列表/网格、分组、排序、选择模式 | `LibraryService` |
| `discover` | 源手风琴、分类 Chips、分页、失败重试 | `DiscoverService` |
| `search` | 输入、范围、历史、逐源结果 | `SearchService` |
| `book-detail` | 书籍信息、目录预览、换源、加入书架 | `BookDetailService` |
| `reader` | 阅读正文、目录、书签、Aa、主题 | `ReadingService` / `AnnotationService` |
| `sources` | 书源列表、分组、规则编辑、导入导出、阶段测试 | `SourceCatalogService` / `SourceEngine` |
| `subscriptions` | 订阅源、统一时间线、文章/音频/视频/漫画消费 | `FeedService` / `ContentResolver` |
| `replace-rules` | 净化规则管理、测试预览 | `ReplaceRuleService` |
| `stats` | 统计详情（首页统计卡在 `home`） | `ReadingStatsService` |
| `settings` | 外观、缓存管理、TXT 目录规则等入口 | 对应服务 |

前端统一约束：

- 不直接访问 SQLite、`reqwest`、QuickJS、`SourceEngine`；
- 不解析规则 JSON / RSS / OPML，不自己计算进度百分比、未读数、连续天数；
- 展示 DTO 与视图模型转换放 `view_models`；格式化文案、颜色、网格列数属于前端；
- 异步结果通过应用宿主/事件回传 UI 线程，旧请求可取消。

## 5. 跨模块硬约束与缓存键

1. **核心里程碑**：`xy-domain` 仅模型/错误；`xy-rule`、`xy-text` 不依赖平台 crate；阅读/源/书架/订阅应用服务不依赖具体 SQLite/HTTP/JS/Slint。
2. **定位与显示分离**：锚点不存页码；目录定位不存净化后偏移；原始 URL、字节区间不被净化替换。
3. **内容类型感知**：净化按 `ReplaceTarget`；订阅媒体 URL/顺序/时长只读；目录规则不影响正文清洗。
4. **缓存键带版本**：
   - 源正文：`source_url + chapter_url + source_rule_revision + replace_rules_revision`
   - 发现：`source_url + category + page + rule_revision`
   - 排版：`book/chapter + layout_params + font_version + viewport + theme`
   - 订阅：`feed_url + etag + last_modified`
5. **用户数据优先**：清缓存、源编辑、刷新失败都不能删除书架、进度、书签、订阅文章、阅读统计和离线下载。

## 6. 演进路线

### P0：文档与低风险边界整理

- 完成并维护本文档与 `XY-ARCH-001`，同步 `XY-SPEC-003` 接口契约；
- `parse_legado_source` 从 `xy-storage` 迁 `xy-source::import`；
- `resolve_url` 移出 `xy-net`，解除 `xy-rule → xy-net`；
- 纯替换函数移 `xy-rule::replace`，保留兼容 re-export；
- `ReaderViewModel`/示例数据移出 `xy-reader`；
- 先建 `apps/android/src/features` 目录，`settings`/`search` 做 Feature-first 样板；
- 不改变现有 Alpha.12 行为，测试全绿。

### P1：服务层与端口

- 引入 `xy-source::catalog/compiler/diagnostics`、`DiscoverService`、`SearchService`、`BookDetailService`；
- 引入 `xy-library` / `LibraryService`，消除逐本查进度；
- 引入 `xy-reading::BookmarkService`、`ReadingRecordService`、`ReadingStatsService`；
- 引入 `ReplaceRuleService` 与 `TxtTocRuleService`；
- 补 `SourceHealthService`、`SearchHistoryRepository`、`ReplaceRuleRepository`、`TxtTocRuleRepository`；
- 新增 `xy-runtime` 作为 composition root，Android/CLI 共用。

### P2：多态订阅与缓存管理

- `FeedEntry` + `ContentKind` + `MediaAsset`，解析 enclosure/Media RSS；
- `ContentResolver`、`EntryProgress`、`MediaCache`；平台播放器/漫画阅读器适配；
- `CacheManager` + 分类适配器 + 设置页缓存管理；
- 离线下载与普通缓存分目录、分策略。

### P3：架构门禁与文档收口

- 增加 `tools/arch-check` 常规依赖检查（报告 → 冻结基线 → 阻止新增违规）；
- 平台能力矩阵（Android / Windows / Linux）；
- 每批迁移更新 `XY-OVERVIEW-001`、`XY-SPEC-003` 与相关测试证据。

## 7. 待确认决策

- [ ] 是否采用 `xy-runtime` 作为新的 composition root crate；
- [ ] 端口 trait 放独立 `xy-contracts` 还是 `xy-domain::ports`；
- [ ] `xy-library`、`xy-feed`、`xy-stats` 是否独立成 crate，或先在 `xy-reading`/`xy-source` 内模块化；
- [ ] 首页「阅读记录/统计」首版口径：阅读字数按首次覆盖去重，是否接受；
- [ ] 订阅漫画与 Legado 漫画书源的长期边界是否按本文 §3.7 处理；
- [ ] 缓存配额默认值（页面 40MiB、图片/HTTP 磁盘上限与 TTL）。

## 8. 修订记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-23 | v1.0 | 汇总内核/前端、排版、源体系、发现、书架、搜索、详情、订阅多态内容、目录、净化、书签、阅读记录、缓存管理的边界与演进路线 |