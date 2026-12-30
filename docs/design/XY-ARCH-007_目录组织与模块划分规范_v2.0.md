# XY-ARCH-007：目录组织与模块划分规范 v2.0

> 性质：项目落地执行细则（不重新定义架构原则）
> 定位：把上位架构标准落到星阅新基线的具体目录、文件粒度与迁移顺序
> 上位依据：`XY-ARCH-003 v1.1`（结构体系）、`XY-ARCH-004 v1.0`（分档与依赖矩阵）、`XY-ARCH-005 v1.2`（主路径边界与职责）、`XY-ARCH-008 v1.0`（多平台 UI 架构）、`XY-ENG-001 v1.1`（代码与命名规范）、`XY-SPEC-007 v2.1`（数据基础）、`XY-PLAN-013 v1.0（补充 4）`（目标 11 crate 与 M5）、`XY-ADR-0015`（1.0 纳入 M5）
> 适用范围：1.0 目标架构的 11 个 `crates/xy-reader-*` 与 `apps/reader-desktop`、`apps/xy-doctor`；E6-M5 过渡期兼容现存 `xy-reader-core/data/feature/host`；不适用于旧 `apps/android`、旧 `xy-storage`、`apps/reader-android`（归 `XY-PLAN-010`）
> 日期：2026-12-25
> 状态：现行执行细则；新代码立即执行，存量/迁移旧代码按 §5 渐进迁移
> 版本说明：v1.0–v1.3 移入归档区（v1.2 为 R-2 目标目录，v1.3 为 1.0 前切片阶段）；**v2.0（2026-12-25，`XY-ADR-0015`、`XY-PLAN-014 v1.0（补充 2）`）**：crate 白名单改为 1.0 目标架构 11 个 `xy-reader-*` + 2 个 1.0 壳（`apps/reader-desktop`、`apps/xy-doctor`），`apps/reader-slice` 在 M5-6 改名且 UI 内容不变；保留“新文件 ≤400 行门禁 / 存量与迁移旧文件 300 宜拆、600 评审”棘轮；§2.7 仅记录 E1–E5 已落位，新增 §2.8 目标落位与依赖；§5 增 P4 `E6-M5` 迁移路线；§6 执行检查与 §7 上位关系同步

---

## 0. 定位与阅读方式

本文只回答四件事：

1. 星阅 1.0 目标架构的 11 个 `xy-reader-*` crate、E6-M5 过渡期的旧五 crate 与 UI 壳内部具体怎么建目录；
2. VS-xx 交付切片、业务域和目录之间是什么关系；
3. 一个文件什么时候该拆、什么时候可以合，哪些“万能文件”禁止继续扩大；
4. 现有代码按什么顺序迁到目标结构。

以下内容不在本文重复，遇到问题直接查对应文档：

| 要查什么 | 查哪份 |
|---|---|
| 为什么分层、各层职责、Feature 隔离、主路径边界 | `XY-ARCH-005`（主路径边界）、`XY-ARCH-003`（结构体系） |
| UI 层职责、路由、状态、自适应与 Slint 壳规则 | `XY-ARCH-008`（多平台 UI 架构）、`XY-DESIGN-005`（桌面自适应） |
| 层间允许/禁止依赖、架构分档、ADR 例外机制 | `XY-ARCH-004`、`XY-ARCH-003` §5 |
| 类型、函数、变量、数据库、迁移文件命名，格式化与静态检查 | `XY-ENG-001` |
| 逻辑表、字段、不变量、事务与迁移内容 | `XY-SPEC-007` |

冲突处理：**上位架构/规范为准；本文只做落地细化。** 如发现本文与上位文档不一致，应先修订本文，不得以本文绕过 `XY-ARCH-004/005`。

架构路线沿用上位文档：**Clean / Hexagonal 分层 + Feature 模块化**，不采用纯 Vertical Slice Architecture（VSA）。本文只借鉴功能内聚和按域命名，不允许跨层混写。

---

## 1. 目录落位总则

1. **crate 白名单（v2.0，1.0 目标架构）**：1.0 发布时只允许 11 个 `xy-reader-*` crate：`xy-reader-model`（模型/错误/端口）、`xy-reader-rule`、`xy-reader-js`、`xy-reader-net`、`xy-reader-source`、`xy-reader-store`、`xy-reader-text`、`xy-reader-local`、`xy-reader-render`、`xy-reader-platform`、`xy-reader-app`；应用只允许 `apps/reader-desktop`（由 `apps/reader-slice` 在 M5-6 改名，UI 内容不变）与 `apps/xy-doctor`（`apps/reader-android` 与 Android 真机验收仍归 `XY-PLAN-010`，不进入 1.0 交付白名单）。
   - **E6-M5 过渡期（`XY-PLAN-014 §5 E6-M5`）**：E1–E5 已落位的 `xy-reader-model/rule/js/net/source` 保留；现存 `xy-reader-core`、`xy-reader-data`、`xy-reader-feature`、`xy-reader-host` 仅按 M5-2/M5-3 依次迁入 `xy-reader-app`/`xy-reader-store` 后移出 members；旧 `xy-*` 只减不增，并在 M5-5 逐个移出 members 并打归档 tag；过渡期内不得新增其他 crate 或 `apps/*`。
   - `workspace.members` 白名单由 `tools/engine_gate.py` 按阶段检查：E1–E5 为既有 5 引擎 crate 白名单；M5-6 更新为 11 个目标 crate + `apps/reader-desktop`/`apps/xy-doctor`，旧 `xy-*` 边最终必须为 0（矩阵与 allowlist 见 `XY-ENG-002`）。
2. **层内划分轴**：
   - Core、Data、Feature：**业务域优先**，域内再分模型/端口/用例/仓储/数据源；
   - Platform：**技术能力优先**（database/layout/blob/clock），`database/` 内再按域拆文件；
   - UI：**页面/功能优先**；
   - Host：薄装配，不按域分业务模块。
3. **业务域名称跨层统一**：

| 业务域 | Core | Data | Feature | UI 页面 |
|---|---|---|---|---|
| `library` | 书、章节、书架分组、阅读进度 | 书籍/章节/进度/分组仓储 | `bookshelf`（书架展示） | `BookshelfPage` |
| `search` | 搜索结果、书籍详情读模型 | 搜索/发现适配 | `search`、`book_detail` | `SearchPage`、`BookDetailPage` |
| `reader` | 阅读设置、排版模型、阅读锚点规则 | 设置仓储、内容缓存、正文服务 | `reader`、`settings` | `ReaderPage` |
| `source` | 书源模型与端口 | 书源仓储、导入适配、书源存储端口 | `source` | `SourcePage` |
| `subscription` | 订阅源、条目、订阅端口 | 订阅仓储、订阅存储端口、抓取/正文夹具（`feed_fixture.rs`/`article_fixture.rs`；P4 起真实抓取在 Platform `source_bridge/feed.rs`，Host `CompositeFeedFetch` 按 `fixture://` 与真实分流） | `subscription` | `Subscription*Page` |
| `cache` | 内容缓存统计/清理模型与端口（`cache/`：一文件一模型/端口/用例） | `cache/`（`DefaultCacheRepository` 聚合 `CacheStore`+`BlobStore`） | `settings`（维护页特征，只依赖 Core 用例/端口） | `MaintenancePage`（设置与维护页） |
| `settings` | 应用外观/阅读目标设置模型/端口/用例（`settings/`：主题模式、字体档位、书架密度、`AppearanceSettings`、`ReadingGoal`/`GoalProgress`、`SettingsRepository`、`SystemThemeSource`） | `settings/`（`DefaultSettingsRepository` 读写 `"appearance.settings"`/`"reading.goal"`/`"stats.local_date_offset_min"`，复用 `ReaderSettingsStore`） | `settings`（`AppearanceFeature` 与阅读设置/维护功能并列，只依赖 Core）；`home`（目标/进度状态） | `MaintenancePage`（临时 E2「应用外观」区块）、`HomePage`（今日目标卡片） |
| `dictionary`（VS-21；P4 起真实规则） | `dictionary/`（四模型、`ports/dictionary_repository.rs`、`usecases/lookup_dictionary.rs`，一文件一模型/端口/用例；`ReadingError::RuleFailed` 载荷 `DictionaryRuleFailure`） | `dictionary/`（`DefaultDictionaryRepository` 注入 `RuleRepository` + 内部窄端口 `DictionaryRuleExecutor`，保留 `FixtureDictionaryExecutor` 仅 `fixture://dict` 示例词；P4 Host 注入 `CompositeDictionaryExecutor`，`fixture://dict` 走夹具、其余走 Platform `RealDictionaryExecutor`） | `dictionary/`（`DictionaryFeature`：`lookup/retry/clear`，`DictionaryState`/`DictionaryStatus`；只依赖 Core `LookupDictionary`） | 既有 `ReaderPage`（`ui/components/ReaderText.slint` 选区层、`ReaderDictionarySheet.slint` 底部浮层；不新增页面目录/Route） |
| `time`（跨域端口） | `time/`（`LocalDateProvider`、`FixedOffsetLocalDateProvider`，VS-20） | — | — | — |

