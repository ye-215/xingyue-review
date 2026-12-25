# 星阅 XingYue

兼容 Legado 生态的跨平台原生阅读器：**Rust 共享无头核心 + 每端独立 UI 壳 + 自研中文排版 + Material 3**。项目不内置任何书源或书籍内容。

> **当前状态（2026-12-25，新基线口径）**：新基线 `crates/xy-reader-*` + `apps/reader-slice` 已完成 **VS-01～VS-21** 共 21 个垂直切片；原新基线五个业务 crate **172 项**测试通过（Core 32 / Data 16 / Platform 30 / Feature 10 / Host 84），E2/E4 的 `xy-reader-rule` **39 项**，E3 新增 `xy-reader-js` **14 项**与 Host 适配 **7 项**（`e3_js_compat` 1 + `e3_host_adapters` 6），E4 新增 `xy-reader-net` **29 项**与 Host 装配 **2 项**（`e4_net_host`），旧 `xy-js` 升 `rquickjs 0.13` 后 6 项全过，根 workspace 合计 **402 项 / 0 failed**（99 个测试目标，含 20 个 Doc-tests）；`apps/reader-slice` 构建通过（零告警）、**18 项**单测通过，两个 workspace `cargo fmt --check` 通过，`tools/ui_gate.py` 通过（`app.slint=686`，含硬编码颜色/字号规则，冻结上限 760）。R-2 UI 结构迁移与 Windows W1 基础能力已落地；`XY-AUDIT-002` 审查发现项及 `W1-R` 遗留（`R2-02` 根壳页面模型分组、订阅源卡片网格）均由 VS-17 收口；VS-17（`XY-IMPL-022`）、VS-18（`XY-IMPL-023`）、VS-19（`XY-IMPL-024`）、VS-20 首页补缺（`XY-IMPL-025`）与 **VS-21 词典查词（`XY-IMPL-026`，候选 A：长按按字选词 + 就近操作条「复制｜查词」）**已闭环；后续无既定切片，UI 在线路径异步化已完成两个增量（`XY-IMPL-031` 搜索/详情/目录/词典/订阅/首页/换源，`XY-IMPL-032` Reader 打开/切章/目录/书签/重试/换源后打开），剩余横切项为真实外网接入验证、连接级取消/主线程耗时压测与架构门禁落地；真实源接入准备 [`XY-PLAN-008 v1.0`](docs/plan/XY-PLAN-008_真实源接入准备与端口适配方案_v1.0.md) 的 P1/P2（`XY-IMPL-027`）、P2b（`XY-IMPL-028`）、P3 Host 双轨接线与 UI 失败提示（`XY-IMPL-029`）、**P4 真实词典/订阅与兼容回归（`XY-IMPL-030`）**已全部完成（本地回环 + P3 桌面实测），本专项收口；后续路线拆分为 [`XY-PLAN-009`](docs/plan/XY-PLAN-009_1.0发布收口与质量验收方案_v1.0.md)（1.0 发布收口）、[`XY-PLAN-010`](docs/plan/XY-PLAN-010_平台验收与Android新基线立项方案_v1.0.md)（平台验收/Android 立项）、[`XY-PLAN-011`](docs/plan/XY-PLAN-011_XY-IR与新规则引擎演进方案_v1.0.md)（XY-IR 新规则引擎）与 [`XY-PLAN-012`](docs/plan/XY-PLAN-012_1.0后产品能力候选清单_v1.0.md)（1.0 后产品候选）；其中 **`XY-PLAN-014`（1.0 前引擎切片）已于 2026-12-25 由用户确认启动（**E0、E1、E2、E3、E4 已完成，待用户确认进入 E5**，E3 见 `XY-IMPL-035`，E4 见 `XY-IMPL-036`）**，`XY-PLAN-011` 已被 `XY-PLAN-013/014` 取代并归档；2026-12-25 按 Legado-with-MD3 开发文档完成引擎文档校订 1（`XY-SPEC-005 v0.2（校订 1）`、`XY-COMPAT-001 v0.5（补充 1）`、`XY-ARCH-010 v1.1（补充 1）`、`XY-PLAN-013 v1.0（补充 3）`、`XY-PLAN-014 v1.0（补充 1）`，修正 `%%`/`@@` 语义并登记 MD3 对照范围与差异四分类，不改变架构与 1.0 范围）；E2 已按校订 1 完成 `xy-reader-model` 拆分与 `xy-reader-rule`（S-3 diff 81 全部四分类归因、S-4 维持 XPath D2 子集、E2 基准 7 项 eval 不劣于旧引擎）；E3 已完成 `xy-reader-js`（`rquickjs 0.13`、每线程 Runtime/每 job Context、默认 4 / 1–6 worker、3s/64MB/重建、Host 过渡适配 `SharedCookieStore`/`LegacyHttpFetcher`/`HostRuleBridge`；API 92 项对照 77 支持/15 登记不支持；压测 1/4/6 worker 与 ajax 回环 4/6 各 1000 次并回填 013 §6；测试 367/18、`engine_gate`/`ui_gate` 通过）；E4 已完成 `xy-reader-net`（异步 `reqwest 0.12` rustls/http2/brotli/gzip + tokio、内存 Cookie 与 `enabledCookieJar` 联动、限流解析、挑战三分类、重试退避、`HttpFetcher` 同步端口，Host 切到 `NetHttpFetcher`/`MemoryCookieStore`；S-5a 本地回环 h2c+br 12117.6 ops/s；测试 402/18、`engine_gate`/`ui_gate` 通过）。旧 `apps/android` 分支与旧 `xy-*` 仅作历史保留/迁移来源，不作为新基线依据。

## 1. 当前进展