> 名称映射：本节与 §2.1–§2.5 中的 Core/Data/Feature/Host 是 E1–E5 阶段目录名；E6-M5 后 `Core → model + app`、`Data → store`、`Feature + Host → app`、`Platform` 保留并去掉 `source_bridge`。目录业务域划分不变。

4. **VS 切片只排期**：VS-xx 是实施与验收批次，不用于生产目录或文件名；生产代码按业务域落位。
5. **功能/用例切片允许作为层内单位**：如 `subscription/usecases/refresh_subscription.rs`、`feature/subscription/` 都是功能切片；禁止的是把不同层混进同一个目录。

---

## 2. 目标目录树

> 目录树只规定“放哪里”和“怎么拆文件”；各层职责与依赖约束以 `XY-ARCH-005`、`XY-ARCH-004` 为准。

### 2.1 Core：`crates/xy-reader-core`

```text
crates/xy-reader-core/src/
├── lib.rs
├── error.rs
├── shared/
│   ├── mod.rs
│   └── entity_id.rs
├── library/
│   ├── mod.rs
│   ├── book.rs
│   ├── chapter.rs
│   ├── book_group.rs
│   ├── reading_progress.rs
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── book_repository.rs
│   │   ├── chapter_repository.rs
│   │   ├── book_group_repository.rs
│   │   └── reading_progress_repository.rs
│   └── usecases/
│       ├── mod.rs
│       ├── load_bookshelf.rs
│       ├── add_book_to_shelf.rs
│       └── update_catalog.rs
├── search/
│   ├── mod.rs
│   ├── book_search_result.rs
│   ├── book_detail.rs
│   ├── ports/
│   │   ├── mod.rs
│   │   └── book_discovery_port.rs
│   └── usecases/
│       ├── mod.rs
│       ├── search_books.rs
│       └── load_book_detail.rs
├── reader/
│   ├── mod.rs
│   ├── reader_settings.rs
│   ├── layout.rs
│   ├── rules/
│   │   ├── mod.rs
│   │   └── reading_anchor.rs
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── reader_settings_repository.rs
│   │   ├── chapter_content_port.rs
│   │   ├── chapter_layout_port.rs
│   │   └── content_cache_repository.rs
│   └── usecases/
│       ├── mod.rs
│       ├── resume_reading.rs
│       ├── load_chapter.rs
│       ├── save_reading_progress.rs
│       ├── load_reader_settings.rs
│       └── save_reader_settings.rs
├── source/
│   ├── mod.rs
│   ├── book_source.rs
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── book_source_repository.rs
│   │   └── book_source_import_port.rs
│   └── usecases/
│       ├── mod.rs
│       ├── list_book_sources.rs
│       ├── import_book_sources.rs
│       └── update_book_source.rs
└── subscription/
    ├── mod.rs
    ├── subscription_source.rs
    ├── subscription_article.rs
    ├── ports/
    │   ├── mod.rs
    │   ├── subscription_repository.rs
    │   ├── feed_fetch_port.rs
    │   └── article_content_port.rs
    └── usecases/
        ├── mod.rs
        ├── list_subscription_sources.rs
        ├── add_subscription_source.rs
        ├── refresh_subscription.rs
        ├── list_subscription_articles.rs
        ├── load_subscription_article.rs
        └── save_article_progress.rs
```

规则：

- 先按业务域分目录，域内再分模型、`ports/`、`usecases/`、`rules/`；不再采用 `domain/`、`ports/`、`usecases/` 下再按域分的技术优先布局。
- 一个主模型一个文件；同一聚合的紧密小类型可同文件。
- 一个端口 trait 一个文件；一个 UseCase 一个文件；`mod.rs` 只声明与重导出。
- 不再新增 `model.rs`、`ports.rs`、`usecases.rs` 这类跨域聚合文件。

### 2.2 Data：`crates/xy-reader-data`

```text
crates/xy-reader-data/src/
├── lib.rs
├── error.rs
├── library/
│   ├── mod.rs
│   ├── repository/
│   │   ├── mod.rs
│   │   ├── book_repository.rs
│   │   ├── chapter_repository.rs
│   │   ├── book_group_repository.rs
│   │   └── reading_progress_repository.rs
│   └── source/
│       ├── mod.rs
│       ├── book_store.rs
│       ├── chapter_store.rs
│       ├── book_group_store.rs
│       └── reading_progress_store.rs
├── reader/
│   ├── mod.rs
│   ├── repository/
│   │   ├── mod.rs
│   │   ├── reader_settings_repository.rs
│   │   └── content_cache_repository.rs
│   ├── source/
│   │   ├── mod.rs
│   │   ├── reader_settings_store.rs
│   │   └── cache_store.rs
│   └── chapter_content.rs
├── search/
│   ├── mod.rs
│   └── discovery_fixture.rs
├── source/
│   ├── mod.rs
│   ├── repository/
│   │   ├── mod.rs
│   │   └── source_repository.rs
│   ├── source/
│   │   ├── mod.rs
│   │   └── source_store.rs
│   └── import_adapter.rs
└── subscription/
    ├── mod.rs
    ├── repository/
    │   ├── mod.rs
    │   └── subscription_repository.rs
    ├── source/
    │   ├── mod.rs
    │   └── subscription_store.rs
    ├── feed_fixture.rs
    └── article_fixture.rs
```

规则：

- 先按业务域分目录，域内 `repository/` 放 Core 端口实现，`source/` 放数据源端口；不再使用 `repositories/`、`store/` 下再按域分的布局。
- 每个 Repository 一个文件；实现类不新增 `XxxImpl`，命名按 `XY-ENG-001`（如 `DefaultBookRepository`、`DefaultSubscriptionRepository`）。
- 原 34 方法 `ReaderStore` 按域拆为窄数据源 trait，放在各域 `source/`；Platform 用一个结构体分文件实现这些 trait。
- 领域适配器（Legado 导入、搜索/订阅夹具等）放所属业务域目录，不塞进 `services/` 或仓根；测试夹具不默认从生产 `lib.rs` 导出。
- `DataError` 转换到 `ReadingError` 时保留可区分语义，不再全部压成 `Storage`。

### 2.3 Platform：`crates/xy-reader-platform`

> 口径：本节目录树是 E1–E5 当前实现快照（过渡期）；`source_bridge/` 在 E6-M5-5 随旧引擎一并删除，`xy-reader-platform` 的目标目录树、`lifecycle.rs` 与 `browser/` 接口占位以 §2.8 为准。

```text
crates/xy-reader-platform/src/
├── lib.rs
├── clock/
│   ├── mod.rs
│   └── system_clock.rs
├── blob/
│   ├── mod.rs
│   └── file_blob_store.rs
├── layout/
│   ├── mod.rs
│   └── text_layout.rs
├── local_date.rs          # DefaultLocalDateProvider（chrono::Local，VS-20）
├── system_theme/
│   ├── mod.rs
│   └── desktop.rs          # DesktopSystemThemeSource（Windows 注册表；非 Windows Unknown）
├── source_bridge/          # E1–E5 过渡：XY-PLAN-008 P2/P2b/P4 适配旧引擎（生产注入 QuickJsEvaluator；旧类型不出模块；M5-5 删除）
│   ├── mod.rs
│   ├── mapping.rs          # BookSource -> 旧 xy_domain::BookSource、detail_key 编解码、章节 options URL
│   ├── errors.rs           # XyError -> SourceFailure / DataError、取消与超时、请求脱敏
│   ├── discovery.rs        # LegacySourceDiscovery：impl BookDiscoveryPort
│   ├── chapter.rs          # LegacyChapterSource：impl ChapterSourceAdapter
│   ├── dict.rs             # P4：RealDictionaryExecutor（HTTP/旧 xy-rule 显示规则/QuickJS）实现 Data 内部 DictionaryRuleExecutor
│   ├── feed.rs             # P4：RealFeedFetch（旧 xy-net HTTP + parse_feed 解析 RSS/Atom/RDF）实现 FeedFetchPort
│   └── tests.rs            # 零外网 MockFetcher 单测（含 @js: 成功/异常/超时/取消）
└── database/
    ├── mod.rs
    ├── connection.rs
    ├── migrations/
    │   ├── mod.rs
    │   ├── 0001_reader_slice_baseline.sql
    │   ├── 0002_create_app_settings.sql
    │   ├── 0003_create_source_management.sql
    │   ├── 0004_create_book_groups.sql
    │   └── 0005_create_subscriptions.sql
    ├── mappers/
    │   ├── mod.rs
    │   ├── book_mapper.rs
    │   ├── source_mapper.rs
    │   └── subscription_mapper.rs
    └── stores/
        ├── mod.rs
        ├── book_store.rs
        ├── chapter_store.rs
        ├── reading_progress_store.rs
        ├── reader_settings_store.rs
        ├── source_store.rs
        ├── book_group_store.rs
        ├── subscription_store.rs
        └── cache_store.rs
```

规则：

- 先按技术能力分目录；`database/` 内再按迁移、映射、域 Store 拆文件；不新增另一个 1500 行 `sqlite.rs`。
- 迁移改为独立 `.sql` 文件，由 `migrations/mod.rs` 注册并 `include_str!`；已发布迁移禁止回改，迁移内容以 `XY-SPEC-007`/数据库设计为准。
- `SqliteReaderStore` 如保留为统一结构体，只持有连接；各域数据源 trait 的实现分散在 `database/stores/<域>_store.rs`。
- 后续网络、规则引擎、阅读渲染等平台能力按 `network/`、`ruleengine/`、`reader/` 增加，不塞进 `database/`。

### 2.4 Feature：`crates/xy-reader-feature`

```text
crates/xy-reader-feature/src/
├── lib.rs
├── bookshelf/
│   ├── mod.rs
│   ├── state.rs
│   └── feature.rs
├── search/
│   └── mod.rs
├── book_detail/
│   └── mod.rs
├── source/
│   └── mod.rs
├── settings/
│   └── mod.rs
├── reader/
│   ├── mod.rs
│   ├── state.rs
│   ├── feature.rs
│   └── paging.rs
└── subscription/
    ├── mod.rs
    ├── state.rs
    ├── feature.rs
    └── media.rs
```

规则：

- 功能优先；小功能可单文件，超过约 250–300 行或状态/辅助逻辑明显分离时拆 `state.rs`、`feature.rs` 与辅助文件。
- Feature 之间禁止直接 import 状态、结构体或页面（按 `XY-ARCH-005` §3.1）。
- 同一 Feature 的状态命名统一为 `XxxState` 或 `XxxUiState` 之一，迁移时统一；具体按 `XY-ENG-001`。

### 2.5 Host：`crates/xy-reader-host`

```text
crates/xy-reader-host/src/
├── lib.rs          # 对外门面：Feature 访问入口与命令
├── bootstrap.rs    # 装配、双轨发现/三路正文/词典订阅双轨路由接线与示例数据初始化
├── composite_discovery.rs # P3：按启用真实源动态选择真实/夹具发现（不自动回落）
├── chapter_router.rs      # P3：本地 txt / 夹具 / 在线三路正文路由
├── dictionary_router.rs   # P4：CompositeDictionaryExecutor（fixture://dict 走夹具，其余走真实，不回落）
├── feed_router.rs         # P4：CompositeFeedFetch（fixture:// 走夹具，其余走真实 RSS/Atom，不回落）
└── error.rs
```

项目级补充约束：

- 不公开 `SqliteReaderStore` 或 `store()` 访问器；UI 只能通过 Feature 状态与命令交互。
- 示例书初始化、测试数据准备放 `bootstrap`/Data/独立 fixture，不放 UI，也不由 UI 直接写 `books`/`chapters`。
- 统一由 Host 注入 `Clock`，UI 和 Feature 不各自调用系统时间。

### 2.6 UI：`apps/reader-desktop`（M5-6 改名完成）

> M5-6 壳目录改名为 `apps/reader-desktop`（包名/二进制名 `xingyue-reader-desktop`），UI 仅随目录移动：49 个 `ui/**` 文件哈希 49/49 一致、`diff -r` 为空、`app.slint=741`（上限 760）、`layout.rs` 字节一致、`ui_gate.py` 路径已切到 `apps/reader-desktop`；页面与 Binder 组织不变。只读诊断命令归新壳 `apps/xy-doctor`（根 workspace 成员），不改 UI。

```text
apps/reader-desktop/
├── src/
│   ├── main.rs                 # 只做启动、Shell 装配与绑定注册入口
│   ├── app_state.rs            # 应用状态装配（Host 访问、页面选择缓存、导航/布局/浮层句柄）
│   ├── async_tasks.rs          # UI 后台任务池、UI 结果队列/轮询与在线请求代次（XY-ARCH-011）
│   ├── navigation.rs           # Route / RouteStack / 返回栈
│   ├── layout.rs               # LayoutClass / 自适应布局判定
│   ├── shell/
│   │   ├── mod.rs
│   │   ├── window.rs           # 窗口生命周期、尺寸记忆、快捷键
│   │   └── overlay.rs          # 全局浮层 / Dialog / Snackbar 栈
│   ├── bindings/
│   │   ├── mod.rs
│   │   ├── bookshelf.rs
│   │   ├── search.rs
│   │   ├── book_detail.rs
│   │   ├── source.rs
│   │   ├── subscription.rs
│   │   ├── reader.rs
│   │   ├── bookmark.rs
│   │   ├── settings.rs
│   │   ├── book_switch.rs
│   │   ├── home.rs
│   │   ├── rule.rs
│   │   ├── maintenance.rs
│   │   ├── import_book.rs      # 对齐 Feature 名 import_book
│   │   └── ...                 # 按业务域新增（对应 Feature）
│   └── fixtures/
│       ├── mod.rs
│       └── sample_source.rs
└── ui/
    ├── app.slint               # 根窗口：RouteHost、全局主题/浮层装配
    ├── theme.slint             # Design Tokens / 全局 Theme（MD3/纸墨角色）
    ├── pages/
    │   ├── BookshelfPage.slint
    │   ├── SearchPage.slint
    │   ├── BookDetailPage.slint
    │   ├── SourcePage.slint
    │   ├── SubscriptionSourcesPage.slint
    │   ├── SubscriptionArticlesPage.slint
    │   ├── SubscriptionReaderPage.slint
    │   ├── ReaderPage.slint
    │   ├── HomePage.slint
    │   ├── BookmarksPage.slint
    │   ├── RulePage.slint
    │   ├── MaintenancePage.slint
    │   └── ImportPage.slint
    └── components/             # 仅在确有跨页面复用时创建
        ├── BookCard.slint
        ├── SourceCard.slint
        ├── ListItem.slint
        ├── BottomSheet.slint
        ├── EmptyState.slint
        └── ...
```