- **已完成（新基线）**：共享五层 `xy-reader-core/data/platform/feature/host`；阅读续读、基础阅读设置、书源管理、找书加书架、订阅阅读、基础维护、统计与首页续读、书签、规则管理、替换净化应用、换源、书架管理、本地导入、首页补全、导出与诊断、发现页（VS-16）、书架分组与编辑态（VS-17）、缓存查看与维护补全（VS-18）、应用外观基础设置（VS-19）、首页补缺（VS-20）、词典查词（VS-21）。
- **R-2 UI 结构迁移（已完成）**：`apps/reader-slice` 的 R-2a 骨架 + 书架页、R-2b 纸墨阅读页、R-2c 搜索 / 详情 / 书源 / 导入、R-2d 订阅三页 + 首页、R-2e 书签 / 规则 / 维护 + 收尾全部完成；`BookmarksPage` / `RulePage` / `MaintenancePage` 按纸墨规范重做，对应 Binder 已迁出，旧 `in-*` 页面布尔值全部删除；`main.rs` 仅保留入口与 Shell / Binder 注册（174 行）。
- **Windows W1 基础能力（已落地，W1-R 整改完成）**：按 `XY-DESIGN-005` 实现窗口默认 1280×800、最小 720×520、退出保存与重启恢复窗口尺寸/最大化状态；LayoutClass 动态断点；Compact 底部栏 / Medium-Expanded Rail / Large+ 侧栏；书架 Flex 网格与右键菜单、搜索/书源/规则宽屏双栏、订阅源+文章+阅读三栏；阅读正文 720px 居中并随窗口变化动态重排；`Ctrl+S/W/,/F`、`Alt+Left`、`Space/PageUp/PageDown` 与 Esc 逐层关闭；实施见 `XY-IMPL-020 §11`。
- **W1 审查与整改（已完成并收口，见 `XY-IMPL-020 §12`、`XY-IMPL-022`）**：`XY-AUDIT-002` 的 P0/P1/P2 已闭环——跨断点路由归一化、Medium 订阅单栏、书签/规则可达、OverlayStack 统一浮层与「再按一次返回书架」、未保存/删除确认、离开阅读页会话收尾、Backspace/Alt+Right/Ctrl+F 与重启路由恢复、UI 去除 Platform/`xy-text` 依赖、Core 校验上移、门禁脚本 `tools/ui_gate.py`、列表键盘焦点与 `Import` 滚动；无 `let _ =` 吞错。`R2-02` 根壳页面模型分组在 VS-17 完成（`app.slint` 819→623，9 个页面 global，冻结上限 760）；订阅源图标卡片网格已在 VS-17 收口。
- **VS-17 书架分组与编辑态（已完成，见 `XY-IMPL-022`）**：虚拟只读「全部/默认」+ 自定义分组 CRUD/重排/删除（迁移 `0011`，schema v11）、S17 选择模式批量移动/删除、`BOOK_PIN_BASE` 置顶与拖拽排序、书籍信息与书架入口换源、`Route::BookGroups`(15/S10) 与 `shelf_group_code` 恢复、订阅源网格多断点收口；新基线测试 84、根 workspace 222、切片 12 项通过。
- **VS-18 缓存查看与维护补全（已完成，见 `XY-IMPL-023`）**：Core `cache/` 模型/端口/用例与 Data `DefaultCacheRepository`（`CacheStore.list_all_cache_entries` + `BlobStore`），概览只读元数据聚合 6 类（未知 kind 归 `Other`、负字节归零），清理逐条先删 Blob 再删行、失败即停保留行并带阶段与 key；维护页新增缓存概览/分 kind 明细/刷新/分类与全量清理二次确认/空错成功态，`Other` 只展示不单清；06-2 仅复核回归保留（`confirm_restore` 降级提示与测试通过）；无新表/迁移（schema v11），不触碰 `cache_entries` 与用户表；测试 89/227/12、`app.slint=630`（上限 760），证据 `docs/test/evidence/vs-18/`（13 张）。
- **VS-19 应用外观基础设置（已完成，见 `XY-IMPL-024`）**：Core `settings/` 外观模型/端口/用例与 Data `DefaultSettingsRepository` 读写 `appearance.settings`（与 `reader.settings` 隔离；缺省默认、损坏拒绝不覆盖），Platform `DesktopSystemThemeSource`（Windows 注册表代码已写，非 Windows/失败 `Unknown` 按浅色），Feature `AppearanceFeature` 与 Host 装配；主题模式三档、全局字体缩放三档（0.90/1.00/1.15，仅作用 UI）、书架封面显示开关（仅本地路径/`file://` 加载，远程封面占位）与舒适/紧凑密度；维护页(11)临时「应用外观」区块（不新增 Route），`Theme` 动态浅/深 token 与 14 个 `font-*` token，阅读正文主题/字号保持 `ReaderSettings` 独立；`ui_gate.py` 新增除 `theme.slint` 外禁硬编码颜色/字号规则；无新表/迁移（schema v11）；测试 106/244/12、`app.slint=648`（上限 760），证据 `docs/test/evidence/vs-19/`（20 张）；边界：不宣称 S14/S21 全量，Windows 主题检测未实机验证、不监听系统事件。
- **VS-20 首页补缺（已完成，见 `XY-IMPL-025`）**：Core 新增 `LocalDateProvider`、`ReadingGoal`/`GoalProgress`/`DailyReadingTotals` 及目标读写用例，扩展 `SettingsRepository`（`"reading.goal"`、`"stats.local_date_offset_min"`）与 `ReadingSessionRepository`（`load_daily_totals`/`list_existing_book_totals`）；Platform `DefaultLocalDateProvider` + `SqliteReaderStore` 构造注入 provider，会话写入/两套重建/备份恢复统一在 Rust 按 `start_at` 本地日期聚合（`read_words=SUM(word_count)`，替换旧 UTC 行）；Host `ensure_local_date_summaries()` 在启动/恢复/进首页/刷新时校验标记（缺失/损坏/越界/偏移变化重算，失败保留旧标记重试）；首页新增今日阅读目标卡片（时长/字数、进度、设置/修改内联表单、清除）、14-1 刷新保旧、14-3 推荐源按 `source_key` 筛选、14-4 打开阅读失败停留首页、07-3 最近阅读先过滤已删书再截断 ≤3 本（空态「去发现」）；无新表/迁移（schema v11）；测试 119/257/12、`app.slint=660`（上限 760），证据 `docs/test/evidence/vs-20/`（15 张）；边界：不宣称 P4 全量（连续天数与关闭首页开关待确认），不监听运行中时区/午夜事件。
- **VS-21 词典查词（已完成，见 `XY-IMPL-026`）**：用户确认候选 A（长按选词 + 就近操作条「复制｜查词」，复制保留）；Core `dictionary/`（`DictionaryQuery`/`DictionaryMatch`/`DictionaryRuleFailure`/`DictionaryLookupResult`、`DictionaryRepository`、`LookupDictionary`、`ReadingError::RuleFailed`）、Data `DefaultDictionaryRepository` + `FixtureDictionaryExecutor`（仅 `fixture://dict` 的「星阅」「剑」「剑意」，其他 `url_rule` 结构化失败，不联网/不伪造释义；启用规则按 `sort_order ASC, name ASC`、禁用跳过、首条命中短路、失败收集）、Feature `DictionaryFeature`（`lookup/retry/clear`）、Host `dictionary()/dictionary_mut()`、`Overlay::ReaderDictionary`（优先级 7）、阅读页 `ReaderText` 字符级长按/拖动选区/操作条/复制与 `ReaderDictionarySheet` 六态浮层（`idle/loading/hit/nomatch/no-rules/failed`，宽屏 720px 居中、窄屏 641–760 显示拖动条，覆盖浅色/深色与键盘可达）；不暂停阅读、不改页码/进度/书签/缓存；复用 `dict_rules` 无新表/迁移（schema v11）；测试 138/276/16、`app.slint=686`（上限 760），证据 `docs/test/evidence/vs-21/`（18 张）；边界：不接真实网络/JS 规则执行器、字符级选区（非词级）、结果区未做内部滚动、`≤640px` 未在桌面实测、底栏/三点菜单不新增项。
- **真实源接入准备 P0/P1/P2/P2b/P3/P4（已完成，见 `XY-IMPL-027`、`XY-IMPL-028`、`XY-IMPL-029`、`XY-IMPL-030`）**：D1/D2/D3 已采纳；Core 新增 `SourceCancel`/`SourceRequestContext`/`SourceFailure`/`SourceErrorKind`/`SearchBooksResult` 与 `ReadingError::SourceFailed`，`BookDiscoveryPort` 四方法带来源上下文与 `source_key`/`toc_url`，`fetch_chapters` 防串源；Data 新增 `DataError::SourceFailure` 并保留 `Source(String)`，正文链路失败不写缓存；Platform `source_bridge/`（`LegacySourceDiscovery`/`LegacyChapterSource`）经旧 `xy-domain`/`xy-net`/`xy-source`/`xy-js` 适配规则主链，生产注入 `QuickJsEvaluator`（每任务隔离 Runtime、3s/64MB），`@js:` 搜索 URL/字段/正文全阶段可执行、字段级 JS 异常映射 `Script`、取消可中断规则钩子内死循环、外层超时/取消优先；**P3 落地**：Core `SourceFailure/ReadingError::user_message` 仅按 `kind` 输出友好文案（不暴露 snippet/规则/请求）；Host `CompositeBookDiscovery` 按启用真实文本源动态二选一（否则夹具、失败不回落）+ `HostChapterSourceRouter` 本地/夹具/在线三路正文；Feature `SearchState::Partial` 保留 items/failures，全部失败提示「全部源失败」；搜索页显示「部分源失败/全部源失败」+「重试」（保留关键词）；Host 本地回环 HTTP 集成测试 2 项（生产 HttpClient+QuickJS 全链路、换源失败保留旧源、部分/全部失败不回落夹具）与 Xvfb 1280×800/720×520 实测（`docs/test/evidence/p3/` 6 张）；`source_bridge` 19 项、切片 16 项；**P4 落地**：Platform `RealDictionaryExecutor`（`http(s)` GET 模板 `{q}`/`{{key}}` + `java_url_encode` + 旧 `xy-rule` 显示规则 + QuickJS；15s/2 次/4MB，失败单句可读不泄 snippet）与 `RealFeedFetch`（旧 `xy-net` HTTP + `xy_net::parse_feed` 解析 RSS 2.0/Atom 1.0/RDF；20s/2 次/8MB，相对链接/正文/时间/类型映射）；Host `CompositeDictionaryExecutor`（`fixture://dict` 走夹具）与 `CompositeFeedFetch`（`fixture://` 走夹具，真实失败不回落）；`RefreshSubscription` 失败状态改记 `user_message()` 并保留旧条目/已读/进度；订阅测试源迁移 `fixture://feed/...`；Platform 直接依赖 `xy-rule`；Host 回环集成测试 2 项（词典真实规则/未命中/500/夹具无网络短路；RSS/Atom 成功、500/坏 XML 保留旧条目与已读进度、不回落夹具）；Go 工具链与 `compat-scan` 复跑结果与归档一致；测试 **171/309/16**（P4 当时基线，现为 172/310/18）、`app.slint=686`；**已知边界：真实外网/自签证书/Windows/Android 未验证，UI 异步化首切片见 `XY-IMPL-031`（搜索/详情/目录/词典/订阅/首页/换源已迁出）、Reader 路径见 `XY-IMPL-032`（正文打开/切章/目录/书签/重试/换源后打开已迁出；连接级取消与耗时/压测未做），订阅 `enclosure`/`media:*` 未映射，词典显示规则仅旧规则子集**。
- **UI 在线接口异步化——Reader 路径（已完成，见 `XY-IMPL-032`）**：Core `LoadChapter` 派生 `Clone` 并新增纯本地 `reflow`；Feature 新增 `ReaderChapterTask`/`ReaderChapterOutcome`/`ReaderOpenAction` 与 `begin_open`/`begin_open_at`/`begin_jump_in_book`/`begin_next_chapter`/`begin_previous_chapter`/`begin_retry_current`/`finish_open`/`finish_chapter_load`，原同步 API 保留；UI `RequestGenerations` 新增第 9 个槽 `reader_load`，`open_reading_async` 统一打开/目录/书签/恢复/Alt+Right/换源后打开，并按代次与来源路由丢弃过期结果；`chapter_turn_async` 保存旧进度→后台加载→成功后保存新进度；同书跳转提交前保留旧页，失败不改当前章；设置/视口重排只作用于内存正文，清缓存后也不触发网络补拉；9 个打开调用点错误文案与换源快照回放/前进栈语义保留；切片 **18 项**、五 crate **172**（Host +1）、根 workspace **310**、`app.slint=686`；**边界：取消为代次丢弃而非连接级中断；未做真实外网、实机、主线程耗时与并发压测**。
- **UI 在线接口异步化首切片（已完成，见 `XY-IMPL-031`）**：App Shell 新增固定工作池（4 线程）、容量 256 作业/结果队列、16ms `Timer` 轮询与 8 个请求代次槽（`apps/reader-slice/src/async_tasks.rs`）；Core 7 个在线用例派生 `Clone`，Feature 新增 `prepare_*`/`apply_*_result` 任务边界（搜索、详情加载、目录更新、词典查词/重试、订阅刷新、首页推荐、换源候选与确认），原同步 API 保留；UI 搜索/详情/词典/订阅/首页/换源改为后台执行并显示加载提示，重置/关闭/新请求后丢弃过期结果；不跨线程传递 `Window`/`AppState`；切片 **17 项**测试通过、零告警，五 crate 171、根 workspace 309、`app.slint=686`；**当时边界：`ReaderFeature` 在线打开/切章/重试与换源后打开新目录仍同步调用（已由 `XY-IMPL-032` 完成）；未做并发压力/主线程耗时实测，取消仅代次丢弃结果而非连接级中断**。
- **引擎切片 E3（已完成，见 `XY-IMPL-035`）**：新建 `crates/xy-reader-js`（`rquickjs 0.13`；每线程长期 Runtime/每 job 新 Context；默认 4、clamp 1–6 worker；3s 超时/64MB/重建；prelude 与宿主 API 按域迁移；`HttpFetcher`/`CookieStore`/`RuleBridge` 端口）；`xy-reader-model` 扩 `ports/js_bridge.rs` 与 `JsEvalRequest.cancel`；Host 过渡适配 `SharedCookieStore`/`LegacyHttpFetcher`/`HostRuleBridge`（`legacy-engine` 可选 feature 保留 `s3_diff`）；API 92 项对照 77 支持/15 登记不支持（A 5 + B 3 + C 7）；`java.ajax` 401 回环与旧实现一致、Challenge 单次不重试不交互、Cookie 共享、取消/超时映射；纯 JS 1/4/6 worker 469/862/874 ops/s（RSS 近似 +3.3/+6.2/+8.5MB）与 ajax 回环 4/6 worker 1012/1067 ops/s，证据 `docs/test/evidence/engine-slice/e3/`；根 **367**、切片 18、`engine_gate`/`ui_gate`/fixture 通过；边界：旧阻塞 HTTP 不能真中断在途 I/O（E4 已由 `xy-reader-net` 替换 Host 适配）、HostRuleBridge 1 worker 重入可能自锁、非对称/TTF/RAR/WebView 登记后置（E4 已完成，见 `XY-IMPL-036`）。
- **引擎切片 E4（已完成，见 `XY-IMPL-036`）**：新建 `crates/xy-reader-net`（13 个 src + 7 tests/support + 1 example，共 2887 行、最大 `src/client.rs` 303 行；`reqwest 0.12` `default-features=false` + `rustls-tls`/`http2`/`brotli`/`gzip` + tokio，仅依赖 `xy-reader-model`）；`NetClient` 总 deadline 取消、手动重定向（上限 5、303/301/302 POST→GET、跨 origin 剥离显式 Cookie/Authorization）、连接池、响应 charset header>meta>hint>UTF-8>GB18030（修带引号 meta）；`MemoryCookieStore` 内存域/路径/secure/expiry/Max-Age/remove、不落盘，`enabledCookieJar` 开/关与 JS/Host 共用；`ConcurrentRate::parse("3/1000"/"500"/"")`；挑战三分类 `HttpStatus(403/503)`/`HtmlMarker`/`TlsHandshakeReset` 与 429→`RateLimited`、Challenge 不重试/RateLimited 退避/401 普通响应；URL options `charset/method/headers/body/retry` 映射、`proxy`/`type`/`webView:true` 显式 `Unsupported` 诊断不静默；规则 `<,{{page}}>` 简写修复；`NetHttpFetcher` 同步端口专用线程 2-worker runtime + `sync_channel`、`Drop` 不 join、tokio 上下文调用返回 `Unsupported`；Host 删除旧 `cookie_store.rs`/`http_fetcher.rs`，重导出 `NetHttpFetcher`/`MemoryCookieStore` 并移除未用 `xy-net` 直接依赖；`SourceErrorKind::Challenge/RateLimited` 与文案映射；S-5a 本地回环 `h2c_br` 12117.6 ops/s（p50 0.305 / p95 0.523 / p99 0.825 ms）与 `h1_identity` 15172.1 ops/s（p50 0.456 / p95 0.950 / p99 1.516 ms），证据 `docs/test/evidence/engine-slice/e4/s5a_http_bench_20261225.{md,json}`（h2c prior-knowledge 口径，非 TLS ALPN；S-5b 后置）；根 **402**、切片 18、`engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；边界：限流仅解析不执行每源/每 host 限流（留 E5 调度器）、同步 `NetHttpFetcher` 单次不重试、proxy/type 仅显式 `Unsupported`、无 WebView/wreq；**待用户确认进入 E5**。
- **引擎切片 E3（已完成，见 `XY-IMPL-035`）**
  - **真实源接入后续**：`XY-PLAN-008` P1～P4 已完成，本专项收口；UI 异步化两个增量均已完成（`XY-IMPL-031`/`XY-IMPL-032`），Reader 在线路径已迁出；`XY-PLAN-009` R-2 还需补连接级取消与主线程耗时/并发压测证据；真实外网/自签证书与 Windows/Android 尚待实机验证，不宣称跨平台端到端完成；
  - **后续规划（已文档化，未启动）**：`XY-PLAN-009` 1.0 发布收口（真实书源验收集/性能/安全/数据/架构门禁与 CI/发布工程；增补 1 衔接 `XY-PLAN-014` 与 G0 Go/No-Go）、`XY-PLAN-010` Windows 实机验收 + Android 新基线立项（需开工确认）、`XY-PLAN-011` XY-IR 新规则引擎与旧引擎依赖退出（已归档，被 `XY-PLAN-013/014` 取代）、`XY-PLAN-012` 1.0 后产品能力候选（未立项）、`XY-PLAN-013` 新引擎目标架构与演进方案（建议稿·设计冻结 v1.0 补充 2：§11.1 规定 1.0 前只做 `xy-reader-model/rule/js/net/source` 五 crate 切片，按 `XY-PLAN-014` 实施中（E4 完成））、`XY-PLAN-014` 1.0 前引擎切片实施方案（**已启动：2026-12-25 用户确认，E0、E1、E2、E3、E4 已完成，待用户确认进入 E5（`XY-IMPL-036`）**：E0–E6，旧壳 + 新内核，旧引擎保留 `Legacy` 回退，G0 No-Go 不阻塞 1.0）；
  - **架构门禁**：按 `XY-ENG-002` 建基线并落地自动检查（当前仅 `tools/ui_gate.py` 切片级检查）。
- **旧 Android 分支**：`apps/android`、`XY-PLAN-005` 保留用于追溯；不参与新基线设计与验收。

## 2. 文档入口

**唯一入口**：[`00-项目文档总索引.md`](00-项目文档总索引.md)（v4.54，状态快照 + 文档地图 + 维护规则）。

| 文档 | 用途 |
|---|---|
| [`XY-OVERVIEW-001 v1.7`](docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.7.md) | 项目总览：定位、决策、真实状态、架构总览、文档地图 |
| [`XY-PLAN-006 v1.1`](docs/plan/XY-PLAN-006_剩余切片计划_VS-16起_v1.1.md) | 新基线剩余切片计划（VS-16 起）与横切整改 |
| [`XY-PLAN-008 v1.0`](docs/plan/XY-PLAN-008_真实源接入准备与端口适配方案_v1.0.md) | 真实源接入准备与端口适配实施方案（已确认执行；P1～P4 全部完成）：缺口 G1～G7、Core/Data 契约与 Platform `source_bridge` 适配（`QuickJsEvaluator`、`RealDictionaryExecutor`、`RealFeedFetch`）、Host 双轨/三路路由与 UI 失败提示（`XY-IMPL-029`）、真实词典/订阅与兼容回归（`XY-IMPL-030`）、P0～P4 阶段与失败注入矩阵、§6.1 实施进展 |
| [`XY-PLAN-009 v1.0`](docs/plan/XY-PLAN-009_1.0发布收口与质量验收方案_v1.0.md) | 1.0 发布收口与质量验收方案（待启动；增补 1：允许与 `XY-PLAN-014` 引擎切片并行，R-1/R-5/R-7 衔接，R-7 写入 G0 Go/No-Go；`XY-PLAN-008` P1～P4 已完成，前置满足；UI 同步边界已由 `XY-IMPL-031`/`XY-IMPL-032` 清除）：R-1 真实书源验收集、R-2 稳定性性能、R-3 安全隐私、R-4 数据升级恢复、R-5 架构门禁与 CI、R-6 发布工程合规、R-7 功能验收与发布准入 |
| [`XY-PLAN-010 v1.0`](docs/plan/XY-PLAN-010_平台验收与Android新基线立项方案_v1.0.md) | 平台验收与 Android 新基线立项方案（待启动）：Windows 实机验收、Android 新基线立项与首切片（需用户确认）、macOS/iOS/Web 决策门、既有 UI 待优化收口 |
| [`XY-PLAN-011 v1.0`](docs/plan/XY-PLAN-011_XY-IR与新规则引擎演进方案_v1.0.md) | XY-IR 与新规则引擎演进方案（**已归档·被 `XY-PLAN-013/014` 与 `XY-ADR-0012` 取代，禁止并行开发**）：I-0 基线与门禁、I-1 规格收口、I-2 Legado 前端/编译器、I-3 执行器/JS 桥、I-4 差分回放、I-5 切换灰度、I-6 移除旧依赖；不偷跑当前旧引擎过渡路线（`XY-PLAN-008` P1～P4 已完成，真实规则仍走旧 `xy-rule`/`xy-js`/`xy-net`） |
| [`XY-PLAN-012 v1.0`](docs/plan/XY-PLAN-012_1.0后产品能力候选清单_v1.0.md) | 1.0 后产品能力候选清单（非执行计划、未立项）：P-01～P-12 书源安全/高级请求/调试、WebDAV、高级订阅媒体、TTS、AI、首页个性化、阅读笔记、词典体验、系统能力、备份诊断扩展；A/B/C 建议分组与立项门槛 |
| [`XY-PLAN-013 v1.0`](docs/plan/XY-PLAN-013_新引擎目标架构与演进方案_v1.0.md) | 新引擎目标架构与演进方案（**已立项：2026-12-25，`XY-ADR-0012`；设计冻结；按 `XY-PLAN-014` 实施（E0、E1、E2、E3、E4 已完成，待用户确认进入 E5）；S-3/S-4/S-5a 已完成、§6 已回填基准；补充 3：按 MD3 文档校订语法/边界**）：11 个 `xy-reader-*` crate 目标架构与目录、D1–D4 锁定决策、4458 源语料依据、规则/JS/网络/调度/存储机制、7 项 Spike、五步迁移与逐步核查、影响文档与 ADR 清单、§12.2 条款级冲突对照（20 份现行文档 + 代码/迁移事实，24 条 = 冲7/张4/缺5/名4/合4，逐条给行号、修订动作与时机）、问题账本（0 Blocker）与 19 项核查记录；§11.1 规定 1.0 前只做 `xy-reader-model/rule/js/net/source` 五 crate 切片（旧 UI/存储/排版/备份保留，M5 后置）；MD3 开发文档只作语义核对，不扩大 1.0 范围 |
| [`XY-PLAN-014 v1.0`](docs/plan/XY-PLAN-014_1.0前引擎切片实施方案_v1.0.md) | 1.0 前引擎切片实施方案（**已启动：2026-12-25 用户确认，E0、E1、E2、E3、E4 已完成，待用户确认进入 E5（`XY-IMPL-036`）；补充 1：MD3 文档对照校订**）：1.0 = 旧壳 + 新引擎内核（`model` 拆出、`rule`/`net`/`source` 新写、`js` 迁 rquickjs 0.13 + 线程池）；E0 范围冻结与 G0 → E1 规范闸门/夹具/基准/`tools/engine_gate.py`（关闭 013 §12.2 冲1–冲7+张1/张3/张4+缺2/缺4，新建 `XY-ADR-0012/0013`、ARCH-007 升 v1.3 等）→ E2 rule → E3 js → E4 net → E5 source 灰度切换 → E6 1.0 衔接；每步核查与回退；K1–K6（只加 5 crate / 旧四件保留为 `Legacy` / 不改 schema / 不改 UI / Reader 沿用 `XY-IMPL-032` / 挑战三分类）；G0 No-Go 回 `Legacy` 照常发布；TTS/备份扩展/WebDAV/WebView/登录/Rhino 全量互操作/扩展字段后置 |
| [`XY-DESIGN-005 v1.0`](docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md) | Windows W1 桌面入口、断点、导航、双栏与交互设计 |
| [`XY-DESIGN-006 v1.0`](docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md) | 纸墨阅读界面设计：目录/书签、三点菜单、换源弹层、响应式高度与 VS-21 选词查词（§4.8；§7 已登记当前实现边界） |
| [`XY-DESIGN-007 v0.1（已确认归档）`](docs/design/XY-DESIGN-007_VS-21选词查词交互规范评审稿_v0.1.md) · 原型 [`ui-prototype-vs21-dictionary.html`](docs/design/ui-prototype-vs21-dictionary.html) | **VS-21 选词查词评审稿（已确认归档：候选 A，已并入 `XY-DESIGN-006 §4.8`，仅保留决策记录）**：候选 A 就近操作条 / 候选 B 上下文菜单、长按选词扩选、词典浮层五态、Overlay 优先级 7、实现计划与验收 |
| [`XY-IMPL-020 v1.0`](docs/engineering/XY-IMPL-020_UI界面拆分基线与目录组织检查记录_v1.0.md) | UI 拆分基线检查与实施记录：目标目录、页面/Binder 映射、R-2a～R-2e 分批迁移、Windows W1 桌面端基础与 W1-R 整改（§11、§12）、VS-18 维护页模型补充（§13）、VS-19 外观模型补充（§14）、VS-20 首页模型补充（§15）及 VS-21 阅读页选区/词典模型补充（§16） |
| [`XY-IMPL-021 v1.0`](docs/engineering/XY-IMPL-021_VS-16发现页实现记录_v1.0.md) | VS-16 发现页实现记录：Core/Data/Feature/Host/UI 改动、迁移 0010、测试与 720/960/1280 截图证据、已知边界 |
| [`XY-IMPL-022 v1.0`](docs/engineering/XY-IMPL-022_VS-17书架分组与编辑态实现记录_v1.0.md) | VS-17 书架分组与编辑态实现记录：R2-02 拆壳（`app.slint` 819→623）、分组 CRUD/迁移 0011、S17、拖拽排序、书籍信息/换源、Route 15 恢复、订阅网格收口与 24 张证据 |
| [`XY-IMPL-023 v1.0`](docs/engineering/XY-IMPL-023_VS-18缓存查看与维护补全实现记录_v1.0.md) | VS-18 缓存查看与维护补全实现记录：`CacheRepository` 统计/分类与全量清理（Blob+行两阶段、失败保留行）、维护页概览/分 kind 明细/二次确认/空错成功态、06-2 仅回归、89/227/12 测试与 13 张多断点证据 |
| [`XY-IMPL-024 v1.0`](docs/engineering/XY-IMPL-024_VS-19应用外观基础设置实现记录_v1.0.md) | VS-19 应用外观基础设置实现记录：主题模式三档/全局字体缩放三档/书架封面开关与密度、`appearance.settings` 独立持久化、`SystemThemeSource` 与未知按浅色、`Theme` 动态 token 与 Slint 1.19 注入方案、维护页临时外观区块、106/244/12 测试与 20 张多断点证据 |
| [`XY-IMPL-025 v1.0`](docs/engineering/XY-IMPL-025_VS-20首页补缺实现记录_v1.0.md) | VS-20 首页补缺实现记录：今日阅读目标/进度/清除、14-1 刷新保旧、14-3 `source_key` 筛选、14-4 打开失败停留首页、07-3 最近阅读 ≤3、本地日期重建与偏移标记重算、`HomeUi` 13 属性/12 回调、119/257/12 测试与 15 张多断点证据 |
| [`XY-IMPL-026 v1.0`](docs/engineering/XY-IMPL-026_VS-21词典查词实现记录_v1.0.md) | VS-21 词典查词实现记录：候选 A 长按按字选词/拖动扩选/操作条「复制｜查词」/复制保留、词典六态浮层与响应式、`Overlay::ReaderDictionary` 优先级 7、Core/Data/Feature/Host 词典链路与夹具执行器边界、`ReaderUi` 62 属性/40 回调、`app.slint=686`、138/276/16 测试与 18 张实测证据 |
| [`XY-IMPL-027 v1.0`](docs/engineering/XY-IMPL-027_真实源接入准备_P1P2实现记录_v1.0.md) | 真实源接入准备 P1/P2 实现记录：Core/Data 源端口与 `SourceFailure`/`SourceFailed`/`DataError::SourceFailure` 契约、Platform `source_bridge` 无 JS 适配（搜索/详情+目录/正文/URL 解析、章节 options、超时取消、零外网测试）、测试 163/301/16 与边界 |
| [`XY-IMPL-028 v1.0`](docs/engineering/XY-IMPL-028_真实源接入准备_P2b实现记录_v1.0.md) | 真实源接入准备 P2b 实现记录：Platform `production_engine` 注入 `QuickJsEvaluator`（3s/64MB）、`@js:` 全阶段执行、JS 异常→`Script`、`Env.cancel` 中断规则钩子 JS、外层超时/取消优先、3 项 JS 测试、测试 166/304/16 与边界 |
| [`XY-IMPL-029 v1.0`](docs/engineering/XY-IMPL-029_真实源接入准备_P3实现记录_v1.0.md) | 真实源接入准备 P3 实现记录：Host `CompositeBookDiscovery` 双轨发现（不回落夹具）与 `HostChapterSourceRouter` 三路正文；Core/Feature 友好错误文案（不含 snippet）；`SearchState::Partial` 保留 items/failures；搜索页部分/全部失败提示 + 重试（保留关键词）；本地回环 HTTP 集成测试 2 项与 Xvfb 1280×800/720×520 实测 6 张；测试 169/307/16 与 UI 主线程同步边界 |
| [`XY-IMPL-030 v1.0`](docs/engineering/XY-IMPL-030_真实源接入准备_P4实现记录_v1.0.md) | 真实源接入准备 P4 实现记录：Platform `RealDictionaryExecutor`（HTTP + 旧 `xy-rule` 显示规则 + QuickJS，15s/2 次/4MB，失败单句不泄 snippet）与 `RealFeedFetch`（`xy-net::parse_feed` 解析 RSS 2.0/Atom 1.0/RDF，20s/2 次/8MB，相对链接/正文/时间/类型映射）；Host `CompositeDictionaryExecutor`/`CompositeFeedFetch` 双轨（`fixture://` 走夹具、真实失败不回落）；`RefreshSubscription` 失败状态改记 `user_message()` 并保留旧条目/已读/进度；Platform 直接依赖 `xy-rule`；Host 回环集成测试 2 项；Go 工具链与 `compat-scan` 与归档一致；测试 **171/309/16**、`app.slint=686`；边界：真实外网/跨平台未验证、UI 主线程同步、订阅媒体扩展未映射、词典规则旧子集 |
| [`XY-IMPL-031 v1.0`](docs/engineering/XY-IMPL-031_UI在线接口异步化首切片实现记录_v1.0.md) | UI 在线接口异步化首切片实现记录：App Shell 固定工作池/结果队列/16ms 轮询/请求代次；搜索、详情加载、目录更新、词典、订阅刷新、首页推荐、换源候选与确认改为后台任务；切片 17 项测试通过；Reader 在线路径留后续与取消/性能边界 |
| [`XY-IMPL-032 v1.0`](docs/engineering/XY-IMPL-032_UI在线接口异步化Reader路径实现记录_v1.0.md) | UI 在线接口异步化 Reader 路径实现记录：`LoadChapter::reflow` 本地重排、Feature 章节任务与 begin/finish 边界、UI `reader_load` 代次 + `open_reading_async`、9 个打开点/切章/目录/书签/重试/换源后打开迁移；切片 18、五 crate 172、根 310、`app.slint=686`；边界：代次丢弃非连接级取消、未做外网/实机/耗时压测 |
| [`XY-IMPL-033 v1.0`](docs/engineering/XY-IMPL-033_E1引擎切片文档闸门与门禁基建实现记录_v1.0.md) | E1 引擎切片文档闸门与门禁基建实现记录：新建 ADR-0012/0013、9 份现行文档升版（ARCH-007 v1.3、ARCH-010/011 v1.1、ENG-001/002 v1.1、SPEC-003 v1.5、SPEC-005 v0.2、COMPAT-001 v0.5、ADR-0000 v1.4）+ 3 份补注 + PLAN-011 归档；200 源夹具 `docs/compat/engine-slice-200/`；`tools/engine-bench` 旧规则基线；`tools/engine_gate.py`（errors=0）+ CI 骨架（未远端实跑）；S-1（rquickjs 0.13，6/6 通过）与 S-2（维持 D3、默认 4 线程）报告；10/10 核查项 `[x]`；用户已确认进入并完成 E2 |
| [`XY-IMPL-034 v1.0`](docs/engineering/XY-IMPL-034_E2模型拆分与规则引擎实现记录_v1.0.md) | E2 模型拆分与规则引擎实现记录：`xy-reader-model` 拆分、`xy-reader-rule` 新建（`ir/`+`exec/`，33 文件、最大 368 行）；按 `XY-SPEC-005 v0.2（校订 1）` 实现 `@@` 模板标志、`%%` Interleave、连接符/模板上下文/JS 指令校验、URL options（`webView:true` 诊断、`<,{{page}}>`）、Java 正则语义与 unsupported 字段诊断；S-3 差分 5761/4613/1067/81（legacy_bug 28 / unsupported_1_0 53 / 其余 0、unexplained 0）、S-4 维持 XPath D2 子集并回填 §3.4；E2 基准 7 项 eval 不劣于旧引擎；根 346 / 切片 18 / `engine_gate`/`ui_gate`/fixture 通过；9/9 核查 `[x]`（后续 E3 已完成，见 `XY-IMPL-035`） |
| [`XY-IMPL-035 v1.0`](docs/engineering/XY-IMPL-035_E3_JS层实现记录_v1.0.md) | E3 `xy-reader-js` 实现记录：线程池（默认 4 / 1–6、每 job 新 Context、3s/64MB/重建）、端口与 Host 过渡适配（Cookie/LegacyHttpFetcher/RuleBridge）、92 项 API 对照（77 支持/15 登记不支持）、`java.ajax` 401/Challenge/Cookie/取消测试、1/4/6 worker 与 ajax 4/6 压测；根 367 / 切片 18 / 门禁通过；8/8 核查 `[x]`（E4 已完成，见 `XY-IMPL-036`） |
| [`XY-IMPL-036 v1.0`](docs/engineering/XY-IMPL-036_E4_网络层实现记录_v1.0.md) | E4 `xy-reader-net` 实现记录：异步 `reqwest 0.12`（rustls/http2/brotli/gzip）+ tokio、手动重定向/取消/重试退避、内存 Cookie 与 `enabledCookieJar`、限流解析、挑战三分类、URL options、`<,{{page}}>`、`NetHttpFetcher` 同步端口、Host 切换；测试 +35（根 402 / 切片 18 / 门禁通过）；S-5a 证据 `docs/test/evidence/engine-slice/e4/`；9/9 核查 `[x]`，待用户确认进入 E5 |
| [`E3-JS-API-对照表`](docs/plan/spike-reports/E3-JS-API-对照表.md) | E3 API 逐项对照（92 项、A/B/C 档、语料源数/调用点、15 项不支持与替代/后置）；压测证据 `docs/test/evidence/engine-slice/e3/` |
| [`XY-PLAN-007 v1.3`](docs/plan/XY-PLAN-007_后续切片VS-16至VS-21约束与实施方案_v1.3.md) | 后续切片（VS-16～VS-21）直接/间接约束与分层实施方案（v1.3 三次复核修订 + VS-18～VS-21 完成同步） |
| [`XY-AUDIT-002 v1.0`](docs/engineering/XY-AUDIT-002_UI规范审查报告与W1整改方案_v1.0.md) | UI 规范审查报告与 W1 整改方案：P0 功能阻断、P1 架构收口、P2 可访问性/视觉、`W1-R1`～`W1-R4` 实施批次与验收矩阵 |
| [`XY-DESIGN-003 v0.4`](docs/design/XY-DESIGN-003_MD3重设计_全界面规范_v0.4.md) | **目标页面地图/仅参考**：28 全屏 + 13 浮层页面编号地图，不作为新基线 UI 实现依据 |
| [`XY-DESIGN-004 v1.2`](docs/design/XY-DESIGN-004_页面主路径与功能分层_v1.2.md) | 页面主路径与功能分层 |
| [`XY-ARCH-005 v1.2`](docs/design/XY-ARCH-005_主路径边界与模块职责_v1.2.md) | 主路径边界、Feature/Core 端口与数据归属 |
| [`XY-ARCH-007 v1.3`](docs/design/XY-ARCH-007_目录组织与模块划分规范_v1.3.md) | 新基线目录、文件拆分标准与 R-2 目标目录 |
| [`XY-ARCH-008 v1.0`](docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md) | 多平台 UI：共享无头核心、薄 Binder、独立 Shell |
| [`XY-ARCH-009 v1.0`](docs/design/XY-ARCH-009_平台能力矩阵与适配边界_v1.0.md) | 平台能力矩阵、降级与适配边界 |
| [`XY-ARCH-010 v1.1`](docs/design/XY-ARCH-010_源与规则执行架构_v1.1.md) | 源与规则执行目标架构、JS 沙箱与迁移路线 |
| [`XY-ARCH-011 v1.1`](docs/design/XY-ARCH-011_横切与非功能架构规范_v1.1.md) | 线程、取消、错误、诊断、性能与安全底线 |
| [`XY-ENG-001 v1.1`](docs/engineering/XY-ENG-001_代码与命名规范_v1.1.md) · [`XY-ENG-002 v1.1`](docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v1.1.md) | 代码命名规范 / 架构门禁与 CI 检查规范 |
| [`XY-SPEC-005 v0.2（校订 1）`](docs/spec/XY-SPEC-005_XY-IR规则引擎规格书_v0.2.md) | XY-IR 规则前端与执行规格（1.0 前 E2 实施依据；`%%` 为交替取值、`@@` 为模板默认规则标志，MD3 对照范围与差异四分类见 §4.1） |
| [`XY-COMPAT-001 v0.5（补充 1）`](docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.5.md) | Legado 兼容性契约与 C2 清单；§12.6 登记 Legado-with-MD3 开发文档差异（不改变 1.0 范围） |
| [`XY-SPEC-003 v1.5`](docs/spec/XY-SPEC-003_内部接口契约_v1.5.md) · [`XY-SPEC-006 v1.0`](docs/spec/XY-SPEC-006_数据库设计_v1.0.md) · [`XY-SPEC-007 v2.1`](docs/spec/XY-SPEC-007_主路径数据基础设计_v2.1.md) | 接口契约 / 数据库设计 / 主路径数据基础 |
| [`XY-ADR-0000 v1.4`](docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.4.md) | ADR 模板与决策索引（含 ADR-0010/0011） |
| [`docs/archive/`](docs/archive/README.md) | 被替代历史文档（只读） |