规则：

- `main.rs` 只做入口与绑定注册，不再追加页面回调；
- 窗口生命周期、快捷键、尺寸记忆放 `shell/`；页面路由与返回栈放 `navigation.rs`；窗口尺寸类别计算放 `layout.rs`；全局浮层栈放 `shell/overlay.rs`；
- 每个页面/功能的回调与状态映射放 `bindings/<feature>.rs`；Binder 只做 Feature 快照 → Slint 模型、callback → Host 命令，不持有第二套业务状态；
- `app.slint` 只做根壳与 RouteHost，禁止用 `in-xxx` 布尔值堆叠整棵页面树；页面与可复用组件分别放 `pages/`、`components/`；
- `ui/theme.slint` 只放颜色/字号/圆角/间距等无业务 Token；不提前创建业务无关的 `uikit` 大目录；跨页面无业务组件确有复用后再抽 `components/`；
- 当前页面清单以已落地业务域为准（Bookshelf/Search/BookDetail/Source/Subscription×3/Reader/Home/Bookmarks/Rule/Maintenance/Import）；未迁移页面不提前建空文件；换源按 `XY-DESIGN-006` 作为阅读页底部弹层/浮层，不建独立 `BookSwitchPage.slint` 与页面级布尔值；
- 页面私有子视图先留在页面文件内部（例如 `ReaderPage.slint` 内的目录抽屉、三点菜单、阅读设置、换源弹层）；确认跨页面复用后再抽到 `components/`；
- `.slint` 不访问 Host/Repository/SQLite/HTTP/文件，不写业务逻辑；耗时任务走后台线程，UI 线程只更新属性/模型；
- `SampleSource` 等验证夹具放 `fixtures/`；正式多平台 UI 后续按平台放 `apps/<platform>`，共享 `xy-reader-host`；
- 本轮 UI 目标目录的职责、路由和状态规则以 `XY-ARCH-008 v1.0` 为准；桌面自适应布局细节以 `XY-DESIGN-005 v1.0` 为准。
### 2.7 引擎 crate 落位（E1–E5 已完成，`XY-PLAN-014` E1–E5）

> 依据：`XY-PLAN-013 v1.0（补充 4）§4.2/§4.4`、`XY-PLAN-014 v1.0（补充 2）§3.1`、`XY-ADR-0012/0015`。本节记录 E1–E5 已落位的 5 个引擎 crate（历史）与 M5-3 已落位的 `xy-reader-store`；`text/local/render` 迁移、`app` 合并（M5-2 已完成）与旧引擎删除归 E6-M5（见 §2.8 与 §5 P4）。

```text
crates/xy-reader-model/src/{book.rs, chapter.rs, source.rs, rule.rs, failure.rs, id.rs, ports/}
crates/xy-reader-rule/src/
  ir/{lexer.rs, split.rs, ast.rs, compile.rs, validate.rs, pretty.rs, cache_key.rs}
  exec/{dom.rs, css.rs, xpath.rs, json.rs, regex.rs, template.rs, replace.rs, step.rs, trace.rs, fastpath.rs}
crates/xy-reader-js/src/{runtime.rs, pool.rs, bridge.rs, host/{java.rs, javax.rs, packages.rs, jsoup.rs, crypto.rs, ttf.rs}, compat.rs}
crates/xy-reader-net/src/{client.rs, tls.rs, dns.rs, encode.rs, cookies.rs, ratelimit.rs, challenge.rs, retry.rs}
crates/xy-reader-source/src/{compiled.rs, pipeline/{search.rs, explore.rs, detail.rs, toc.rs, content.rs}, scheduler.rs, cpu_pool.rs, health.rs, failure.rs}
```

规则：

- 新引擎 5 crate **新文件 ≤ 400 行（门禁）**；存量五 crate 维持 **300 宜拆 / 600 评审**（棘轮）；两处阈值口径与 `XY-ENG-002` 写为同一句。
- 禁止 `utils.rs` / `helpers.rs` / `common.rs` / `misc.rs`；`mod.rs` / `lib.rs` 只声明与重导出。
- 依赖方向：`xy-reader-model` 零内部依赖；`xy-reader-rule`、`xy-reader-js`、`xy-reader-net` → `xy-reader-model`（`js` 可经端口使用 `net` 类型）；`xy-reader-source` → `model + rule + js + net`；新 crate **不依赖任何旧 `xy-*`**；过渡适配器只放在 `xy-reader-host` 装配层。
- 平台判断（`cfg(target_os)`）只在 `xy-reader-platform`；新引擎/存储 crate 零平台判断。
- E1–E5 与 E6-M5 均不新增数据库迁移（schema 保持 v11，无 `0012+`）；`xy-reader-source` 写库经现有 `SourceCache`/`CacheStore` 端口，M5-3 收拢后改经 `xy-reader-store` 的同语义端口。
- `tools/engine_gate.py` 检查：E1–E5 期间新 crate 不依赖旧 `xy-*`、无 `cfg(target_os)`、`workspace.members` 白名单、≤400 行与禁用万能文件、旧引擎边只限 `xy-reader-platform`/`xy-reader-host`；E6-M5 起旧边只降不升，M5-6 将门禁扩到 §2.8 的目标矩阵（`xy-reader-app` 只依赖 `xy-reader-model`，旧 `xy-*` 边最终为 0）。

---

### 2.8 M5 目标架构落位（11 crate + 2 壳，`XY-PLAN-014` E6-M5）

> 依据：`XY-ADR-0015`、`XY-PLAN-013 v1.0（补充 4）§4.2/§4.4/§10.1`、`XY-PLAN-014 v1.0（补充 2）§5 E6-M5`。目标是**行为等价的结构收口**：不新增业务功能、页面、数据表；UI 视觉与交互不变。
>
> **M5-3 现状（2026-12-26，`XY-IMPL-039`，`618605f`）**：`xy-reader-store` 已从原 `xy-reader-data` + platform 的 DB/备份/blob/诊断迁入（默认只依赖 `model`；`compat-ports` 可选 feature 暂承接原 platform 排版/本地 TXT 适配，M5-4 迁至 `text/local` 后删除）；`xy-reader-platform` 已去 `source_bridge/` 并仅保留系统能力（clock/local_date/system_theme）+ `lifecycle.rs`（驱动 `model::AppScope`）+ `browser/` 占位；`AppScope` 已迁 `model`；`xy-reader-core/feature/host` 已在 M5-2 合并为 `app`；`text/local/render` 仍待 M5-4，旧 `xy-reader-data` 已移出 members（归档 tag `archive-e6-m5-3-reader-data-and-platform`@`bab8100`）；`engine_gate` v1.3 过渡通过（21 members，0/0）。
>
> **M5-5 现状（2026-12-27，`XY-IMPL-056`，`f98d456`）**：旧引擎四件与 7 个无用旧 crate 已删除（根 members 23→14：11 个 `xy-reader-*` + 3 spike），`EngineBackend::Legacy` 与 app `test-support/legacy_bridge` 已退场；`engine_gate` v1.5（旧 `xy-*` 边 0）；根 84 目标 396 passed / 0 failed（root 1 项 `nobody` 复验）、切片 24/2 ignored、UI/schema 零改动；归档 tag `archive-e6-m5-5-old-engine`→`417d314`。
>
> **旧架构残留清理现状（2026-12-30，`XY-IMPL-083`，`task/remove-legacy-text-engine-20261230`）**：删除已无法构建的旧 `apps/android`、`spikes/s1-slint-android`、`spikes/s6-rquickjs013` 并从根 `Cargo.toml` `exclude` 移除；归档评估 spike `spikes/s2-js-host`、`spikes/s4-ebookrs-eval`、`spikes/s5-baseline` 保留；旧分支 `task/windows-build-plan026-20261230`（`149552b`）保留旧目录完整历史。
>
> **旧规则 IR 残留与测试告警清理（2026-12-30，`XY-IMPL-084`）**：删除无引用旧 IR 变体 `SelectKind::LegacyDom`、无调用测试辅助 `MemoryRules::with_dicts` 与两处测试未使用导入；`navigation.rs`/`shell/overlay.rs` 仅测试使用的辅助改 `#[cfg(test)]`，删除无调用 `RouteStack::snapshot`，`work_area_from_rect` 非 Windows 下才允许 `dead_code`；清理桌面壳 7 条既有告警；测试共享支持模块保留并补模块级标注。根 `cargo check --workspace --all-targets --offline` 0 warning / 0 error。
>
> **M5-6 现状（2026-12-27，`XY-IMPL-057`，`8fe4252`）**：`apps/reader-slice` 改名 `apps/reader-desktop`（UI 内容等价）；新增根 workspace 成员 `apps/xy-doctor`（只读 env/schema/migrations/cache/sources 诊断，7 项冒烟）；`engine_gate` 升 **v1.6**（11 目标 crate + 2 壳，members=15，旧边 0，0/0）；`cfg(target_os)` 字体选择器迁入 `xy-reader-platform::fonts`；`ui_gate` 741 0/0；CI 命令清单同步并本机留证（无托管 CI 实跑）；根 88 目标 403 passed / 0 failed（含 `xy-doctor` 7 项；root 1 项 `nobody` 复验）、桌面壳 24/2 ignored、schema v11。
>
> **M5-4 现状（2026-12-27，`XY-IMPL-055`，`b8b163a`）**：旧 `xy-text`/`xy-local`/`xy-render` 已分别迁入 `crates/xy-reader-text`/`crates/xy-reader-local`/`crates/xy-reader-render`（旧目录删除，归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`）；`xy-reader-store` 的 `compat-ports`、旧可选依赖与 `src/compat/` 已删除，store 正常依赖仅 `xy-reader-model`；`PageFrame`/`ReaderSurface` 与 `LocalBookStore` trait 已上移 `xy-reader-model` 并保留兼容重导出；`xy-reader-platform` 正常依赖改为 `model + text`，不再依赖旧 `xy-text`/`xy-local`/`xy-render`；`engine_gate` 升 **v1.4**（22 members，9 个引擎 crate：model/text/local/render/rule/js/net/source/store，0/0）；schema 仍 v11 无 `0012+`；UI/`layout.rs` 零 diff；根测试 484 + `xy-reader-local` 15 通过，切片全量补跑 24 passed / 2 ignored 通过（8 GiB 主机基于 `a1c8a89`，`7fd2c3c`）；旧四件与 `source_bridge`/Legacy 仍待 M5-5 退场。

```text
crates/xy-reader-model/        # 领域模型/错误/端口（port trait）；零内部依赖
crates/xy-reader-rule/         # XY-IR 编译与执行（E2 已落位）
crates/xy-reader-js/           # JS 运行时与宿主桥（E3 已落位）
crates/xy-reader-net/          # 异步网络/Cookie/限流/挑战分类（E4 已落位）
crates/xy-reader-source/       # 调度/五段管线/CPU 与阻塞池（E5 已落位）
crates/xy-reader-store/        # 由 xy-reader-data + platform 的 DB/备份/诊断实现迁入
crates/xy-reader-text/         # 由旧 xy-text 迁入（正文清洗/分段/编码等）
crates/xy-reader-local/        # 由旧 xy-local 迁入（本地书导入/存储适配）
crates/xy-reader-render/       # 由旧 xy-render 迁入（排版/分页渲染辅助）
crates/xy-reader-platform/     # 系统适配 + lifecycle.rs + browser/ 接口占位；删除 source_bridge/
crates/xy-reader-app/          # 由 xy-reader-core 剩余用例 + xy-reader-feature + xy-reader-host 合并；吸收 xy-domain 类型
apps/reader-desktop/           # M5-6 由旧切片壳改名；ui/** 字节等价，app.slint=741
apps/xy-doctor/                # 新建（根 workspace 成员）：env/schema/migrations/cache/sources/diagnostics 只读命令
```

规则：

- **依赖方向**：`xy-reader-model` 零内部依赖；`xy-reader-rule`/`js`/`net`/`store`/`text`/`local` → `model`；`xy-reader-render` → `model + text`（M5-4 排版测量依赖，已登记）；`xy-reader-source` → `model + rule`（JS/Net/Cache 经端口注入）；`xy-reader-platform` → `model + text`（M5-4 字体注册表实际依赖，已登记；计划允许的 net/store 方向保留在 allowlist）；`xy-reader-app` **只依赖 `xy-reader-model` 的端口与自身用例**，不依赖任何实现 crate；组合根归壳层（`apps/reader-desktop` / `apps/xy-doctor`）及平台启动装配，由壳层注入 `rule/js/net/source/store/text/local/render/platform` 实现。禁止反向依赖与环。
- **旧 crate 退场**：`xy-domain` 类型在 M5-2 吸收进 `xy-reader-model`/`app`；旧 `xy-rule`+`xy-js` 的词典执行器已由 M5-3 迁到 `xy-reader-rule::RealDictionaryExecutor`，旧 `xy-net::parse_feed` 订阅抓取已迁到 `xy-reader-net::feed::RealFeedFetch`；`xy-text`/`xy-local`/`xy-render` 已在 M5-4 迁入 `xy-reader-text`/`xy-reader-local`/`xy-reader-render` 并归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`（旧实现保存于归档 tag）；M5-5 删除旧四件并把 `storage/domain/cli` 等余留旧 crate 移出 members（旧 crate 归档到 git tag）。旧 `xy-*` 的依赖边在 M5-5 后必须为 0。
- **文件长度**：新文件 ≤ 400 行（门禁）；存量五 crate 及随后迁入 `store/text/local/render/app` 的**迁移旧文件**用棘轮：不强制一次拆到 400 行，但不得继续增长，触及拆分时按 300 宜拆 / 600 评审；禁止 `utils.rs`/`helpers.rs`/`common.rs`/`misc.rs`。阈值口径与 `XY-ENG-002` 保持同一句。
- **平台与浏览器边界**：`cfg(target_os)` 只在 `xy-reader-platform`；`lifecycle.rs` 驱动 `AppScope` 启停与取消；`browser/` 在 1.0 只提供接口与降级占位（不引入 WebView 依赖、不实现 L2 回注）。
- **数据与契约**：schema 仍 v11、无 `0012+` 迁移；`xy-reader-store` 承接原 DB 迁移序列、备份/恢复、诊断报告，迁移前后快照等价；`xy-reader-app` 保留 `AsyncTasks` 4 线程/队列 256/16ms 与 `RequestGenerations` 9 槽（含 `reader_load`），Reader 在线路径不回到主线程。
- **门禁（M5-6 已落地）**：`tools/engine_gate.py` **v1.6** 覆盖 11 个目标 crate + `apps/reader-desktop`/`apps/xy-doctor`；检查目标 crate 依赖矩阵、`app` 默认不依赖实现 crate（optional 仅 `test-support`）、旧 `xy-*` 边为 0、平台外无 `cfg(target_os)`、文件长度棘轮与禁用万能文件、旧 crate 目录退场与壳包名；`tools/ui_gate.py` 路径为 `apps/reader-desktop`。契约命令清单 `.github/workflows/ci.yml` 已同步 2 壳，但仓库仍无托管 CI 实跑（M5-6 本机等价命令日志见 `remote-m5-6-ci-*.txt`）。

## 3. 切片、业务域与目录

### 3.1 VS 交付切片落位