> **UI 口径**：新基线 UI 以 [`XY-ARCH-008`](docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md) + [`XY-DESIGN-005`](docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md)/[`XY-DESIGN-006`](docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md) 为准；`XY-DESIGN-003` 仅作目标页面地图参考，历史原型已作废。

## 3. 快速开始（开发/构建）

```bash
export PATH="$HOME/.cargo/bin:$PATH"

# 1) 根 workspace：核心与集成测试
cargo test --workspace

# 2) 新基线 Slint 桌面开发壳（独立 workspace）
cd apps/reader-slice
cargo build
cargo run
```

- `apps/reader-slice` 是开发/验证壳；可通过 `XINGYUE_SLICE_DATA_DIR` 指定本地数据目录（仅开发用）。
- 旧 Android 构建脚本位于 `apps/android/scripts/`，属于旧分支，不是新基线入口。
- 本机需要 Rust 工具链与 Slint 构建依赖；具体发布流程见 [`XY-RUNBOOK-001 v0.2`](docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.2.md)（旧流程参考）。

## 4. 仓库结构

```
├── 00-项目文档总索引.md          # 唯一入口（v4.52）
├── apps/
│   ├── reader-slice/            # 新基线 Slint 开发壳（独立 workspace）
│   └── android/                 # 旧 Android 分支（历史保留，不属新基线）
├── crates/
│   ├── xy-reader-core/          # 领域模型、端口、UseCase、错误
│   ├── xy-reader-data/          # Repository、数据源端口、缓存/导入适配
│   ├── xy-reader-platform/      # SQLite、文件 Blob、排版、时钟及平台适配
│   ├── xy-reader-feature/       # 页面状态机（只依赖 Core）
│   ├── xy-reader-host/          # 组装、注入、版本/时钟
│   └── xy-*/                    # 旧核心 crate（历史保留/迁移来源）
├── docs/
│   ├── plan/ guide/ design/ spec/ engineering/ compat/ adr/ test/ runbook/
│   └── archive/                 # 被替代文档（只读）
├── assets/                      # 图标、设计看板、字体与规则样例
├── spikes/                      # Phase 0 原型与探针
├── tools/                       # 兼容扫描/corpus 等工具链
└── corpus/                      # 本地语料与快照（gitignored）
```

## 5. 许可与合规

- 项目许可：**GPL-3.0-or-later**（见 [`LICENSE`](LICENSE)）。
- 第三方组件与参考项目：见 [`NOTICE`](NOTICE)。
- 不内置书源/书籍内容；用户导入的书源与访问内容由用户自行负责。