| 切片 | 落地业务域 | 生产目录归属 |
|---|---|---|
| VS-01 C 阅读续读 | `reader` / `library` | `core/reader`、`core/library`、`feature/reader`、`data/reader`、`data/library` |
| VS-02 E1 基础阅读设置 | `reader` | `core/reader`、`data/reader`、`feature/settings` |
| VS-03 A 书源就绪 | `source` | `core/source`、`data/source`、`feature/source` |
| VS-04 B 找书加书架 | `search` / `library` | `core/search`、`core/library`、`data/search`、`data/library`、`feature/search`、`feature/book_detail`、`feature/bookshelf` |
| VS-05 D 订阅阅读 | `subscription` | `core/subscription`、`data/subscription`、`feature/subscription`、`platform/database/stores/subscription_store.rs` |

### 3.2 规则

- 不新建 `vs01/`、`vs05/`、`subscription_vs05.rs`、`bookshelf_v2.rs` 等按交付批次或迭代号命名的生产目录/文件。
- 同一业务域被多个切片扩展时落在同一域目录；订阅 P1 的收藏、阅读记录继续放 `subscription` 域。
- 新切片横跨多个域时按域分别落位，不要求所有文件同属一个“切片目录”。
- 禁止保留旧路径空壳转发或“新版/旧版”并存副本；迁移完成立即删除旧文件。

### 3.3 测试与切片

测试可以按交付切片/主路径分文件：

```text
crates/xy-reader-host/tests/
├── a_source_ready.rs
├── b_find_and_add_book.rs
├── c_reading_resume.rs
└── d_subscription.rs
```

- 生产代码按业务域，测试按切片/主路径，是允许的。
- `reader_slice.rs` 在后续切片落地时按主路径拆分；测试名按 `XY-ENG-001`。
- Data、Feature 的核心规则逐步补层内单测，不只依赖 Host 集成测试。

---

## 4. 文件拆分与合并标准

### 4.1 应拆分

满足任一条件即应拆文件：

- 一个文件包含多个不相关的主要公开类型（多个 Repository、多个 UseCase、多个业务域模型）；
- 一个文件承担多个变化原因（同时包含 SQL、映射和多个域 SQL 逻辑）；
- 混入多个层或跨层调用；
- 超过约 300 行且能按域、职责或主要类型自然切分（**存量与迁移旧文件维持 300 宜拆 / 600 评审棘轮；E1–E5 新增及目标 11 crate 新文件 ≤400 行（门禁）**，见 §2.7、§2.8 与 `XY-ENG-002`）；
- 测试时必须绕过大量无关状态或依赖。

### 4.2 可以合并

同时满足以下条件的小文件可暂不拆：

- 同一聚合/契约的紧密小类型（模型与对应 Draft/Command）；
- 小 Feature 的 State 与状态机（少于约 250 行）；
- 同一张表的行映射与单域 Store 辅助函数；
- 拆完每个文件只剩几行且没有独立变化原因。

### 4.3 禁止继续扩大的“万能文件”

- `model.rs`（跨多个业务域模型）
- `ports.rs`（所有端口一个文件）
- `usecases.rs`（跨多个域用例）
- `repositories.rs`（多个 Repository 实现一个文件）
- `sqlite.rs`（迁移、映射、所有域 SQL 一个文件）
- `utils.rs`、`helpers.rs`、`common.rs`、`misc.rs`（无 owner 通用文件）
- `main.rs` 按页面/功能不断追加回调
- `app.slint` 不断追加所有页面和组件

以上文件只减不增；迁移时拆开，不再往里面加新功能。

### 4.4 工程细则

- `mod.rs` 只做模块声明与 `pub use`；`lib.rs` 只做声明、重导出与 crate 文档，不放业务实现。
- 测试专用夹具不默认从生产 `lib.rs` 导出；示例适配器放 UI `fixtures/` 或独立 fixture 模块。
- 文件头注释与实际切片、schema 版本同步更新，不得停留在 VS-01 文案。
- 格式与静态检查按 `XY-ENG-001` §7.6 执行：`cargo fmt`、`cargo clippy` 通过后再提交。

---

## 5. 存量迁移路线

原则：**新代码立即按本细则；旧代码迁移保持业务行为等价（业务规则、数据与命令语义不变），UI 层按 `XY-ARCH-008` + `XY-DESIGN-005/006` 同步重做视觉与交互，不等同于原样平移旧界面；每步测试全绿再继续。**

### P0：堵边界漏洞

1. `apps/reader-slice/src/main.rs` 移除 `host.store()` 直接读写，示例书初始化迁到 `xy-reader-host/src/bootstrap.rs` 或 Data 启动服务。
2. Host 移除公开 `store()` 访问器，只暴露 Feature 状态与命令。
3. `SampleSource` 等夹具迁到 `apps/reader-slice/src/fixtures/`。
4. UI 时间改为从 Host/`Clock` 获取。

### P1：拆 Platform 与 Data

1. `platform/src/sqlite.rs` 拆为 `database/connection.rs`、独立 `.sql` 迁移、`mappers/`、`stores/<域>_store.rs`。
2. `data/src/store.rs` 的 34 方法 `ReaderStore` 按业务域拆窄 trait，放到各域 `source/`；`SqliteReaderStore` 分文件实现。
3. `data/src/repositories.rs` 按业务域拆为一个 Repository 一个文件；存量 `*Impl` 更名为 `DefaultXxxRepository`。
4. 订阅/搜索/书源夹具迁入对应业务域目录，停止生产默认导出。

### P2：拆 Core、Feature 与 UI

1. `core/src/model.rs`、`ports.rs`、`usecases.rs`、`settings.rs`、`source.rs`、`subscription*.rs` 按域名迁入 `library/`、`search/`、`reader/`、`source/`、`subscription/`；域内再分文件。
2. `feature/src/reader.rs`、`subscription.rs` 等超过约 300 行的文件拆 `state.rs`、`feature.rs` 与辅助模块；统一 State 命名。
3. `apps/reader-slice/src/main.rs` 拆 `bindings/<feature>.rs` 与 `shell/`；移除页面布尔值改为 `navigation.rs` + `app.slint` RouteHost；`ui/app.slint` 拆 `theme.slint`、`pages/`、`components/`；按 `XY-ARCH-008 §11` 与 `XY-PLAN-006` R-2 推进，页面迁移时按 `XY-DESIGN-005/006` 重做界面而不是平移旧页面块；当前页面/Binder 映射与批次见 `XY-IMPL-020`。
4. `crates/xy-reader-host/tests/reader_slice.rs` 按主路径拆测试文件；更新过期注释；跑通 fmt/clippy。

### P3：1.0 前引擎切片（`XY-PLAN-014` E1–E5，不删旧）

1. E1（只文档/夹具/门禁）：按 §2.7 登记白名单；新建 `tools/engine_gate.py` 与 200 源夹具/基准（不改生产代码）。
2. E2：从 `xy-reader-core` 拆出 `xy-reader-model`（`core` re-export 保旧路径）；新增 `xy-reader-rule`（`ir/` + `exec/`）；不接 Host 生产路径。
3. E3：旧 `xy-js` 宿主迁入 `xy-reader-js` + 线程池模型（`XY-ADR-0013`）；旧 `xy-js` 保留。
4. E4：新增 `xy-reader-net`；旧 `xy-net` 保留（词典/订阅 `parse_feed`）。
5. E5：新增 `xy-reader-source`；Host 以 `EngineBackend { Legacy, Native }` 灰度切换；旧四件与 `source_bridge` 保留至 E6-M5-5 前。E1–E5 已完成（`XY-IMPL-033`～`037`）。

不变量（E1–E5）：不改 `apps/reader-slice/ui/**`、不改 schema（仍 v11）、不新增页面/Route/Overlay；`app.slint=686`（上限 760）。详见 `XY-PLAN-014` 与 `XY-IMPL-*` 各阶段实现记录。

### P4：E6-M5 结构收口（`XY-PLAN-014 §5 E6-M5`，`XY-ADR-0015`）

> 1.0 纳入 `XY-PLAN-013` M0–M5；本段是 1.0 发布前必须完成的迁移路线。前置：E0–E5 完成（已满足）；G0-A 必须 Go 才能进入 M5-2 及之后的破坏性步骤；若 G0-A No-Go，停止本路线并回原 `XY-ADR-0012` 口径（1.0 以 `Legacy` 发布）。

1. **M5-0 文档与基线冻结**：落库本 v2.0、`XY-ADR-0015`、`XY-PLAN-014（补充 2）`、`XY-PLAN-013（补充 4）`、`XY-PLAN-009（增补 2）`；盘点旧 crate 引用（当前 `xy-reader-platform` 依赖旧 `xy-text/local/domain/net/source/js/rule` 7 项、`xy-reader-host` 依赖 `xy-domain` 与可选 `xy-js`/`xy-rule`；`source_bridge` 承担词典 `RealDictionaryExecutor` 与订阅 `RealFeedFetch`）；冻结测试、备份恢复、诊断、UI 与 schema v11 基线快照；收口 `concurrent_rate` 类型结论（只改文档/映射，不迁移）。
2. **M5-1 真实外网与 G0-A**：执行真实公网 R-1（含 Native 前后对照）与 Native-only S-7，形成 G0-A Go/No-Go。
3. **M5-2 应用层合并**：`xy-reader-core` 剩余用例 + `xy-reader-feature` + `xy-reader-host` → `xy-reader-app`；吸收 `xy-domain` 类型；`xy-reader-app` 只依赖 `xy-reader-model` 端口；组合根归壳层/平台；保持 `RequestGenerations` 9 槽与 Reader 异步边界；`apps/reader-slice/ui/**` 零 diff。
4. **M5-3 存储与平台收口**：`xy-reader-data` + platform 的 DB/备份/诊断实现 → `xy-reader-store`（schema v11 与迁移序列不变）；`xy-reader-platform` 去 `source_bridge/` 与旧 crate 依赖，加 `lifecycle.rs` 驱动 `AppScope`，`browser/` 仅接口与降级占位（不做 L2）；词典/订阅解析先迁到新引擎/新网络。
5. **M5-4 排版/本地/渲染迁移**：旧 `xy-text`/`xy-local`/`xy-render` → `xy-reader-text`/`xy-reader-local`/`xy-reader-render`（git mv 级，行为等价，UI 不改）。
6. **M5-5 旧引擎退场**：迁移真实词典执行器（旧 `xy-rule`+`xy-js`）与订阅 `RealFeedFetch`（旧 `xy-net::parse_feed`）后，删除 `EngineBackend::Legacy`、`source_bridge`、旧 `xy-rule/js/net/source` 等旧 crate，逐个移出 members 并打归档 tag；此后回退靠 M5 前 git tag/上一发布版本。
7. **M5-6 壳、门禁与诊断**：`apps/reader-slice` → `apps/reader-desktop`（UI 内容与视觉不变，`app.slint=686`）；新增 `apps/xy-doctor`；`engine_gate.py` 扩写为 §2.8 矩阵，`XY-ENG-002` allowlist 更新，CI 实跑；`ui_gate.py` 路径同步。
8. **M5-7 全量回归与 G0-B**：R-1～R-7 复跑、备份恢复/清缓存/删书级联、安全与 Windows 构建/安装包验证，形成发布准入报告；G0-B 通过后冻结 1.0；任一 P0/P1 不通过则不得发布，修复复验或按 M5 前 tag 整体回滚后重评。

不变量（E6-M5）：不改 `apps/reader-slice/ui/**`（改名后 `apps/reader-desktop/ui/**` 等价）、不改 schema（v11）、不新增页面/Route/Overlay/数据表；`app.slint=686`（上限 760）。

---

## 6. 执行检查

代码评审与后续切片验收时，除执行 `XY-ARCH-003` §5.3、`XY-ARCH-005` §9 与 `XY-ENG-001` §10.2 的通用门禁外，本细则重点检查：

1. 新增文件是否落在正确业务域目录，而不是新建按切片编号或 `v2/new` 命名的文件；
2. 是否把新逻辑继续塞进 §4.3 的万能文件；
3. 是否出现 UI 直写数据库、Host 暴露裸 store、Feature 互引、Core/Data 引用平台实现；
4. 新文件是否遵守一文件一主类型和命名规范，迁移文件是否为独立 `.sql` 且顺序递增；
5. 目录/模块拆分后是否同步更新索引、实现记录和文件头注释；
6. `apps/reader-slice`（M5-6 后为 `apps/reader-desktop`）是否遵守 §2.6：`main.rs` 无页面回调堆积、页面无布尔值切换、`app.slint` 只做根壳/RouteHost、页面组件无跨页面直接引用；
7. 新增 UI 目录（`shell/`、`navigation.rs`、`layout.rs`、`theme.slint`）是否按 `XY-ARCH-008` 与本文登记，且未引入 UI 业务状态复制或平台类型逆向依赖；
8. E1–E5 期间符合 §2.7；E6-M5 期间符合 §2.8：目标 11 crate + 2 壳白名单、`xy-reader-app` 不依赖实现 crate、依赖无环且旧 `xy-*` 边只降不升（M5-5 后为 0）、平台外无 `cfg(target_os)`、新文件 ≤400 行与迁移旧文件棘轮、迁移旧 crate 不依赖旧 `xy-*`（`python3 tools/engine_gate.py` 通过）。

---

## 7. 与上位文档的关系

| 本文内容 | 上位依据 | 本文职责 |
|---|---|---|
| 分层路线、Feature 隔离、依赖方向 | ARCH-003 §4–§5、ARCH-004 §6、ARCH-005 §3–§6 | 不重复定义；只落到具体 crate 目录 |
| 文件/目录/类型/DB 命名 | XY-ENG-001 §4–§6 | 不重复；只给目录树与拆分标准 |
| 逻辑表、迁移内容 | XY-SPEC-007、数据库设计 | 不重复；只规定迁移文件落位与拆分方式 |
| 业务域目录、切片关系、文件粒度、迁移顺序 | 本文新增 | 星阅新基线执行依据 |
| 1.0 纳入 M5、11 crate 目标白名单、E6-M5 子阶段与 G0-A/G0-B | `XY-ADR-0015`、`XY-PLAN-013（补充 4）`、`XY-PLAN-014（补充 2）` | 只落到 crate 命名白名单、目标落位、依赖方向与迁移检查；不重定义门禁判据 |

---

## 8. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 首次发布（已归档）：完整列写架构原则、依赖矩阵与命名规则，复核发现与 ARCH-003/004/005/ENG-001 大量重复 |
| v1.1 | 2026-12-24 | 去重瘦身：删除与上位文档重复的原则/矩阵/命名条目，改为引用；Core、Data 改为业务域优先布局以对齐 ARCH-003；保留星阅新基线目录树、VS 切片关系、文件拆合标准与迁移路线；v1.0 移入归档区 |
| v1.2 | 2026-12-24 | 登记新基线 UI 目标目录：`src/shell/`、`navigation.rs`、`layout.rs`、`ui/theme.slint`；明确 Binder/Shell/RouteHost 职责与 R-2 迁移，引用 `XY-ARCH-008`、`XY-DESIGN-005`；v1.1 移入归档区 |
| v1.2（补充） | 2026-12-24 | 按 `XY-IMPL-020` 检查结果补齐 UI 页面/Binder 清单（含 Home/Bookmarks/Rule/Maintenance/Import 与 `import_book.rs`），明确换源为阅读页浮层、页面私有组件不提前抽离 |
| v1.2（补充） | 2026-12-25 | VS-17 同步：Core Library 新增模型/端口/用例继续一文件一职责（`book_group_summary.rs`/`shelf_book_info.rs`/`group_name.rs` 与独立 usecase 文件）；UI 新增 `BookGroupsPage.slint`、`page_ui.slint` 页面模型 global，Binder 仍按 `bindings/bookshelf.rs` 等页面域组织（`XY-IMPL-022 §2/§3`） |
| v1.2（补充） | 2026-12-25 | UI 异步化首切片同步：切片根目录新增 `async_tasks.rs` 作为 App Shell 后台工作池/结果队列/轮询/请求代次唯一归属；Binder 仍只做命令提交与 UI 回填，不把 UI/AppState 对象送入工作线程（`XY-IMPL-031 §1`） |
| v1.2（补充） | 2026-12-25 | VS-18 同步：§1 业务域表登记 `cache` 域（Core/Data 同名 `cache/`，一文件一模型/端口/用例；Feature 由 `settings` 使用，UI 为既有 `MaintenancePage`，不新增页面目录）；`CacheStore` 新增 `list_all_cache_entries` 查询，无新表/迁移（`XY-IMPL-023 §2/§3`） |
| v1.2（补充） | 2026-12-25 | VS-19 同步：§1 业务域表登记 `settings` 域（Core/Data `settings/` 外观模型、端口与 `DefaultSettingsRepository`，Feature `AppearanceFeature`，UI 为既有 `MaintenancePage` 外观区块）；§2.3 Platform 目录树登记 `system_theme/{mod,desktop}.rs`；未新增 Route/页面/迁移（`XY-IMPL-024 §2/§3`） |
| v1.2（补充） | 2026-12-25 | VS-20 同步：§1 业务域表更新 `settings`（阅读目标/偏移标记）并登记跨域 `time` 端口（Core `time/` `LocalDateProvider`）；§2.3 Platform 目录树登记 `local_date.rs`；未新增 Route/页面/迁移（`XY-IMPL-025 §2/§3`） |
| v1.2（补充） | 2026-12-25 | VS-21 同步：§1 业务域表登记 `dictionary` 域（Core/Data/Feature 同名 `dictionary/`；UI 复用既有 `ReaderPage`，新增私有组件 `ReaderText.slint`/`ReaderDictionarySheet.slint`，不新增页面目录/Route/global）；无新表/新迁移（`XY-IMPL-026 §2/§3`） |
| v1.2（补充） | 2026-12-25 | 真实源接入准备 P2 同步：§2.3 Platform 目录树登记 `source_bridge/{mod,mapping,errors,discovery,chapter,tests}.rs`（旧引擎适配仅在 Platform、旧类型不外泄；`XY-PLAN-008 v1.0`、`XY-IMPL-027`） |
| v1.2（补充） | 2026-12-25 | 真实源接入准备 P2b 同步：§2.3 Platform 目录树 `source_bridge` 注释更新为生产注入 `QuickJsEvaluator`，`tests.rs` 增 JS 用例说明；`XY-PLAN-008 v1.0`、`XY-IMPL-028` |
| v1.2（补充） | 2026-12-25 | 真实源接入准备 P3 同步：§2.5 Host 目录树新增 `composite_discovery.rs`（双轨发现）与 `chapter_router.rs`（三路正文路由），`bootstrap.rs` 注释更新；`XY-IMPL-029` |
| v1.2（补充） | 2026-12-25 | 真实源接入准备 P4 同步：§1 业务域表更新 `subscription`/`dictionary` 口径（真实抓取/执行在 Platform `source_bridge`，Host 按 `fixture://` 分流）；§2.3 Platform 目录树 `source_bridge` 新增 `dict.rs`/`feed.rs`；§2.5 Host 目录树新增 `dictionary_router.rs`/`feed_router.rs` 并更新 `bootstrap.rs`；`XY-IMPL-030` |
| v1.2（补充） | 2026-12-25 | Reader 异步化同步：无新增生产目录/文件；`apps/reader-slice/src/async_tasks.rs` 的 `RequestGenerations` 增加 `reader_load` 槽；`reader` 业务域 Feature 仍由 `reader/feature.rs` 承载 `ReaderChapterTask`/`ReaderOpenAction` 与 begin/finish 边界，Core `reader/usecases/load_chapter.rs` 保留纯本地 `reflow`（`XY-IMPL-032 §3`） |
| v1.3 | 2026-12-25 | 1.0 前引擎切片文档闸门（`XY-PLAN-014` E1、`XY-ADR-0012`）：§1 crate 白名单改为“保留五 crate + 1.0 前允许新增 5 个引擎 crate（`xy-reader-model/rule/js/net/source`），其余留 1.0 后 M5 的 v2.0”；新增 §2.7 引擎 crate 落位（目录树/依赖/≤400 行门禁/`engine_gate.py`）；§4.1 统一阈值口径（新引擎 ≤400 行门禁，存量 300/600 棘轮）；§5 新增 P3 引擎切片迁移路线；§6 增第 8 条检查；v1.2 移入归档区（关闭 冲1、冲2 的 ARCH-007 部分） |
| v2.0 | 2026-12-25 | 1.0 纳入 M5（`XY-ADR-0015`、`XY-PLAN-014` 补充 2）：§1 crate 白名单改为 11 个目标 `xy-reader-*` + `apps/reader-desktop`/`apps/xy-doctor`（E6-M5 过渡期兼容旧五 crate，旧 `xy-*` 只减不增）；§1 业务域表加名称映射；§2.6 标注 `apps/reader-slice` 改名；§2.7 改为 E1–E5 已落位记录；新增 §2.8 目标落位、依赖方向、旧 crate 退场、长度棘轮、`browser/`/`lifecycle` 与门禁；§5 增 P4（E6-M5 M5-0～M5-7 迁移与不变量）；§6/§7 同步；v1.3 移入归档区 |
| v2.0（补充：M5-4） | 2026-12-27 | E6-M5-4 文本/本地/渲染迁移（`XY-IMPL-055`，`b8b163a`）：§2.8 增加 M5-4 现状注记，登记旧 `xy-text`/`xy-local`/`xy-render` 已迁入 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`、store `compat-ports` 删除、`engine_gate` v1.4（22 members，9 引擎 crate）与旧四件/M5-5 边界 |
| v2.0（补充：M5-5） | 2026-12-27 | E6-M5-5 旧引擎与 Legacy 退场（`XY-IMPL-056`，`f98d456`，`remote-m5-5.md`）：§2.8 追加 M5-5 现状注记——11 个旧 `xy-*` crate 与 `EngineBackend::Legacy`、app `test-support/legacy_bridge` 已删除（根 members=14：11 `xy-reader-*` + 3 spike；`apps/android` 不在 workspace 保持原位），`engine_gate` 升 v1.5（旧 `xy-*` 边 0）；`pre-e6-m5`@`cf63f7e` 回退演练通过，归档 tag 候选 `archive-e6-m5-5-old-engine`→`417d314`（未推送）；§2.7 过渡期 `source_bridge` 目录树为历史快照，已清零 |
| v2.0（补充：M5-6） | 2026-12-27 | E6-M5-6 壳改名、`xy-doctor`、门禁与 CI 扩写（`XY-IMPL-057`，`task/m5-6-8fe4252`）：§2.6 标题/目录树改为 `apps/reader-desktop` 并记录 UI 49 文件哈希一致与 `app.slint=741`；§2.8 追加 M5-6 现状注记（`engine_gate` v1.6：11 crate + 2 壳，members=15，旧边 0）、登记 `render/platform → text` 的 M5-4 实际边、`cfg(target_os)` 字体选择器迁入 platform；门禁与 CI 口径同步。
| v2.0（补充：旧架构残留清理） | 2026-12-30 | 删除无法构建的旧 `apps/android`、`spikes/s1-slint-android`、`spikes/s6-rquickjs013`（旧分支保留）；§2.8 追加清理现状注记；同步 `XY-IMPL-083`。 |
| v2.0（补充：旧 IR 残留清理） | 2026-12-30 | 删除 `SelectKind::LegacyDom`、无调用测试辅助与未用导入；仅测试路由/浮层辅助改 `#[cfg(test)]`；清理桌面壳 7 条既有告警；§2.8 追加注记；同步 `XY-IMPL-084`。 |
