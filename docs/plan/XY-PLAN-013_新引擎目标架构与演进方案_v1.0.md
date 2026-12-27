# XY-PLAN-013：星阅新引擎目标架构与演进方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-PLAN-013 v1.0（2026-12-25 **补充 4：按 `XY-ADR-0015` 将 M5 前置到 1.0 内**，1.0 目标改为完整 M0–M5，新增 E6-M5 与 G0-A/G0-B 双门；替代补充 2 中“M5 后置/1.0 只做 M0–M4 子集”的时点口径） |
| 日期 | 2026-12-25 |
| 状态 | **已立项（2026-12-25，`XY-ADR-0012`）· 设计冻结 · 按 `XY-PLAN-014 v1.0（补充 2）` 实施**；2026-12-27 M5-6 补记：`apps/reader-desktop`（M5-6 由旧切片壳改名）+ `apps/xy-doctor` 已落位，`engine_gate` v1.6（11 crate + 2 壳，members=15，0/0），M5-2～M5-6 已完成，M5-7/G0-B 待开始；M5-5 补记：`task/m5-5-417d314`（`f98d456`，`XY-IMPL-056`，`remote-m5-5.md`）已完成旧引擎与 Legacy 退场（11 个旧 crate 与 `EngineBackend::Legacy` 删除、members=14、`engine_gate` v1.5 旧边 0、`pre-e6-m5` 回退演练通过、根 396 passed / 切片 24 passed 2 ignored、UI/schema 零改动；归档 tag `archive-e6-m5-5-old-engine`→`417d314` 已推送）；M5-6/M5-7/E6 与 G0-B 未开始。历史状态：E0–E5、M5-0～M5-4 已完成（M5-4 实现 `b8b163a`，切片全量补跑 `7fd2c3c`；`G0-A Go`），待用户确认进入 M5-5；**1.0 交付完整 M0–M5（11 个 `xy-reader-*` crate + `apps/reader-desktop` + `apps/xy-doctor`，取消运行时 `Legacy` 回退）**；§9 Spike 的 S-1/S-2/S-3/S-4/S-5a/S-7 子集已完成并回填，S-5b/S-6 后置 1.0 后；不占 VS 编号 |
| 性质 | 目标架构建议稿。按用户明确指示"暂时不要管原来的约束"，在放开现行五 crate、`XY-ARCH-007`、`XY-ENG-002` 约束后重新设计的引擎目标蓝图，作为后续正式立项与规范修订的依据 |
| 记录依据 | 用户 2026-12-25 指示"就按这个记入文档"；此前四轮架构审查 + 一轮同类项目对比检查的收敛结论；参考项目源码核对（`legado-with-MD3`、`legado-rust-engine 0.1.0`、`TRNovel`、`LNReader`、`AnyReader`、`Reader-Rust`、`So Novel`） |
| 事实口径 | 兼容语料 `corpus/private/unique.json`（4458 条去重书源）与 `docs/compat/corpus/20261222-200/scan.json`，2026-12-25 复核；语料统计为静态初筛，最终以 S2 执行结果为准（`scan.md` 口径声明） |
| 与现行计划关系 | 不改变 `XY-PLAN-008`（已收口）、`XY-PLAN-010/011/012` 与 `XY-IMPL-031/032` 的现状（`XY-PLAN-009` 已增补 1/2，衔接 1.0 切片、M5 前置与 G0-A/G0-B）；1.0 按 `XY-PLAN-014（补充 2）` 执行完整 M0–M5：E0–E5 = M0–M4 子集已完成，E6-M5 = M5 前置（M5-0～M5-7），E6 为 M5 后的最终发布门；G0-A Go 后才删除旧四件/`source_bridge` 并做破坏性 M5，G0-A No-Go 停止 M5 回 `XY-ADR-0012` 原路径；整条路线已按 §12 完成文档/ADR/索引同步，`XY-PLAN-011` 归档，禁止两套并行实施 |
| 阅读顺序 | §1 摘要 → §4 目标架构 → §9 Spike → §10 迁移方案（每步含核查项）→ §11 启动条件 → §12 影响文档；§3 是数据依据，§8 是对外对比 |

---

## 1. 摘要

1. **定位**：星阅新引擎是"**兼容 Legado 书源的高性能 Rust 原生阅读引擎**"，一套内核覆盖 Windows / Android，不跟 `legado-with-MD3` 拼功能广度，1.0 只把"文本小说 + Legado 书源 + Windows/Android"主链路做深做快。
2. **结构**：把引擎拆为 11 个 `xy-reader-*` crate（模型与端口、规则、JS、网络、源运行时、存储、文本、本地书、渲染、平台、应用壳）+ 3 个 `apps/`；依赖单向向下，跨能力 trait 端口集中在 `xy-reader-model::ports`，由壳层装配实现。
3. **性能主线**：规则导入即编译为带 Span 的 IR 并按源缓存；DOM 每个"纯规则阶段"只解析一次；CPU（解析/抽取）/ I/O（tokio）/ JS（专用 OS 线程）三池分离；流式结果合批写库与合批刷 UI。
4. **数据依据（4458 源）**：需要 JS 非 WebView 的源 **1892 个（42.44%）**；`enabledCookieJar=true` **1071 个（24.0%）**；需要 WebView 仅 **7 个（0.16%）**；`jsLib` 非空仅 1 个、`concurrentRate` 非空 0 个。据此决定：JS 线程 4–6、默认每 job 新 Context、CookieJar 优先、`jsLib`/限流缓存不做复杂化、WebView 只作低频兜底。
5. **节奏**：设计已冻结（Blocker 0）；先跑 §9 的 Spike，再按 §10 五步迁移，每步必须逐项通过核查方可进入下一步，且每替换一个旧 crate 即从 workspace members 移出对应旧 crate。

### 1.1 已锁定决策（本文生效前提）

| 编号 | 决策 | 说明 |
|---|---|---|
| D1 | 新引擎统一使用 **`xy-reader-*` 命名空间** | 避免与旧引擎 `xy-*` crate（同在 workspace）重名；新旧映射见 §10.1 |
| D2 | **XPath 先沿用现有简化子集** | 不直接上 `sxd_xpath` 处理原始 HTML（`sxd_document::parser::parse` 是严格 XML 解析器，不能保证吃任意 HTML），也不默认引入 libxml2；完整 XPath 由 Spike S-4 结论决定 |
| D3 | **JS 默认每 job 新 Context** | 依据：`jsLib` 非空仅 1 源，无跨任务重初始化收益；保留"每执行线程持久 Context + IIFE + 清理新增 globalThis 键 + 重置 host 状态"作为 Spike S-2 的备选，仅当实测 Context 创建成本显著且隔离测试通过才可切换，且必须保留开关 |
| D4 | **设计冻结，后续只由实测改方案** | 不再做纯推演式新一轮审查；只有 Spike 实测结果、真实回归失败或用户新要求才可以改本文；每次改动走版本号 + 变更记录 |

---

## 2. 目标、非目标与定位

### 2.1 目标（可验证）

| 编号 | 目标 | 验证方式 |
|---|---|---|
| G1 | 规则兼容：现有 `XY-COMPAT-001` C1/C2 范围内 Legado 方言行为不退化 | §10 M1 差分回归 + 用例集；`XY-COMPAT-001` 语料 |
| G2 | 性能：同等条件下优于现状与参考实现（具体数值等基准建立后填，不预设） | §6 指标表 + §9 S-7 |
| G3 | JS 执行：42% 需要 JS 的源不因单线程/阻塞网络成为瓶颈，且可取消、可限时、可限内存 | S-2、S-7；M2 核查项 |
| G4 | 网络：按源 CookieJar 默认生效（`enabledCookieJar`），支持挑战三分类与平台化回退 | M3 核查项 |
| G5 | 结构：依赖单向、无环、平台判断只在平台层；每个旧 crate 有清晰替代与退出时点 | M5 核查项 + 依赖门禁脚本 |
| G6 | 工程化：规则错误可定位（Span/Trace）、失败归一化、源健康不从取消/离线误判 | M1/M4 核查项 |

### 2.2 非目标（1.0 不做）

- 不追求 `legado-with-MD3` 的功能广度：RSS/TTS/翻译/漫画/AI/朗读/书源登录凭证管理/云同步/插件市场不在本文范围（见 `XY-PLAN-012` 候选清单）；
- 不上完整登录态与验证码体系（P-01 后再评估）；clearance Cookie 只存内存，不落盘；
- 不做旧 `apps/android` 改造（旧分支仅历史保留）；
- 不持久化编译 IR（见 §5.1.5）；
- 不默认启用 TLS 指纹档（`wreq` 仅桌面可选 feature）与外部 solver。

### 2.3 定位取舍

- 相比 `legado-with-MD3`：放弃功能广度与 Android-only 的成熟 WebView/Cronet 体验，换 Rust 原生跨平台、规则编译与并发架构；
- 相比 `legado-rust-engine`：同样走"规则编译 + 异步网络 + rquickjs"，但补齐源级编译缓存与版本键、JS 多线程、挑战通道、调度器与 Android 路线；
- 相比 `TRNovel`：不改为结构化新格式，保留 Legado 方言兼容与 Rhino 扩展；借鉴其 `Fetcher` 端口与 `doctor` 思路；
- 相比 `LNReader`：不做 TS 插件体系，只借其"移动端可见验证 + Cookie 回注"和限流/预算经验。

---

## 3. 事实依据（2026-12-25 复核）

### 3.1 语料统计（`corpus/private/unique.json`，n = 4458；strip 判空口径）

| 指标 | 数值 | 占比 | 口径 / 来源 |
|---|---|---|---|
| 去重书源总数 | 4458 | 100% | `fetch-stats.json`：raw 7568 → invalid 1 → 去重 3109 → unique 4458 |
| 需要 JS 非 WebView（C2） | 1892 | 42.44% | `scan.json` `by_level` |
| 需要 WebView（C3） | 7 | 0.16% | `scan.json` `by_level` |
| `with_js` | 1899 | 42.6% | `scan.json` `totals` |
| 规则字段使用 `@js:` 或 `<js>` | 1875 | 42.1% | 对 ruleSearch/Explore/BookInfo/Toc/Content/Review、searchUrl、exploreUrl、loginCheckJs、coverDecodeJs 扫描 |
| `enabledCookieJar=true` | 1071 | 24.0% | 顶层字段（字段存在 4451） |
| `header` 非空 | 807 | 18.1% | strip 口径；字段存在 1406，truthy 809（差 2 个纯空白串） |
| `exploreUrl` 非空 | 2288 | 51.3% | strip 口径；字段存在 2858 |
| `loginUrl` 非空 | 464 | 10.4% | strip 口径；字段存在 2588；含少量占位垃圾值，登录需求会被高估 |
| `jsLib` 非空 | 1 | 0.02% | 字段存在 3；唯一非空为 1150 字符 |
| `concurrentRate` 非空 | 0 | 0% | 字段存在 151，取值全为空串 |
| `@js:` 后 200 字符内出现 `##` 或 `\|\|` | 333 | 7.5% | 说明规则分隔符与 JS 语法混写是高频边界 |
| Rhino 扩展语法源 | 43 | 0.96% | `scan.json` `rhino_ext`：`Packages` 512 处、`importClass` 7 处 |
| JS 体积 > 50KB 源 | 8 | 0.18% | `scan.json` `warning_counts.js_bytes_gt_50k` |
| `java.ajax` 调用 | 401 源 / 792 处 | 9.0% / — | `scan.md` TOP API 表 |
| `java.put` / `java.get` | 230 / 200 源 | 5.2% / 4.5% | `scan.md` TOP API 表 |

**统计口径更正（固化）**：此前口述的"`header` 非空 1406"实为字段出现数，正确非空为 **807**；"`@js:` 整段 JSON 25.7%"口径错误，规则字段口径为 **42.1%**（与 `scan.json` C2 42.44% 一致）。本文以 3.1 表为准。

### 3.2 代码与依赖事实

| 事实 | 值 | 来源 |
|---|---|---|
| workspace members | 18 个（含 2 个 spike：`spikes/s3-render`、`spikes/s4-local-books`） | 根 `Cargo.toml`（此前口述 17 有误，本文更正） |
| 旧引擎 10 crate 代码量 | 21200 行：`xy-js` 9122、`xy-source` 3251、`xy-rule` 2238、`xy-text` 1527、`xy-storage` 1322、`xy-net` 841、`xy-domain` 832、`xy-cli` 737、`xy-local` 712、`xy-render` 618 | 各 crate `src/**/*.rs` 行数统计 |
| 新基线现状（设计时基线，2026-12-25；当前 11 crate 状态见总索引与 `XY-IMPL-055`） | 设计时为五 crate `xy-reader-core/data/platform/feature/host` + `apps/reader-slice`；测试数与 `app.slint` 行数以 `00-项目文档总索引` 快照为准，本文不固化 | 根 `Cargo.toml`、索引 |
| UI 在线异步化 | App Shell `AsyncTasks`：4 固定工作线程、作业/结果队列各 256、16ms `Timer` 批量取结果、`RequestGenerations` **9 个**请求代次槽丢弃过期结果（`reader_load` 为第 9 槽）；已覆盖两增量：`XY-IMPL-031`（搜索/详情/目录/词典/订阅/首页/换源）+ `XY-IMPL-032`（Reader 打开/指定章打开/上下章/目录与书签跳转/当前章重试/换源后打开）；未做连接级取消与主线程耗时/并发压测 | `XY-IMPL-031`、`XY-IMPL-032` |
| 现行依赖 | `rquickjs 0.9`（`features=["bindgen"]`）、`reqwest 0.12`（`default-features=false`，`blocking/rustls-tls/gzip/cookies`）、`rusqlite 0.32`（`bundled`）、`scraper 0.24` | `crates/xy-js`、`xy-net`、`xy-reader-platform`、`xy-rule` 的 `Cargo.toml` |
| `legado-js` | 单 `JsEngine` 只 `Worker::spawn` 1 个 Worker 线程；同线程 1 Runtime；按 `jsLib` 缓存最多 3 个 Context；默认内存上限 256MB、栈 1MB、超时 30s；rquickjs 0.13 | `/tmp/ref3/legado-js-0.1.0/src/{lib,worker}.rs`（参考克隆，非本仓库） |
| `legado-rule` | `compile()` 按规则字符串缓存 `Arc<CompiledRule>`（无容量上限、无版本键）；依赖 libxml2 | `/tmp/ref3/legado-rule-0.1.0/src/engine.rs` |
| `TRNovel/parse-book-source` | 单 crate 10083 行；`fancy_regex`；`boa_engine`（js feature）；`chromiumoxide`（browser feature）；注释明确 wreq/FlareSolverr 可作 `Fetcher` 适配器 | `/tmp/ref3/trnovel/crates/parse-book-source` |
| `wreq` | crates.io：稳定线 0.16.5（2026-11-25 发布，Apache-2.0，MSRV 1.98，依赖 `btls`/`btls-sys` BoringSSL 派生）；最新 6.0.0-rc.31（MSRV 1.85，预发布）；feature 含 `http2` 之外的 `brotli/gzip/deflate/zstd/cookies/hickory-dns/tokio-rt/compio-rt` 等 | crates.io API（2026-12-25 查询） |
| `rquest` | 已废：crates.io 最大版本 0.0.0 占位，不得使用 | crates.io API |

---

## 4. 目标架构

### 4.1 分层原则

1. **单向向下**：apps → app → ports（model）← 实现（source/store/platform）；规则、JS、网络互相不依赖，由 `xy-reader-source` 装配。
2. **端口集中**：所有跨能力 trait 放 `xy-reader-model::ports`，方法用 `BoxFuture` 保持对象安全，不引入 `async_trait` 依赖。
3. **平台下沉**：`cfg(target_os)` 与 WebView/文件/通知/生命周期判断只出现在 `xy-reader-platform`（含 `browser/`）；其余 crate 零平台判断。
4. **重活离异步线程**：tokio 只做网络与调度；DOM 解析/规则抽取进 CPU 专用池；JS 进 JS 专用 OS 线程（rquickjs `Runtime` 是 `!Send`，每线程独占 1 个）。
5. **替换即删旧**：每完成一个新 crate 并对旧 crate 验收通过，立即把对应旧 crate 从 workspace members 移出（归档到 git tag），不允许两套引擎长期并存。**1.0 内时点（补充 4，`XY-ADR-0015`）**：E1–E5 已完成在线主链路四能力 crate；按 `XY-PLAN-014（补充 2）`，旧 `xy-rule/js/net/source` 与 `source_bridge` 为词典/订阅迁移与回退保护保留到 **E6-M5-5（G0-A Go 之后）**集中删除（`xy-reader-core/feature/host` 在 M5-2 后归档，`data` 在 M5-3 后归档，`text/local/render` 在 M5-4 后归档）；M5-5 后不再有双引擎与运行时 `Legacy`，回退按 `pre-e6-m5` tag/上一发布版本。G0-A No-Go 则停止 M5 回 `XY-ADR-0012` 原路径。

### 4.2 crate 清单

| crate | 来源 | 职责 | 允许依赖 | 禁止 |
|---|---|---|---|---|
| `xy-reader-model` | 由 `xy-reader-core` 拆出（模型+端口部分） | 纯模型、错误、全部 ports trait | 无内部依赖，零 I/O | 不依赖任何实现/平台/网络/存储 |
| `xy-reader-rule` | **新写**（以旧 `xy-rule` 行为为基线） | `ir/`：切分、AST、编译、校验、pretty、缓存键；`exec/`：DOM、选择器 AST（Jsoup 伪类 lowering）、XPath 子集、JSONPath、正则三档、模板、替换、trace、快路径 | `xy-reader-model` | 不直接依赖 `xy-reader-js`（用 `JsEvaluator` 端口）、不依赖网络/存储/平台 |
| `xy-reader-js` | **迁移**旧 `xy-js` 9.1k 行宿主 + 新线程模型 | JS 专用线程池、每线程 1 Runtime、每 job 新 Context（D3）、Legado 宿主 API（`java/javax/packages/jsoup/crypto/ttf`）、`java.ajax` 同步桥接、共享 `CookieStore` | `xy-reader-model`、`xy-reader-net`（仅请求/超时/取消类型，通过端口优先） | 不直接依赖 rule/source/store/platform |
| `xy-reader-net` | **新写**（替代旧 `xy-net`） | 异步 HTTP（reqwest+rustls，feature 开 `http2`/`brotli`）、连接池、CookieJar、编码、限流、挑战三分类、重试、可选 DNS | `xy-reader-model` | 不依赖 JS/rule/source/平台 |
| `xy-reader-source` | **新写**（替代旧 `xy-source`） | `CompiledSource` 缓存、五段 pipeline、调度器、CPU 池、健康度、失败归一化、结果合批 | `xy-reader-model`、`xy-reader-rule`、`xy-reader-js`、`xy-reader-net` | 不直接依赖 `xy-reader-store`（走 `SourceCache` 端口）、不依赖平台/UI |
| `xy-reader-store` | **迁移** `xy-reader-data` + `xy-reader-platform/database` + 备份编解码 | SQLite WAL、单写线程、读池、prepared 缓存、合批事务、内容寻址 Blob、迁移、备份、诊断查询 | `xy-reader-model` | 不依赖 JS/rule/source/平台（文件选择由平台层做） |
| `xy-reader-text` | **迁移** `xy-text` | 文本工具/编码 | `xy-reader-model` | — |
| `xy-reader-local` | **迁移** `xy-local` | 本地书（EPUB/TXT） | `xy-reader-model`、`xy-reader-text` | — |
| `xy-reader-render` | **迁移** `xy-render` | 排版分页渲染 | `xy-reader-model`、`xy-reader-text` | 不依赖平台/UI |
| `xy-reader-platform` | `xy-reader-platform` 改造 | 系统能力、DB 文件路径选择、生命周期（驱动 `AppScope`）、`browser/`（Windows WebView2 / Android WebView / 外部 solver 适配） | `xy-reader-model`、`xy-reader-net`、`xy-reader-store` | 不实现业务规则；删除 `source_bridge/` |
| `xy-reader-app` | 合并 `xy-reader-feature` + `xy-reader-host` | 用例、路由/编排、状态机（无 I/O、可单测） | `xy-reader-model` | 不依赖 platform/store/source 的具体实现、不依赖 Slint |
| `apps/reader-desktop`、`apps/reader-android`、`apps/xy-doctor` | 新壳 / 重命名 | Shell 与 Binder、平台入口、诊断 CLI（避免与旧 `crates/xy-cli` 二进制重名） | 全部 | — |

### 4.3 依赖方向与端口

```text
apps/* ──► xy-reader-app ──► xy-reader-model::ports ◄── 实现方: xy-reader-source / xy-reader-store / xy-reader-platform
xy-reader-source ──► xy-reader-rule ──► xy-reader-model
xy-reader-source ──► xy-reader-js   ──► xy-reader-model
xy-reader-source ──► xy-reader-net  ──► xy-reader-model
xy-reader-store  ──► xy-reader-model
xy-reader-platform ──► xy-reader-model + xy-reader-net（Fetcher 实现）
```

| 端口（定义在 `xy-reader-model::ports`） | 实现方 | 消费方 | 用途 |
|---|---|---|---|
| `JsEvaluator` | `xy-reader-js` | `xy-reader-rule` | 规则执行中调用 `@js:` |
| `RuleBridge` | `xy-reader-rule`（由 source 注入） | `xy-reader-js` | JS 宿主中 `java.*` 回调 AnalyzeRule 语义（getString/getElements/setContent/refreshTocUrl 等） |
| `HttpFetcher` / `CookieStore` | `xy-reader-net`、`xy-reader-platform::browser` | `xy-reader-source`、`xy-reader-js` | 统一请求入口（含挑战分类、Cookie 共享） |
| `SourceCache` | `xy-reader-store` | `xy-reader-source` | 原始响应缓存与章节缓存（raw cache 不被净化改写） |
| `SourceRepository` 等仓储 | `xy-reader-store` | `xy-reader-app` | 书源/书架/规则等持久化 |
| 平台能力端口（文件、通知、生命周期、主题） | `xy-reader-platform` | `xy-reader-app`、壳层 | 平台能力与降级 |

### 4.4 目录结构（每 crate 目标布局）

```text
crates/xy-reader-model/src/{book.rs, chapter.rs, source.rs, rule.rs, failure.rs, id.rs, ports/}
crates/xy-reader-rule/src/
  ir/{lexer.rs, split.rs, ast.rs, compile.rs, validate.rs, pretty.rs, cache_key.rs}
  exec/{dom.rs, css.rs, xpath.rs, json.rs, regex.rs, template.rs, replace.rs, step.rs, trace.rs, fastpath.rs}
crates/xy-reader-js/src/{runtime.rs, pool.rs, bridge.rs, host/{java.rs, javax.rs, packages.rs, jsoup.rs, crypto.rs, ttf.rs}, compat.rs}
crates/xy-reader-net/src/{client.rs, tls.rs, dns.rs, encode.rs, cookies.rs, ratelimit.rs, challenge.rs, retry.rs}
crates/xy-reader-source/src/{compiled.rs, pipeline/{search.rs, explore.rs, detail.rs, toc.rs, content.rs}, scheduler.rs, cpu_pool.rs, health.rs, failure.rs}
crates/xy-reader-store/src/{db/{pool.rs, writer.rs, migrations/, statements.rs}, repo/, blob/, backup/, diagnostics.rs}
crates/xy-reader-platform/src/{system/, browser/{windows_webview2.rs, android_webview.rs, external_solver.rs}, lifecycle.rs}
crates/xy-reader-app/src/{search/, explore/, library/, reader/, source/, dictionary/, subscription/, settings/, backup/, diagnostics/}
apps/{reader-desktop/, reader-android/, xy-doctor/}
```

### 4.5 工程硬规则

1. 一个文件一个主要变化原因；新文件 ≤ 400 行；禁止 `utils.rs / helpers.rs / common.rs / misc.rs`；`mod.rs` / `lib.rs` 只声明与重导出。
2. 平台判断只在 `xy-reader-platform`（含 `browser/`）。
3. 禁止 tokio worker 内阻塞；禁止持有并发许可跨"等待 JS / 子任务"（见 §5.5）。
4. 端口 trait 用 `BoxFuture`；新增依赖走 `XY-ENG-002` allowlist（实施时同步）。
5. 任何旧 crate 不允许被新 crate 依赖（只允许 `xy-reader-platform` 在过渡期通过最小桥接适配，且随 M5 删除）；每完成一个替代 crate 即从 workspace members 移出对应旧 crate。
6. 与 UI 的交互只经 `xy-reader-app` 的"准备/执行/应用"边界，禁止把 `slint::Weak`、`Window`、`Rc<RefCell<_>>` 送入工作线程（沿用 `XY-IMPL-031` 约束）。

---

## 5. 核心机制

### 5.1 规则编译与执行

1. **切分（IR 前置）**：连接符 `||`、`&&`、`%%`、替换分隔 `##`、`<js>` 代码块、`{{}}` 模板与 `@js:` 尾部的切分必须是**感知引号、括号、注释与 JS 代码块**的词法器，禁止裸 `split`。依据：333 源（7.5%）在 `@js:` 后 200 字符内出现 `##` 或 `||`。**`@@` 是 `{{}}` 模板内的默认规则标志头，不是顶层分隔符/连接符；`%%` 是交替取值，不得 lowering 为 `Alt` 或 `Concat`。**
2. **AST 与校验**：节点包括 `Css`、`CssWithContains`、`Index`、`XPathSubset`、`Regex`、`JsonPath`、`Js`、`Template`、`Replace`、`Interleave` 等；导入/启用时编译并做静态校验，失败给出字段、规则片段与 Span；**不支持的特性在编译期诊断**，运行期不静默失败。校验覆盖 `@js:` 仅尾部、`<js>` 任意位置、连接符仅同种规则且不含 JS/正则、`{{}}` 的 URL/普通字段上下文差异、`@put/@get` 仅非 JS 且 JS 用 `java.put/get`。
3. **正则三档**：线性安全子集 → `regex`；lookaround / 反向引用等 → `fancy_regex` 且带步数/时间预算；完全不支持 → 编译期诊断（禁止静默按字面量）。MD3 文档按 Java 风格正则描述，1.0 以 `XY-SPEC-005 §4.1` 特性对照表为准，文档出现不等于已支持。
4. **Jsoup 伪类与 XPath**：保留现有 `xy-rule/src/html_dom.rs` 已实现的 Jsoup 伪类（`:contains` 文本匹配、索引 `:eq` 等）与简化 XPath 子集（`//tag[@attr="v"]`、`/child`、`[tag]`、`[-1]`、`following-sibling::tag` 等）的行为；标准 `scraper/selectors` 选择器只作纯 CSS 快路径，不能替代伪类 lowering 层。MD3 文档描述完整 XPath 1.0（13 轴、函数、多路径）；1.0 只承诺 S-4 结论确定的范围，未支持轴/函数编译期诊断，S-4 必须在 E2 退出前回填 `XY-SPEC-005 §3.4`。
5. **缓存**：进程内两级 LRU——`规则字符串 → Arc<CompiledRule>`（有容量上限，避免 `legado-rule` 无限增长）、`源 → Arc<CompiledSource>`，键 = `(IR_FORMAT_VERSION, compiler_version, source_hash)`。1.0 **不持久化** IR；确需持久化时再评估。
6. **Trace/Span**：默认关闭，按需要打开；环形缓冲区限长，记录步骤序号、输入摘要、输出摘要、耗时（不落正文与敏感头）。
7. **MD3 文档对照口径**：`Legado-with-MD3` 开发文档用于核对规则语义与发现缺口，不自动扩大 1.0 范围；1.0 仍执行 `XY-COMPAT-001 v0.5（补充 1）` C2 非 WebView 边界与旧 `xy-js` 行为。完整 Rhino Java 互操作、WebView/`sourceRegex`/`webJs`、登录 UI、TTS/字典/TXT、首页模块/关联书籍、字体/图片解密、`themeAware`、`bookInfoInit` 等不因文档存在而进入 1.0；差异按 `XY-SPEC-005 §4.1` 四分类逐条归因，不静默忽略或暗改 C2 契约。

### 5.2 DOM 与内存

- 每个"纯选择器阶段"解析一次 DOM，共享给该阶段全部字段；JS/正则/替换产物需要二次解析时重新解析并限制次数（每阶段上限 1 次，防规则死循环重解析）。
- CSS 选择器预编译；列表项提取先定位列表子树再在子树内查询，避免全文档重复扫描。
- 单任务 HTML 大小上限（超限走流式/正则快路径或返回可读错误）；CPU 池并发上限；Android 低内存设备单独降档。

### 5.3 JS 运行时

| 项 | 规则 |
|---|---|
| 线程模型 | 4–6 个 `xy-js` 专用 OS 线程（默认 4，与并发源数对齐），每线程独占 1 个 `rquickjs::Runtime`；任务经 mpsc 投递（`Runtime`/`Context` 是 `!Send`） |
| Context 策略 | 默认每 job 新建 Context；`jsLib` 若存在只在该 job 内执行一次（D3；数据：非空 `jsLib` 仅 1 源） |
| 资源上限 | 每 Runtime 堆上限 64MB、超时 3s；超时/超内存/崩溃式错误 → **丢弃该线程的 Runtime 并重建**，不复用脏状态 |
| rquickjs 版本 | 0.9 → 0.13 由 Spike S-1 验证（API/feature 差异）；未升级前不得假设 0.13 行为 |
| `java.ajax` | 同步语义由 JS 线程的 current-thread tokio runtime `block_on` 执行（可 `select` 取消）；超时 = `min(剩余 JS 预算, 单请求超时)`；请求计入每源/每 host 请求限流；**不触发交互式 WebView 验证**，遇挑战返回 `Challenge` 分类错误 |
| Cookie 共享 | 自建 `CookieStore`，异步客户端、JS 宿主客户端、WebView 回注共用同一 Store；clearance 只存内存（P-01 前不落盘） |
| `put/get` 变量 | 存 host 侧 job 作用域，不放 `globalThis`；每个 job 开始/结束清空 |
| 宿主 API | `java/javax/Packages/jsoup/crypto/ttf` 保持现有 9.1k 行实现与语义；`Packages`/`importClass` 必备（43 源使用，512 处） |

### 5.4 网络与挑战

- 基础栈：`reqwest 0.12` 异步 + `tokio` + `rustls` + `http2` + `brotli`（保留已有 `gzip`）；zstd、DoH/自建异步 DNS 为可选 feature，默认不启用；每 host 连接池；自建 `CookieStore` 与 `enabledCookieJar` 开关联动（按源启用）。
- 限流：解析 `concurrentRate` 两种格式（`N/ms` 与纯毫秒；修复现行 `int_field` 只解析整数、把 `"3/1000"` 静默丢的问题），但语料中无生效值，定位为兼容性功能；全局并发靠调度器每源/每 host 请求上限。
- 挑战三分类：`ChallengeKind = HttpStatus(403/429/503) | HtmlMarker | TlsHandshakeReset`；`Challenge` 不自动重试，`RateLimited` 可退避重试。
- 通道分级：L0 默认 HTTP（rustls）→ L1 TLS 指纹档（`wreq`，**仅桌面可选 feature**；稳定线 0.16.5，MSRV 1.98，`btls`/`btls-sys` 需 cmake/ninja，Android 不启用；6.0.0-rc 不进主线）→ L2 平台浏览器回注 Cookie（Windows：STA 线程隐藏 WebView2；Android：前台验证页 + 回注，**不做隐藏 WebView 假设**）→ 外部 solver 适配（仅桌面/服务端可选）。
- 自定义 `CookieStore` 同时服务两套 HTTP 客户端与 WebView 回注，确保 clearance 对后续请求与 `java.ajax` 生效。

### 5.5 调度、并发与取消

- **作业并发 ≠ 请求限流**：调度器控制每源作业数、每 host 请求数；令牌/信号量只包住单次 HTTP 请求，**绝不跨"等待 JS 或子任务"持有**（否则 pipeline 持有源许可等待 JS、JS 内 `java.ajax` 再申请同一许可会自锁；限额=1 时必死锁）。
- **三池分工**：tokio 做 I/O 与调度；CPU 池（固定线程/`rayon`，并发按核数，Android 降档）做解析与抽取；JS 线程池做脚本。1.0 接受"规则链同步等 JS"（A 方案），但 CPU 池线程数 ≥ JS 线程数且需实测；2.0 才考虑把规则执行器改为可分段恢复、跨池 async 跳转（B 方案，记入 Follow-up）。
- **优先级**：正文 > 搜索 > 预热；排序与调度使用现有模型字段 `manual_order`、`weight`、`respond_time_ms`，不另造权重体系。
- **取消作用域**：根 `AppScope`（`CancellationToken`）挂平台生命周期（Android 退后台/销毁、Windows 关窗），所有 source/js/http/store 任务从它派生；UI 回调前检查作用域与请求代次（衔接 `XY-IMPL-031/032` 的 9 个代次槽，`reader_load` 为第 9 槽）。
- **流式结果合批**：搜索 20 源并发结果按 100–200ms 时间窗或按源完成事件合批：SQLite 单写线程一次事务、UI 一次批量模型更新，禁止逐条写库/逐条刷新。
- **健康度口径**：只统计非用户取消、非 `AppScope` 取消的 `Network`（非离线）/`Timeout`/`Rule`/`Parse`/`Script` 失败；`Cancelled`、离线、退后台不计入，避免把好源误罚到禁用。
- **`SourceErrorKind` 扩展**：新增 `Challenge`、`RateLimited`，须同步 `user_message()`、UI 文案与穷举 `match`（实施时按 §12 更新 `XY-SPEC-003`/`XY-ARCH-010`）。

### 5.6 存储

- SQLite WAL + 单写线程 + 读池（2–4 连接）+ prepared statement 缓存 + 合批事务；写线程不阻塞 UI；读也在后台线程。
- 从 `xy-reader-platform/database` 与 `xy-reader-data` 收拢 DB 连接/迁移/mappers/stores 到 `xy-reader-store`；`backup` 的编解码与数据访问归 store，platform 只负责"选目录/文件读写"；`diagnostics` 快照查询走 store 端口，不直连 DB。
- 原始缓存（raw cache）与净化后正文分离，raw cache 不被净化改写。
- Blob 内容寻址：先做章节/正文缓存，哈希开销在 S-7 基准中确认；无收益可降级为普通键值缓存（Follow-up）。

### 5.7 UI 桥（衔接现有实现）

- 现有 `XY-IMPL-031`/`XY-IMPL-032` 的 `AsyncTasks`（4 工作线程、作业/结果队列各 256、16ms 轮询、9 个请求代次槽）作为壳层桥保留；引擎调度器不直接触碰 Slint 对象；`xy-reader-app` 提供 `prepare_* / apply_*_result`（Reader 为 `begin_* / finish_*`）边界与过期结果丢弃语义。
- 若后续把后台池换成 tokio，只替换池实现，不改"代次 + UI 队列 + 合并刷新"契约。

### 5.8 失败与可观测

- 归一化沿用现有 `SourceFailure` 结构（`kind/stage/field/rule/source_key/request/message/retryable/timed_out/response_snippet`，`truncate_snippet`、`user_message()` 不暴露 snippet/规则/请求）；新增 `Challenge`/`RateLimited` 后同步更新。
- Trace 默认关、按需开、环形缓冲限长；诊断报告不含正文与 Token；`apps/xy-doctor` 提供规则试跑/书源体检（输出只显示摘要，不含敏感内容）。

---

## 6. 性能设计与指标（先把基准建起来，再谈数字）

| 指标 | 口径 | 现状 / 目标 | 测量方法 |
|---|---|---|---|
| 规则编译复用 | `CompiledRule` / `CompiledSource` 缓存命中率、重编译次数 | E2 实测（合成规则）：`rule_compile/new/uncached_rule` **7.120 µs**、`cache_hit` **116 ns**；`RuleCache` LRU/版本键单测通过 | 单测计数 + `criterion`（`tools/engine-bench`） |
| 单页解析+抽取 | 1MB 真实 HTML，P50/P95 | E2 合成基准（非 1MB 真实页）：`static/content_extract_120_paras` **93.32 µs**（旧 219.15 µs，2.35×）、`static/content_replace_chain` 92.95 µs、`static/css_field_list_200` 819.85 µs（旧 12755.57 µs，15.56×）、`template/basic` 377 ns；7 项 eval 均不劣于旧引擎；证据 `docs/test/evidence/engine-slice/e2/engine_bench_compare_20261225.{md,json}` | `criterion` 夹具页；1MB 真实页基准留在 E5/S-7 |
| JS 单次调用开销 | 简单 `@js:` 规则 µs/次 | E3 实测（每 job 新 Context+prelude，含 2KB 字符串/正则与 `java.md5Encode` 的典型 job，非空调用）：1 worker avg **2.13 ms**/p50 2.02 ms（469 ops/s）、4 worker **861.8 ops/s**（avg 4.52 ms、p95 8.31 ms）、6 worker **873.9 ops/s**（avg 6.73 ms、p95 11.94 ms）；ajax 本地回环 4 worker **1012.4 ops/s**（p95 6.34 ms）、6 worker **1066.6 ops/s**（p95 9.43 ms）；证据 `docs/test/evidence/engine-slice/e3/`（`XY-IMPL-035`） | 微基准 + 1000 job 压测（release） |
| HTTP 回环（H2+br） | 本地回环 1000 请求（8 并发）延迟/吞吐 | E4 实测（`xy-reader-net`，`reqwest 0.12` + tokio，真实 `NetClient::fetch`；2645 B HTML→Brotli 183 B）：h2c prior-knowledge + Brotli `12117.6 ops/s`、avg 0.358 ms、p50 0.305、p95 0.523、p99 0.825 ms（max 40.44 ms 首批抖动）；HTTP/1.1 identity 基线 `15172.1 ops/s`、avg 0.500、p50 0.456、p95 0.950、p99 1.516 ms；短测仅量级证据，h2c 用于隔离 TLS 证书变量（不代表真实外网 TLS ALPN 性能）；证据 `docs/test/evidence/engine-slice/e4/s5a_http_bench_20261225.{md,json}`（`XY-IMPL-036`） | 回环压测 50 预热 + 8×125（release） |
| Context 创建开销 | `Context::full` µs/次 | S-2 实测 **91.8 µs/job**；E3 维持 D3（每 job 新 Context），Context 隔离/put-get 不泄漏测试通过；E3 压测显示 1→4 worker 吞吐 1.84×、4→6 无显著收益（每 job 初始化成本主导，非 I/O 满负载），见 `XY-IMPL-035` | 微基准（S-2）+ `xy-reader-js` 压测 |
| 20 源并发搜索 | P50/P95、成功率、取消响应 | E5 子集（`xy-reader-source`，进程内模拟网络，2 核 release）：20 源（含 1 个 `java.ajax` 源）20/20 成功、3 流式批次、P50 **53 ms**、P95 **85 ms**、max 99 ms、wall 117 ms；21 次 HTTP 与 host 门计数一致、阻塞池峰值 4；CPU 池饱和（20 源×100 书×4 字段=8000 次抽取）1 worker P50 140/P95 178/wall 185 ms、4 workers P50 122/P95 164/wall 170 ms，均 2000 条/0 失败；运行中取消（慢请求 300 ms）取消后响应 **0 ms**、批次 30 ms 返回 `Cancelled`；证据 `docs/test/evidence/engine-slice/e5/s7_source_bench_20261225.{md,json}`（`XY-IMPL-037`）；E1 无 20 源旧引擎基线，不作跨引擎数值断言 | 本地回环模拟传输（非真实外网）；真实站点/Windows/Android 与完整 S-7 留 R-2 |
| 启动到可交互 | ms | 基线待测 | 冷启动测量 |
| 内存峰值 | JS Runtime RSS、CPU 池并发时 RSS、Android 档位 | E3 近似（进程级 VmRSS，含测试程序/分配器保留，非精确分摊）：纯 JS 1/4/6 worker 每轮 1000 job 后较 before +3.3/+6.2/+8.5 MB；ajax 回环 4 worker +6.8 MB（6 worker 进程 RSS 12.4 MB，含前轮残留）；E4 HTTP 回环 h2c+br 4.36→4.98 MB、h1 identity 5.23→5.86 MB（每场景 +0.63 MB，进程级近似）；E5 20 源搜索 VmRSS 3.84→9.88 MB（+6.04 MB），CPU 饱和后 14.38 MB（进程级近似，含惰性线程/分配器保留）；Android 真机 RSS 基线待测 | 监控 + 真机；E3/E4 证据 `docs/test/evidence/engine-slice/{e3,e4}/` |
| 翻页/滚动帧时间 | ms | 基线待测 | Android profiler / 桌面 |

- **发布配置**：默认 `opt-level=3, lto="thin", codegen-units=16`；发布 `lto="fat", codegen-units=1, strip="symbols"`。**`panic=abort` 暂不开启**，直到规则/JS 隔离策略确定（若靠 `catch_unwind` 隔离，abort 会让一次 panic 杀进程）；桌面可评估 jemalloc，Android 用系统分配器。
- **观测**：`tracing`（默认精简级别）+ 可选 `puffin`/`tracy` 特性；Android systrace/perfetto；`cargo-fuzz` 覆盖规则切分/编译器与 HTML 抽取；CI 跑基准对比但先只告警不阻断（阈值等基线稳定后再定）。

---

## 7. 兼容性、安全与隐私边界

**兼容**
1. 外部保持 Legado 方言不变，内部统一 IR；`XY-COMPAT-001` 的 C0–C4 分级继续有效。
2. 保留现有 `html_dom.rs` 的 Jsoup 伪类、索引与 XPath 子集行为；`@xpath:`、`//` 入口与 `@css:` 等前缀语义不变。
3. Rhino 扩展：`Packages`、`importClass` 必须可用；`java.*` API 以 `docs/compat/api-list.json` 与 `scan.json` 的 `api_freq` 为覆盖清单（TOP：`ajax` 401 源、`put` 230、`get` 200、`getString` 162、`timeFormat` 111、`getElements` 61、`base64Decode` 47、`md5Encode` 46、`setContent` 31、`getElement` 24、`encodeURI` 20、`getStringList` 19）。
4. 未知字段（如 `ruleReview` 1625 源、`loginUrl`、`loginUi`、`enabledReview`）解析不得报错，只忽略或保留原值；已知但 1.0 不支持的字段/选项（如 `webView:true`、`webJs`、`sourceRegex`、`themeAware`、`bookInfoInit`）在被实际使用或进入支持判定时必须给 `Unsupported` 诊断，不得静默当普通字段忽略。
5. URL options 的 `retry/proxy/type` 在 E4 明确“实现或显式 `Unsupported`”，`<,{{page}}>` 简写按模板单测；1.0 不支持的 MD3 扩展（登录 UI、WebView/媒体嗅探、TTS/字典/TXT、首页模块/关联书籍、字体解析、图片解密、`purchaseAction`）不进入 `xy-reader-rule` 承诺，按 `XY-PLAN-012` 或 1.0 后评估。

**安全 / 隐私**
1. JS 运行时资源限制（64MB/3s）与丢弃重建；脚本异常→`Script` 分类，不泄露宿主堆栈给 UI（仅诊断日志脱敏）。
2. clearance Cookie/认证 Cookie 属敏感凭据：1.0 只存内存，不落盘、不进日志、不进备份与诊断；`XY-ARCH-011` 日志脱敏继续有效。
3. WebView 回注仅同源；外部 solver 明确标注会经第三方，默认关闭。
4. 诊断/备份不含正文、Cookie、Token；`user_message()` 不暴露规则、请求与响应片段。

---

## 8. 与其他项目对比

### 8.1 对比总表（2026-12-25 源码核对）

| 项目 | 规则引擎 | JS 运行时 | 网络 / 并发 | 反爬通道 | 许可 |
|---|---|---|---|---|---|
| `legado-with-MD3` | 字符串解释，Jsoup 方言完整 | Rhino（JVM 内） | OkHttp/Conscrypt + Cronet；协程 | BackstageWebView + Cronet（Android） | GPL-3.0（衍生） |
| `legado-rust-engine 0.1.0` | `CompiledRule` + 规则字符串 HashMap 缓存 + Trace；`eval` 为 async；依赖 libxml2 | rquickjs 0.13，单 Worker 线程，Context LRU≤3（按 jsLib），256MB/30s | reqwest 异步 + H2；`N/ms` 限流解析；moka/redis 缓存端口 | 无 | AGPL-3.0（只借思路） |
| `TRNovel/parse-book-source` | 结构化 JSON 规则（不兼容 Legado）；`fancy_regex` | Boa（可选 feature） | reqwest + 每源间隔限流 | `EscalatingFetcher`（chromiumoxide 回注 cf_clearance）；注释明确 wreq/FlareSolverr 可作适配器 | MIT |
| `LNReader` | TS 插件代码（无 DSL/IR） | RN 引擎 / CLI `vm` 沙箱 | 每 host 限流、Retry-After、会话预算 | 隐藏 WebView + 可见验证 + 本机浏览器 `auth` | MIT |
| `AnyReader` | 按 `@` 前缀选分析器，每次解释 | isolated-vm | axios + puppeteer | puppeteer | GPL-3.0 |
| `So Novel` | JSON 简单选择器，每次解析（Jsoup） | Javet（V8 引擎池） | 虚拟线程限流，可配线程/间隔 | cf-bypass 服务 + 代理 | AGPL-3.0 |
| `Reader-Rust` | 每次解释；每次新建 `sxd_xpath`；`parse(html)` 直接喂严格 XML 解析器 | 自研绑定 | reqwest rustls | 无 | 无 LICENSE（只读） |
| **星阅（本方案）** | **编译 IR + Span + 编译期诊断 + 两级 LRU + 版本键** | **4–6 专用线程，每 job 新 Context，超限丢线程重建，`ajax` 可取消** | **异步 reqwest + H2 + br + 按源 CookieJar + 作业并发与请求限流分离** | **挑战三分类；Windows 隐藏 WebView2 / Android 前台验证回注；桌面可选 wreq 0.16.5** | GPL-3.0-or-later |

### 8.2 本方案优点

1. **规则引擎**：编译期校验 + Span/Trace + 两级有界缓存 + 版本键，强于 MD3/AnyReader/Reader-Rust 的每次解释，也比 `legado-rust-engine` 的规则字符串缓存（无上限、无版本）更可控。
2. **JS 执行**：多线程 + 可取消 `ajax` + 受控 Context + 资源上限；对照 `legado-js` 默认单 Worker（全局并发 1），41.5% 量级的 JS 源直接受益。
3. **网络与反爬覆盖**：按源 CookieJar（24% 源需要）优先；挑战三分类；Windows/Android 都有回注路径；桌面再可选 TLS 档——比纯 HTTP 方案（`legado-rust-engine`、`Reader-Rust`）全，比 MD3 的 Android-only 方案跨平台。
4. **工程化**：4458 源兼容语料 + S2 执行 + 失败归一化 + 源健康度 + `xy-doctor`，同类开源项目基本空白。
5. **性能架构**：三池分离、DOM 阶段一次解析、合批写库/刷 UI、`AppScope` 取消；参考项目普遍在 async 中同步解析、无池隔离。
6. **部署与语言**：单一 Rust 内核（Windows/Android），无 JVM/JS 运行时依赖，体积与内存预期更轻（S-7 实测确认）。

### 8.3 本方案缺点与应对

| 短板 | 对比谁 | 应对 |
|---|---|---|
| 功能广度差距大（RSS/TTS/翻译/漫画/AI/登录/云同步/插件） | `legado-with-MD3` 最全 | 1.0 不做；保留 `XY-PLAN-012` 候选，不阻塞主链路 |
| Legado 方言兼容维护成本最高 | TRNovel 用自有结构化格式绕开；LNReader 用 TS 插件绕开 | 用差分语料 + `xy-doctor` 把兼容成本变可测；内部 IR 与外部方言隔离 |
| 无生产验证（只靠静态语料与本地回环） | MD3/AnyReader/So Novel 有真实站点反馈 | `XY-PLAN-009` R-1 验收集提前；Spike S-3/S-7 用真实源子集 |
| 工程复杂度高、单人维护面大 | TRNovel 单 crate、go-novel-dl 每站硬编码更省力 | 分清"新写三件（rule/net/source）"与"迁移四件（js/text-local-render/store/model）"；替换即删旧，防双轨膨胀 |
| 关键能力仍悬空（完整 XPath、TLS 档构建、Android WebView、登录验证码） | LNReader 挑战验证、MD3 Cronet 更成熟 | 全部进 §9 Spike；不通过则维持降级路径（D2 简化 XPath、Android 前台验证） |
| 无插件/扩展生态 | MD3/Legado 生态、LNReader 插件仓、Mihon 扩展仓 | 短期只吃 Legado 书源；扩展机制不在 1.0 路线 |
| 性能优势尚无实测 | 各对比项目有运行数据 | 先建 §6 基准，再发布结论；不预设"降一个量级"之类数字 |
| 阅读器体验积累少 | Readest/Anx/MD3 的排版体验 | 延续现有 `XY-DESIGN-006` 逐切片推进，不在本引擎方案内承诺 |

### 8.4 许可注意

- `legado-rust-engine`（AGPL-3.0）、`So Novel` / `go-novel-dl`（AGPL-3.0）：只借鉴思路与结构，不复制代码；
- `TRNovel` / `LNReader`（MIT）、`legado-with-MD3`（GPL-3.0 衍生）、`AnyReader`（GPL-3.0）：与星阅 GPL-3.0-or-later 兼容，参照实现需保留署名；
- `Reader-Rust` 无 LICENSE 文件：只读参考，不引用代码；
- `wreq`（Apache-2.0）：若桌面启用，需在 NOTICE 中声明。

---

## 9. Spike 验证清单（实施前必须逐项出结论）

| ID | 要回答的问题 | 方法 | 通过标准 | 产出 | 状态 |
|---|---|---|---|---|---|
| S-1 | `rquickjs 0.9 → 0.13` 升级成本与 API 可用性（内存上限、中断器、Context、`jsLib`、feature 差异） | 升级 `xy-js` 副本编译；跑现有 JS 单测 | 全部现有 JS 测试通过、无功能回归、记录 API 差异与改法 | 升级记录 + 差异清单 | ✅ 完成（E1，`docs/plan/spike-reports/S-1.md`；0.13 零源码改动、6/6 测试通过） |
| S-2 | Context 创建成本；4/6 线程下每 job 新 Context vs 持久 Context 的吞吐与隔离；`java.ajax` 并发表现 | 微基准 + 模拟 20 源、含 ajax 源、`put/get` 隔离测试 | 给出默认策略结论（维持 D3 或切换）、单/多线程吞吐数据、无跨 job 状态泄漏 | 数据表 + 结论 | ✅ 完成（E1，`docs/plan/spike-reports/S-2.md`；维持 D3、默认 4 线程；证据 `docs/test/evidence/engine-slice/e1/s2_js_thread_model.json`） |
| S-3 | 新 `xy-reader-rule` 与旧 `xy-rule` 行为差分：200 源固定子集 + 边界用例（`##`/`\|\|`/引号/`<js>`/`{{}}`/`@xpath:`/伪类/正则三档） | 从 `corpus/private/unique.json` 固化 200 条夹具入 repo；双跑对比 | 主链路结果一致；差异逐条归因为"旧 bug 或明确不支持"且无未解释差异；333 类分隔符边界 100% 覆盖 | 夹具 + 差分报告 | ✅ 完成（E2，`docs/plan/spike-reports/S-3.md`；5761 case、diff 81 全部四分类归因：legacy_bug 28 / unsupported_1_0 53 / implementation_gap 0；证据 `docs/test/evidence/engine-slice/e2/s3_diff.json`） |
| S-4 | DOM/选择器/XPath：`scraper` 预编译 + 伪类 lowering；`sxd_xpath`（转 DOM 后）vs libxml2（桌面） | 1MB 页面基准 + 语料 `@xpath:`/`//` 规则统计与准确性对比 | 给出 XPath 路线最终结论（维持简化子集 / 转 DOM / 桌面 libxml2）与性能数据 | 对比报告 + 决策 | ✅ 完成（E2，`docs/plan/spike-reports/S-4.md`；**维持 D2 简化子集**，不引入完整 XPath 依赖；语料 67 条 XPath 规则触达；结论已回填 `XY-SPEC-005 §3.4`） |
| S-5 | 异步 reqwest（H2 + br）行为与性能；`wreq 0.16.5` 在 Windows 构建（MSRV 1.98、btls）；Android 交叉构建是否可行 | 最小 demo 构建 + 本地回环测试 | 默认栈无回归；`wreq` 只在桌面可选 feature 可构建（否则明确不启用）；记录工具链版本要求 | 构建与基准记录 | 🟡 部分完成：**S-5a** 默认栈已验（E4 本地回环 h2c+br，`docs/test/evidence/engine-slice/e4/`）；**S-5b** `wreq`/Windows/Android 交叉后置未做 |
| S-6 | Windows WebView2 STA 线程隐藏验证/回注；Android WebView 主线程限制与前台验证回注 | Windows 实机；Android 真机（应用内 WebView） | 能回注 clearance 并让主客户端请求成功；失败有明确降级（返回 `Challenge`） | 平台验证记录 | 待做 |
| S-7 | 端到端基准：启动、20 源并发搜索 P50/P95、含 ajax 源、RSS/CPU、翻页帧时间 | 本地回环 + 真实站点子集；监控脚本 | 产出基线数字（写入 §6 指标表），并确认无死锁/无线程饥饿 | 基准报告 | 🟡 部分完成：**E5 子集**（20 源 P50 53/P95 85 ms、含 ajax、CPU 池 1/4 worker、取消 0 ms、RSS 近似）见 `docs/test/evidence/engine-slice/e5/` 与 `XY-IMPL-037`；真实站点/Windows/Android、启动与翻页帧时间待 R-2 |

**Spike 统一要求**：每项均须留下可复现命令/夹具/原始输出；结论若与 D1–D4 或 §5 任一规则冲突，先修订本文（升 v1.1）再进入实施。

---

## 10. 迁移方案（5 步，每步必须逐项通过核查）

### 10.1 新旧映射

| 现状 | 目标 | 方式 | 旧资产处置 |
|---|---|---|---|
| `xy-reader-core`（模型+端口+用例） | `xy-reader-model`（模型+端口）+ `xy-reader-app`（用例+状态机） | 拆分 | 拆完删除旧名 |
| `xy-reader-data` + `xy-reader-platform/database`、`backup`、`diagnostics.rs` | `xy-reader-store` | 迁移（git mv 级） | 从 platform 移除 DB/备份/诊断实现 |
| `xy-reader-platform`（含 `source_bridge/`） | `xy-reader-platform`（系统 + `browser/` + `lifecycle.rs`） | 改造；`source_bridge` 删除 | 旧引擎归档后删 `source_bridge` |
| `xy-reader-feature` + `xy-reader-host` | `xy-reader-app` | 合并 | 删除旧名 |
| 旧 `xy-rule` | `xy-reader-rule` | **新写**（旧行为为基线） | 差分验收后移出 members |
| 旧 `xy-js`（9122 行） | `xy-reader-js` | **迁移** + 线程模型/升级 | 新 crate 验收后移出 members |
| 旧 `xy-net`（841 行） | `xy-reader-net` | **新写**（异步） | 验收后移出 members |
| 旧 `xy-source`（3251 行） | `xy-reader-source` | **新写**（调度） | 验收后移出 members |
| 旧 `xy-text/local/render`、`xy-storage`、`xy-domain` | `xy-reader-text/local/render`、`xy-reader-store`、`xy-reader-model` | 迁移改名 | 验收后归档 |
| 旧 `xy-cli`、`apps/reader-slice` | `apps/xy-doctor`、`apps/reader-desktop`、`apps/reader-android` | 改名/新壳 | M5-6 已改名为 `apps/reader-desktop`（旧名保留为历史记录） |

### 10.2 分步执行与核查（每步：动作 → 核查项 → 退出条件 → 回退）

> **1.0 范围口径（2026-12-25 补充 4，`XY-ADR-0015`）**：按 `XY-PLAN-014（补充 2）`，**1.0 交付完整 M0–M5**：E0–E5（M0–M4 子集）已完成；E6-M5（M5-0～M5-7）将 M5 前置到 1.0 内（先过 G0-A 真实外网 R-1 + Native 基线，再做结构收口；M5 后 R-1～R-7 全量复跑与 G0-B）；`wreq`/WebView（S-5b/S-6）、`concurrentRate` 数据库列迁移与 TTS/备份等 1.0 后能力仍后置；`browser/` 仅接口与降级占位；Android 新壳/真机验收仍归 `XY-PLAN-010`。细节与差异见 §11.1 与 `XY-PLAN-014 §5 E6-M5/§9`。

#### M0 冻结与基线准备（不动生产代码）

- **动作**：本文落库并更新索引/README；固化 200 条书源夹具（从 `corpus/private/unique.json` 抽样，含 JS/ajax/边界/编码/伪类覆盖）；搭建 `criterion` 基准骨架；建问题账本（§13）。
- **核查**：
  - [ ] 本文与 `00-项目文档总索引.md`、`README.md` 链接可解析（脚本校验）；
  - [ ] 夹具随机种子、筛选口径、许可/隐私说明写入夹具 README（`corpus/private` 不入库，只入库脱敏子集或明确为受控夹具）；
  - [ ] 基准脚本可在 Linux CI 与本地跑通，输出格式统一。
- **退出**：夹具与基准脚本提交，Spike S-1/S-2/S-3 有排期。
- **回退**：仅追加文档/夹具，无生产影响。

#### M1 `xy-reader-rule`（新写，先等价后增强）

- **动作**：新增 `xy-reader-rule`；前置词法器（引号/括号/JS 感知）→ IR → 校验/诊断 → 执行器（先以旧 `xy-rule` 行为基线，保留伪类 lowering 与 XPath 子集）；接入两级 LRU + 版本键；`JsEvaluator` 端口先接旧 `xy-js` 跑差分。
- **核查**：
  - [ ] S-3 差分：200 源主链路（搜索/发现/详情/目录/正文）结果与旧 `xy-rule` 一致（差异全部有归因）；
  - [ ] 边界用例：333 类 `@js:` + `##`/`||` 混写、引号、`<js>`、`{{}}`、正则三档、`@xpath:`/伪类，全部有单测；
  - [ ] 编译期诊断可定位（字段/规则/位置）；未知字段不报错；
  - [ ] 缓存：命中/失效/容量上限/版本键变化重编译有测试；LRU 有界；
  - [ ] 性能：规则编译复用与单页抽取基准不劣于旧实现（写入 §6 表）；
  - [ ] `cargo test` 通过、无新增警告、无 `utils.rs`/`helpers.rs` 之类万能文件。
- **退出**：差分与基准达标，用户确认；旧 `xy-rule` 仍保留供 `source_bridge` 使用（未移出 members，待 M4/M5 切换）。
- **回退**：新 crate 独立，可直接停用回到旧 `xy-rule`。

#### M2 `xy-reader-js`（迁移宿主 + 线程模型 + 升级）

- **动作**：把 `xy-js` 9.1k 行宿主迁入 `xy-reader-js`（git mv 级，不改语义）；外层实现 JS 线程池（默认 4，可配 4–6）、每线程 1 Runtime、每 job 新 Context（D3，按 S-2 可留开关）；rquickjs 按 S-1 升级；`java.ajax` 接共享 `CookieStore` 与可取消 current-thread runtime；`put/get` 改 host job 作用域；`RuleBridge` 端口接 `xy-reader-rule`。
- **核查**：
  - [ ] 宿主 API 覆盖：按 `scan.json` TOP API 与 `api-list.json` 清单逐项对照，覆盖项与缺口列表化；
  - [ ] `Packages`/`importClass` 用例通过；
  - [ ] 资源限制：3s 超时、64MB 上限、无限循环中断、超限后线程重建，各有测试；
  - [ ] `java.ajax`：超时取 `min(剩余预算, 单请求超时)`、可取消、计入请求限流、不触发交互验证、与主客户端 Cookie 互通，各有测试；
  - [ ] 隔离：两个 job 间 `put/get` 与 `globalThis` 互不泄漏（并发 + 串行各测）；
  - [ ] 压测：4/6 线程下 JS 源 + ajax 源的吞吐/延迟数据（回填 §6）；
  - [ ] 内存：单 Runtime 与并发的 RSS 数据，无超预算增长。
- **退出**：旧 JS 测试全过 + 新线程模型测试全过；S-2/S-1 结论回填本文。
- **回退**：保留旧 `xy-js` 可切换（端口实现互换）。

#### M3 `xy-reader-net`（新写异步网络）

- **动作**：异步 `reqwest` + `tokio` 重写；启用 `http2`、`brotli`；自建 `CookieStore`；`enabledCookieJar` 联动；限流解析 `N/ms` 与纯毫秒；挑战三分类；重试/退避；`CancellationToken` 全链路；每 host 连接池；`HttpFetcher` 端口。
- **核查**：
  - [ ] 行为回归：header 注入/合并、重定向、超时、编码识别、取消，对旧 `xy-net` 对齐（单测 + 回环）；
  - [ ] Cookie：`enabledCookieJar` 开/关、跨请求保持、与 JS 客户端/WebView 回注共用同一 Store，有测试；
  - [ ] 限流：`3/1000`、`500`、空串三种输入解析与节流行为测试；确认不再静默丢失；
  - [ ] 挑战：403/429/503、HTML 标记、TLS 握手重置（连接 reset）三类识别测试；`Challenge` 不重试、`RateLimited` 退避；
  - [ ] 代码检查：tokio worker 内无阻塞调用（`grep`/clippy/审查），无 `block_on` 出现在 async 上下文；
  - [ ] 基准：本地回环 + 真实子集的延迟/吞吐写入 §6。
- **1.0 切片 E4 进展（2026-12-25）**：`xy-reader-net` 与 Host 切换、S-5a 已完成，对应本 M3 的默认栈子集；真实子集基准与 S-5b（`wreq`/Windows/Android）后置，见 `XY-IMPL-036` 与 `XY-PLAN-014 §5 E4`。
- **1.0 切片 E5 进展（2026-12-25）**：`xy-reader-source`、Host `EngineBackend::Native` 默认切换与 `Legacy` 回退、R-1/E5 回归与 S-7 子集已完成，对应本 M4 的 1.0 子集；旧 `source_bridge` 与旧四件保留，详见 `XY-IMPL-037`。
- **退出**：全部核查通过；`wreq` 不默认启用（S-5 通过且仅桌面 feature）。
- **回退**：旧 `xy-net` 保留，经端口切换。

#### M4 `xy-reader-source`（新写调度与管线）

- **动作**：`CompiledSource` 缓存、五段 pipeline（search/explore/detail/toc/content）、调度器（优先级、每源/每 host 请求限流、取消作用域）、CPU 池、健康度、失败归一化（`Challenge`/`RateLimited` 扩展）、流式结果合批；对接 `xy-reader-rule/js/net` 与 `SourceCache` 端口。
- **核查**：
  - [ ] 行为回归：对旧 `xy-source` 的搜索/发现/详情/目录/正文结果一致（回环 + 夹具）；
  - [ ] 并发/死锁：限额=1 的源 + 规则含 `java.ajax` 场景不卡死（专门用例）；许可不跨等待持有（代码审查 + 压测）；
  - [ ] 取消：`AppScope`、用户取消、超时三类测试；取消后不写库、不刷 UI；
  - [ ] 健康度：`Cancelled`、离线、退后台不计入失败；`Challenge`/`RateLimited` 计数口径正确；
  - [ ] 合批：20 源搜索流式结果按时间窗/源合并写库与刷 UI，UI 侧无逐条抖动；
  - [ ] 排序：`manual_order`/`weight`/`respond_time_ms` 生效；
  - [ ] 基准：20 源并发搜索、含 ajax 源、CPU 池饱和测试，写 §6；无 tokio 阻塞。
- **退出**：核查全过 + S-7 基线写入；开始把 `xy-reader-host` 的在线路径切到新引擎（经端口/适配器，不直接改 UI 逻辑）。
- **回退**：保留旧 `source_bridge` 路径可切换。

#### M5 拆分合并与归档（结构收口）

- **1.0 纳入 M5（2026-12-25 补充 4，`XY-ADR-0015`）**：本 M5 已前置为 `XY-PLAN-014（补充 2）` 的 **E6-M5（M5-0～M5-7）**，是 1.0 发布前必做阶段；当前 M5-0～M5-6 已完成（`G0-A Go`），M5-7/E6 与 G0-B 待开始。先完成 M5-0 文档/基线冻结与 M5-1/G0-A（真实外网 R-1 + Native-only 基线），Go 后才进入 M5-2 起的破坏性收口；M5-5 删除旧四件/`source_bridge` 后无运行时 `Legacy`，回退靠 `pre-e6-m5` tag；M5 后 M5-7/E6 全量复跑 R-1～R-7 与 G0-B。**当前状态：待进入 M5-0（未勾选以下核查）；执行分解与逐项核查以 `XY-PLAN-014 §5 E6-M5` 为准。** 不变量：功能范围冻结、UI 视觉/交互不改（`app.slint=686`）、schema v11 无 `0012+`、`RequestGenerations` 9 槽保持。
- **动作**：`xy-reader-core` 拆为 `xy-reader-model` + `xy-reader-app`（`xy-reader-core` 剩余用例 + `xy-reader-feature` + `xy-reader-host` 合并为 `xy-reader-app`，吸收旧 `xy-domain` 类型；`xy-reader-app` 只依赖 `xy-reader-model`，组合根归壳层/平台）；`xy-reader-data` + platform 的 DB/备份/诊断实现迁入 `xy-reader-store`（schema v11 与迁移序列不变）；`xy-reader-platform` 去 `source_bridge/` 与旧 crate 依赖、迁移词典/订阅到新 `xy-reader-rule/js/net`、加 `browser/`（仅接口与降级占位，不做 L2）与 `lifecycle.rs`；旧 `xy-text/local/render` 迁为 `xy-reader-text/local/render`；M5-5 删除 `EngineBackend::Legacy`、旧四件等旧 crate 并移出 members、打归档 tag；M5-6 `apps/reader-slice` 改名 `apps/reader-desktop`（UI 内容等价）、新增 `apps/xy-doctor`、扩写 `engine_gate.py`/`ui_gate.py` 与 `XY-ENG-002`；`apps/reader-android` 新壳与真机验收仍归 `XY-PLAN-010`，不在本 M5 1.0 范围。
- **核查**：
  - [ ] 依赖门禁：无环（`cargo tree`/脚本检查）、platform 之外无 `cfg(target_os)`（grep）、`xy-reader-app` 不依赖实现 crate、新 crate 不依赖旧 `xy-*`；
  - [ ] 测试基线不下降：现有各 crate 单测全部迁移并跑通（测试数对比表，不减少）；`tools/ui_gate.py` 通过；
  - [ ] 数据：SQLite 迁移序列、备份/恢复、诊断报告快照与迁移前一致；
  - [ ] UI 桥：`XY-IMPL-031/032` 的异步任务/代次语义保持（含 `reader_load` 第 9 槽）；`apps/reader-slice` 可构建且单测通过（直至被新壳替代）；
  - [ ] workspace members 清单与旧 crate 处置记录一一对应（每移出一个旧 crate 有记录与对应验收文档）；
  - [ ] 文档同步（§12）全部完成，索引/README 更新。
- **退出**：全部核查通过；旧引擎只余归档引用（git tag）；M5-7/E6 通过 G0-B 且用户确认后冻结 1.0（本文标记完成并回填 §14/§15）。
- **回退**：M5 的每一步以"拆一个、跑一遍全量测试、单独提交"推进；M5-5 前可按 crate/提交回滚，M5-5 后按 `pre-e6-m5` tag 整体回退（schema 未变无需回滚 DB）；G0-A No-Go 时不进入 M5-2。

---

## 11. 冻结门槛与实施启动条件

**已满足（2026-12-25，本文落库即视为满足）**：
- Blocker 数为 0；
- 待决策项只剩默认值且已锁定 D1–D4；
- 所有未知项已转为 §9 Spike 并各有通过标准；
- 本文写定并登记索引/README。

**启动实施（M0/M1）前必须同时满足**：
1. S-1、S-2、S-3 完成且结论支持（或按其结论更新本文后再启动）；
2. 用户明确确认启动；
3. §12 的文档/ADR 更新启动，且 §12.2 的**冲类**（直接冲突，7 条，编号 冲1–冲7）**全部关闭**（修订落入对应文档或新 ADR 生效）；至少完成 `XY-ARCH-007`、`XY-ARCH-010`、`XY-ARCH-011`、`XY-ENG-001/002` 修订与 `XY-ADR-0012/0013` 第一版；
4. 明确本文与 `XY-PLAN-011` 的关系：**本文取代其"新规则引擎"范围**，`XY-PLAN-011` 标记为被合并/归档，禁止两个路线并行实施。

### 11.1 1.0 纳入 M5 与双门发布口径（2026-12-25 补充 4，衔接 `XY-PLAN-014（补充 2）`、`XY-ADR-0015`）

> 历史说明：补充 2 曾规定“1.0 前只执行 M0–M4 子集、M5 与旧四件删除后置 1.0 后”；2026-12-25 用户确认采用第二项方案，将 M5 整块前置到 1.0 前，补充 2 的范围/时点口径由本节替代（补充 2/3 的规则语义与 MD3 对照、E1–E5 结果继续有效）。

**确认状态（2026-12-25）**：E0–E5 已完成并提交 `37fb6cc`（根 419 / 切片 18 / `app.slint=686` / schema v11）；用户确认 M5 前置，接受 1.0 延期与最终删除运行时 `Legacy` 回退；当前待进入 `XY-PLAN-014` 的 **E6-M5-0**（文档/基线冻结）与 **M5-1/G0-A**。

**后续更新（2026-12-27）**：上述 2026-12-25 记录保留为历史快照；当前 E0–E5、M5-0～M5-6 已完成（M5-4 `b8b163a`；M5-5 `f98d456` 删除旧引擎与 Legacy；M5-6 `task/m5-6-8fe4252`：`apps/reader-desktop`、`apps/xy-doctor`、`engine_gate` v1.6；`G0-A Go`）；M5-7/E6 与 G0-B 待开始。

**1.0 范围（= `XY-PLAN-014（补充 2）` 完整 M0–M5）**：

1. **必须完成**：`XY-PLAN-013` 全部 11 个 `xy-reader-*` crate（`model/rule/js/net/source/store/text/local/render/platform/app`）与 1.0 壳 `apps/reader-desktop`、`apps/xy-doctor`；旧 `xy-rule/js/net/source`、不再使用的旧 `xy-*` 及 app `test-support` 的 `Legacy` 回退在 E6-M5-5 前迁移/删除并归档（`platform::source_bridge` 已于 M5-3 删除）；1.0 发布时不存在 `EngineBackend::Legacy` 与双引擎。
2. **保持不变**：功能范围冻结为 `XY-SPEC-004` + VS-21 现状（不新增页面/功能/表）；UI 视觉/交互不改（`app.slint=686`，上限 760；`apps/reader-slice/ui/**` 改名前零 diff、改名后 `apps/reader-desktop/ui/**` 等价）；schema v11 无 `0012+` 迁移；`RequestGenerations` 9 槽（含 `reader_load`）与 Reader 异步边界保持；`concurrent_rate` 类型只在 M5-0 落文档/映射结论，不迁移 DB。
3. **仍后置 1.0 后**：L1 `wreq`（S-5b）、L2 WebView 回注/浏览器实现（S-6；`browser/` 仅接口与降级占位）、L3 外部 solver；`XY-PLAN-012` P-01～P-12（TTS、WebDAV、备份扩展、词典增强等）；`apps/reader-android` 新壳与 Android 新基线验收（归 `XY-PLAN-010`，不因 M5 前置进入 1.0）；旧 `apps/android` 不动。
4. **双门**：
   - **G0-A（M5-1，破坏性 M5 前）**：真实外网 R-1（Native/Legacy 对照，不得以进程内夹具替代）+ Native-only S-7/主线程/取消/内存基线 + 全量测试/门禁/切片 + M5-0 快照 + 六维判据；Go 才能进入 M5-2～M5-7；No-Go → 停止 E6-M5，回到 `XY-ADR-0012` 原路径：1.0 以 `Legacy` 发布、按 009 照常收口，M5 另立项延后。
   - **G0-B（M5-7/E6，最终发布门）**：M5 后重新执行 R-1～R-7 全量（真实外网 R-1、R-2 稳定性/性能、R-3 安全、R-4 备份恢复/清缓存/删书级联、R-5 新门禁 CI、R-6 发布包/合规、R-7 功能验收）+ M5 结构验收 + 文档收口；Go → 冻结并发布 1.0；No-Go → 不得发布，修复复验或按 `pre-e6-m5` tag 整体回退 E6-M5 分支后重评，不提供运行时切回 `Legacy`。
5. **文档与门禁**：补充 4 已同步 `XY-ADR-0015`、`XY-ADR-0000 v1.5`、`XY-ADR-0012` 修订提示、`XY-ARCH-007 v2.0`、`XY-PLAN-014（补充 2）`、`XY-PLAN-009（增补 2）`、总索引与 README；其余目标文档按 `XY-PLAN-014 §6.2` 在 M5-2/M5-3/M5-6/M5-7 更新。E6-M5 的逐项 核查以 `XY-PLAN-014 §5 E6-M5/§6.2/§7` 为准。
6. **MD3 开发文档对照（保留）**：`Legado-with-MD3` 仅作规则语义核对与差异发现输入，不改变 D1–D4、C2 范围与边界；口径仍以 `XY-SPEC-005 v0.2（校订 1）§4.1`、`XY-COMPAT-001 v0.5（补充 1）` 与旧行为基线为准（补充 3 条文继续有效）。
7. **实施结果回填**：E6-M5 完成后在 §14/§15 追加“1.0 纳入 M5 实施结果”，并将本文标记 1.0 完成（不另造第二份架构文档）。

---

## 12. 影响文档、ADR 与索引同步清单

| 文档 / 产物 | 需要的更新 | 触发时机 |
|---|---|---|
| `XY-ARCH-007` 目录组织与模块划分规范 | 升 v2.0：重写 crate 清单（11 个 `xy-reader-*` + 2 壳）、目标落位/依赖、旧 crate 退出与"替换即删旧"规则、迁移旧文件长度棘轮；统一新文件行数阈值口径（§12.2 冲1/冲2） | E6-M5-0（**已完成**，`XY-ARCH-007 v2.0`；v1.3 已归档） |
| `XY-ARCH-005` 主路径边界与模块职责 | 随替代切片同步 §4.2 端口表（新增 `JsEvaluator`/`RuleBridge`/`HttpFetcher`/`CookieStore`/`SourceCache` 等）与 §8.1 现状，撤下 `source_bridge` 过渡描述（§12.2 名3） | 随 M3/M4/M5 |
| `XY-ARCH-008` 多平台 UI 架构规范 | 原则不变；按 §10.1 映射替换 crate 名称、依赖箭头与禁用清单（`feature+host`→`app`、`core`→`model+app`）；`XY-ADR-0011` 的名称引用经 ADR 0012/0015 注明部分取代（§12.2 名1/名4） | M5-2 前（E6-M5 内） |
| `XY-ARCH-009` 平台能力矩阵 | 升 v1.1：L2/L1 两行 1.0 后；更新网络/规则与 JS 行（新引擎替代 `source_bridge`、`lifecycle.rs` + `browser/` 占位）、测试快照与"应用内安全存储"行（会话 CookieJar 仅内存）（§12.2 缺1/张3） | 现状段 M5-3；L2/L1 新行 1.0 后 |
| `XY-ARCH-010` 源与规则执行架构 | §9 迁移路线改指本文 M1–M5、§10 未决由 ADR 0012/0013 关闭、§1.2 补 WebView 边界；§4.3/§6 JS 线程模型与 Context 策略；§5.1/§5.2 增 `Challenge`/`RateLimited` 并拆分"连接重置"（§12.2 冲3/冲4/张1/张2） | 启动 M1 前（文本与 ADR；实现随 M2/M3 验证） |
| `XY-ARCH-011` 横切与非功能架构 | 升 v1.1：§1.1 线程表与 §1.3（tokio + 三池；取消/生命周期由 platform 驱动、app 装配）、§4 状态持有者称呼、§6.1 参考值、§8 增会话 Cookie 与 WebView 边界注记（§12.2 冲5/张2/张3） | 启动 M1 前（文档/ADR；实现随 M4 验证） |
| `XY-SPEC-003` 内部接口契约 | E1 升 v1.5 已完成（`Challenge`/`RateLimited` 等）；补充 4 后 §2.12 现状段随 M5-2/M5-3 更新为新 crate 名称/最终引擎现状（无 `source_bridge`），契约路径若因结构收口变化按需升版，不改业务契约语义（§12.2 冲3/冲4/名3） | E1 已完成；现状段 M5-2/M5-3（E6-M5） |
| `XY-SPEC-005` XY-IR 规则引擎规格书 | 升版对齐 §5.1 IR 结构（词法器、AST 节点命名、Span、正则三档、伪类 lowering、两级缓存键）；`Put/Get` 存活域与"是否保留运行期回退"由 S-3 定论（§12.2 张4） | 启动 M1 前 |
| `XY-SPEC-006/007` 数据库设计 | E1 已加注不改 schema；补充 4 后 M5-0 以文档/映射方式收口 `book_sources.concurrent_rate`（保持 INTEGER、不迁移；`subscriptions` 保持 TEXT）及 `N/ms`、纯毫秒解析边界；DB 列类型迁移留 1.0 后另立项；备份/诊断归属 `xy-reader-store`（M5-3） | 类型结论 M5-0；归属 M5-3（E6-M5） |
| `XY-COMPAT-001` Legado 兼容性契约 | 升 v0.5：登记三套 JS 占比口径（整源 1229/27.57% vs 规则字段 1875/42.1% vs C2 1892/42.44%）、边界用例集、L1/L2/L3 分级与覆盖矩阵、Rhino 扩展范围、L2 ≠ C 档 `java.webView*`（§12.2 缺2/张2） | 启动 M1 前 |
| `XY-ENG-001/002` 工程规范与门禁 | E1 升 v1.1 已完成（5 引擎 crate 依赖矩阵/allowlist、命名约定、行数阈值）；补充 4 后 M5-6 扩写为目标 11 crate + 2 壳矩阵：`app` 只依赖 `model`、旧 `xy-*` 边 0、旧 crate 退场、迁移旧文件棘轮、`apps/reader-desktop`/`apps/xy-doctor` 命名与 CI 实跑（§12.2 冲2/冲6/缺4） | 扩写 M5-6（E6-M5）；旧边清零 0（M5-5 后） |
| `XY-ADR-0008` 规则引擎 ADR + `XY-PLAN-011` XY-IR 与新规则引擎演进方案 | `XY-ADR-0008` 加"实施时点与范围被 XY-PLAN-013 修订"注记（经 ADR 0012 或新 ADR）；`XY-PLAN-011` 标记为被本文取代/归档（保留历史记录与 I-0～I-6 中仍适用的条目）（§12.2 冲7） | 启动实施前 |
| `XY-PLAN-012` 1.0 后产品能力候选清单 | P-01（凭证安全存储）、P-02（源健康/高级请求）、P-03（规则调试）与本文 §5/§9 的衔接说明 | M4 完成后 |
| `XY-IMPL-031`、`XY-IMPL-032` UI 在线接口异步化两增量记录 | 加衔接注记：保留 `AsyncTasks` 契约（4 线程、队列各 256、16ms、9 个代次槽含 `reader_load`；Reader 用 `begin_*/finish_*`、其余用 `prepare_*/apply_*_result`），池实现可替换为 tokio；Reader 异步化已由 `XY-IMPL-032` 完成，M4/E5 只做新引擎接入回归与耗时验证；token 级取消仍按 013 在 M4/后续评估（§12.2 缺5） | M4 前 |
| `XY-DESIGN-005/006` 桌面自适应与纸墨阅读设计 | 仅称呼同步（"共享 Feature/Host"→ `xy-reader-app` 内模块）；无设计原则冲突（§12.2 名2） | M5（可选） |
| 新 ADR：`XY-ADR-0012`（立项/命名空间/1.0 切片白名单）、`XY-ADR-0013`（JS 运行时模型）、`XY-ADR-0014`（TLS/WebView 通道，1.0 后）、**`XY-ADR-0015`（1.0 纳入 M5 与 G0-A/G0-B 双门）** | 记录决策与替代关系（0012 部分修订 ADR-0008 时点与 ADR-0010/0011 名称清单；0013 关闭 ARCH-010 §10 JS 选型未决；0015 部分修订 0012 的 1.0 范围/M5 时点/旧引擎删除与 No-Go 回退，保留其立项与命名空间）；ADR-0000 升 v1.5 登记 | 随 D1/D3/S-5 落地；0015 已随补充 4 落库（M5-0） |
| `00-项目文档总索引.md`、`README.md` | 登记本文（索引升版本、文档地图/文档表加行）；补充 1/2 后同步更新说明与核查项数 | 本文落库时（已完成，见 §14） |
| `XY-PLAN-014` 1.0 引擎切片与 M5 结构收口实施方案（原文件名 `1.0前引擎切片实施方案_v1.0.md` 保留） | 1.0 的执行文件（补充 2）：E0–E5 已完成；新增 E6-M5（M5-0～M5-7）、G0-A/G0-B 双门、K1–K7、目标 11 crate + 2 壳范围、文档闸门 §6.2、R-1～R-7 全量复跑与验收命令；是 §11.1 的落地分解 | 已随补充 4 落库（M5-0）；后续按 M5 阶段更新 |

> **文档闸门**：E1 原闸门（冲1–冲7、张1/张3/张4、缺2/缺4）已关闭并见 `XY-PLAN-014 §6.1`；补充 4 的 M5 前置闸门见 `XY-PLAN-014 §6.2`（M5-0 已完成 ADR-0015、PLAN 三件、ARCH-007 v2.0；其余按 M5-2/M5-3/M5-6/M5-7 阶段）。1.0 后仅保留 L1/L2/L3 新行与 1.0 后能力相关文档。

### 12.2 条款级冲突对照（2026-12-25 补充核查）

**复核范围（20 份文档）**：`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-009 v1.0`、`XY-ARCH-010 v1.0`、`XY-ARCH-011 v1.0`、`XY-DESIGN-005/006 v1.0`、`XY-SPEC-003 v1.4`、`XY-SPEC-005 v0.1`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-COMPAT-001 v0.4`、`XY-ENG-001/002 v1.0`、`XY-ADR-0008/0010/0011`、`XY-PLAN-011 v1.0`、`XY-IMPL-031 v1.0` 的对应条款逐条对照；同时对照代码与迁移事实（`crates/xy-reader-core/src/search/source_failure.rs`、`crates/xy-reader-data/src/source/import_adapter.rs`、迁移 `0001_reader_slice_baseline.sql` 与 `0005_create_subscriptions.sql`）。行号以 2026-12-25 复核时的文件为准。

**判定口径**：

- **冲 · 直接冲突（7 条）**：旧条款与本文二选一，修订前不得按本文开工；
- **张 · 部分张力（4 条）**：方向兼容，但旧条款需改写或补充边界才能落地；
- **缺 · 缺项登记（5 条）**：旧文档未写或现状描述将过时，需新增/更新条目，不是规则矛盾；
- **名 · 名称/引用同步（4 条）**：概念与原则一致，仅 crate 名称、依赖箭头、引文需随改版替换；
- **合 · 一致（4 条）**：逐条核对后无需改动。

| 编号 | 旧文档 · 条款（行号） | 旧文档口径（要点） | 本文口径 | 判定 | 修订动作（目标文档 · 节） | 时机 |
|---|---|---|---|---|---|---|
| 冲1 | `XY-ARCH-007 v1.2` §1（第 40 行） | "crate 不动：保留 `xy-reader-core`、`data`、`platform`、`feature`、`host` 五个 crate，先整理内部目录，不新增 crate" | §4.2：11 个 `xy-reader-*` crate（`feature+host`→`app`、`data`→`store`、`core`→`model+app`）；§4.1.5、§10.1：替换即删旧；§10.2 M5 合并收口 | D | `XY-ARCH-007` 升 v2.0：重写 §1 crate 清单、§2.2–§2.5 目录树、§5 迁移路线 | M1 前 |
| 冲2 | `XY-ARCH-007 v1.2` §3（第 319 行）、§4.1（第 461 行）；`XY-ENG-002 v1.0` §7（第 168 行） | ARCH-007："超过约 250–300 行……拆"、"超过约 300 行且能自然切分宜拆"；ENG-002：单 Rust 文件 > 600 行评审拆分、"新文件原则上不得超阈值" | §4.5.1："新文件 ≤ 400 行" | D（数值口径三层并存） | `XY-ARCH-007` 与 `XY-ENG-002` 统一为一个阈值体系（建议保留 300 宜拆 / 600 门禁，或明确"新引擎 crate 以 400 为上限"），二者与本文 §4.5.1 取同一口径后写死 | M1 前 |
| 冲3 | `XY-ARCH-010 v1.0` §4.3（第 183 行）、§6 表（第 237 行）；`XY-ARCH-011 v1.0` §1.1（第 40 行） | "每次评估使用隔离运行时/上下文，不复用可变全局状态"；"JS 评估：JS 工作池，每任务独立运行时；基线参考 3 线程"；"每任务隔离上下文；基线参考超时 3s、内存 64MB、默认 3 线程" | §5.3：4–6 个专用 OS 线程（默认 4）、每线程独占 1 个 Runtime 跨 job 复用、默认每 job 新建 Context（D3）、超限丢线程重建；§5.5：tokio/CPU 池/JS 池三池 | D（安全模型 + 线程基线） | `XY-ADR-0013`；`XY-ARCH-010` §4.3/§6；`XY-ARCH-011` §1.1。统一改为"每任务隔离 Context、Runtime 按线程独占复用、超限重建、默认 4 线程"。注：`XY-ARCH-009` 第 59 行、`XY-SPEC-003` §2.12 第 478 行、`XY-ARCH-005` §4.2 第 217 行属"旧实现现状描述"（`QuickJsEvaluator` 每任务隔离 Runtime），不是规范冲突，随 M2 代码落地同步（见 名3） | M1 前（文档/ADR；实现与验证随 M2） |
| 冲4 | `XY-ARCH-010 v1.0` §5.1（第 203–212 行）、§5.2（第 218 行）；`XY-SPEC-003 v1.4` §2.12（第 478 行）；`crates/xy-reader-core/src/search/source_failure.rs` 第 10–19 行 | 8 类错误：`Network/Timeout/Parse/Rule/Script/Cancelled/Unsupported/Platform`；"仅对幂等、瞬时错误（超时、5xx、连接重置）做有限重试"；代码枚举 8 变体（穷举 `match`） | §5.5：新增 `Challenge`、`RateLimited`，同步 `user_message()`、UI 文案与穷举 `match`；§5.4："`Challenge` 不自动重试，`RateLimited` 可退避重试"；TLS 握手重置换归 `Challenge(TlsHandshakeReset)` | D（契约；"连接重置"归属需拆开写） | `XY-SPEC-003` 升 v1.5（枚举、`SourceFailure`、`user_message()`）；`XY-ARCH-010` §5.1 增两行、§5.2 区分"传输层连接重置→`Network` 可重试"与"TLS 握手重置→`Challenge` 不重试" | M1 前（契约文本；代码枚举与 UI 文案随 M3/M4 同步） |
| 冲5 | `XY-ARCH-011 v1.0` §1.3（第 55、57 行） | "新基线暂不强制引入统一 async runtime；允许同步工作线程池与按需 async 并存"；"线程池生命周期归 Host/Platform，应用退出时停止接收新任务并等待/取消在途任务" | §5.4：`reqwest 0.12` 异步 + `tokio`；§5.5：tokio + CPU 池 + JS 线程池三池，JS 内 current-thread runtime；根 `AppScope` 挂平台生命周期；新结构无 Host（并入 `app`） | D（口径升级 + 归属名称失效） | `XY-ARCH-011` 升 v1.1：§1.1 线程表、§1.3 改写为"tokio 为 I/O 与调度执行器，CPU/JS 池有界独立"；生命周期写为"platform `lifecycle.rs` 驱动 `AppScope`、`app` 装配调度器"；§6.1 参考值随 D3 更新 | M1 前（文档口径；实现与验证随 M4） |
| 冲6 | `XY-ENG-002 v1.0` §2.1（第 45–62 行）、§2.2 allowlist（第 92–103 行） | 依赖矩阵与人工 allowlist 固化五 crate 与两条过渡边（`platform → data`、`platform → 旧 xy-domain/net/source/js/rule`）；"必须保持一致" | §4.2/§4.3：`model` 零内部依赖；`rule`、`js`、`net`、`store` → `model`；`source` → `model + rule + js + net`；`platform` → `model + net + store`；`app` → `model`；旧 `xy-*` 只允许 `platform` 过渡桥接并随 M5 删除 | D（依赖矩阵与 allowlist 需重画） | `XY-ENG-002` 升版：重画 §2.1 矩阵；§2.2 旧 `xy-*` 边的退出条件改指本文 M1–M5；新增依赖 allowlist（`rquickjs 0.13`、`reqwest` 的 `http2`/`brotli` feature、`wreq 0.16.5` 仅桌面可选、`fancy_regex`、CPU 池依赖）；"旧边只降不升"保持不变 | M1 前 |
| 冲7 | `XY-ADR-0008 v1.0`（第 6 行）；`XY-SPEC-005 v0.1`（第 6 行）；`XY-PLAN-011 v1.0`（第 6–7 行）；`XY-ARCH-010 v1.0` §9.6（第 287 行） | "XY-IR 方向已接受、实施时点待定——**项目完成后实现**"；"实施仍以 `XY-PLAN-011` 为准"；"评估 XY-IR 落地：按 `XY-ADR-0008`/`XY-SPEC-005` 另立 ADR/切片，不在此处偷跑" | §1.1 D1–D4；§4.2：`xy-reader-rule` 在 M1 即新写"IR + 执行器"；§10.2 M1；§12.1：本文取代 `XY-PLAN-011` 的规则引擎范围 | D（计划时序冲突，触发条件 = 用户确认启动实施） | 启动前：`XY-ADR-0008` 增注"实施时点与范围被 XY-PLAN-013 修订"（经 ADR 0012 或新 ADR）；`XY-PLAN-011` 归档；`XY-ARCH-010` §9.6 改为指向本文 M1；`XY-SPEC-005` 标注以本文 §5.1 为准 | 启动实施前 |
| 张1 | `XY-ARCH-010 v1.0` §9（第 280–287 行）、§10（第 293–296 行） | "先立适配层，不重写引擎"；旧 `xy-*` "长期保留为内部 crate 还是合并进 `xy-reader-platform`"待评估；Android JS 引擎选型需平台 ADR；XY-IR 实施时机由 ADR-0008 后续决策 | §4.1.5/§10.1：新写替换并在替代完成后移出 members；`xy-reader-platform` 删 `source_bridge/`、加 `browser/` 与 `lifecycle.rs`；`XY-ADR-0013` 关闭 Android/桌面 JS 选型 | T（阶段 1 适配已由 `XY-PLAN-008` P1–P4 完成；阶段 2 路线不同，两项未决被本文关闭） | `XY-ARCH-010` §9 改写为"阶段 1 过渡适配（已完成）→ 阶段 2 按本文 M1–M5"；§10 两项未决标注"由 ADR 0012/0013 关闭"；代码模板注记删除或归档 | M1 前 |
| 张2 | `XY-ARCH-010 v1.0` §1.2（第 44 行）；`XY-ARCH-011 v1.0` §8（第 186 行）；`XY-COMPAT-001 v0.4` §3.6（第 163–168 行） | "不承诺 WebView 登录态、验证码绕过"；"不引入 WebView 登录态绕过方案"；C 档浏览器交互列 `java.webView*`、`startBrowser*`、`getVerificationCode` | §5.4 L2：平台浏览器通道只做反爬挑战 clearance 获取与回注（Windows 隐藏 WebView2；Android 前台验证页、用户可见）；不做登录态、不自动破解验证码；C 档 JS API（`java.webView*`）1.0 仍不实现 | T（非目标并未禁止反爬回注，但须把边界写死，避免被读成"绕过"） | `XY-ARCH-010` §1.2/§9 加边界句；`XY-ARCH-011` §8 改为"不引入登录态/验证码绕过；挑战 clearance 仅按 L2，Android 前台由用户完成"；`XY-ADR-0014` 记录；`XY-COMPAT-001` 注明 L2 ≠ C 档 `java.webView*` | M3 前 |
| 张3 | `XY-ARCH-009 v1.0`（第 63 行）；`XY-ARCH-011 v1.0` §8（第 183 行）；`XY-ARCH-010 v1.0` §7（第 260 行） | "应用内安全存储（Token/Cookie）⬜……未实现前不存敏感凭证；P2 登录态能力不得开放"；"凭证、Cookie、WebDAV 密码、AI Key 必须走平台安全存储引用，不进普通表/日志/诊断/备份明文" | §5.3/§5.4：自建内存 `CookieStore` 共享给异步客户端、JS 宿主与 WebView 回注，按源 `enabledCookieJar`；clearance 只存内存（P-01 前不落盘） | T（内存态不落盘满足"不进普通表/日志/备份明文"；但"按源会话 Cookie"与"用户凭证 Cookie"须在条文中分开） | `XY-ARCH-009` 第 63 行与 `XY-ARCH-011` §8 增注："按源会话 CookieJar 仅内存、不落盘、不入备份/诊断；登录态凭证仍归 P-01 平台安全存储，1.0 不开放" | M3 前 |
| 张4 | `XY-SPEC-005 v0.1` §4–§6（第 43–69 行，含第 67 行影子运行、第 77 行 M3 回退开关） | IR 编译产物 `Alt/Concat/Template/Js/Put/Get/GroupPlan` 等；`Put/Get` 变量"随阶段/章节上下文存活"；§6.3 "影子运行 + 运行期不一致自动回退旧路径" | §5.1：节点含 `Css/CssWithContains/Index/XPathSubset/Regex/JsonPath/Js/Template/Replace` 等 + 词法器、正则三档、两级 LRU 版本键、1.0 不持久化 IR；§5.3：`put/get` 存 host 侧 job 作用域、每 job 清空；§4.1.5：替换即删旧、不并存 | T（需对齐节点命名、`put/get` 存活域与"是否保留运行期双引擎回退"） | `XY-SPEC-005` 升版对齐本文 §5.1；`Put/Get` 存活域（整条源请求跨五段 vs 单次 JS job）与运行期回退取舍交 S-3 差分与 `XY-ADR-0013`/新 ADR 定论后写死（建议：只做离线/夹具影子对照，不做运行期双引擎回退） | M1 前 |
| 缺1 | `XY-ARCH-009 v1.0` §1（第 46、58–59、63 行）、§2（第 86 行） | 能力矩阵无"WebView 回注""TLS 指纹档""挑战错误"行；网络/规则与 JS 行以 `source_bridge` 旧引擎 + `QuickJsEvaluator`（每任务隔离 Runtime）为生产路径；快照为"新基线五个 crate 171 项"；Platform 禁止"持有 Feature 状态" | §4.2：新 crate 结构；§5.4：L0–L3 通道与挑战三分类；§6：性能/测试基线先建后填 | M（缺行 + 现状描述将过时） | `XY-ARCH-009` 升 v1.1：新增"挑战回注（L2）""TLS 指纹档（L1，仅桌面）"行；更新网络/规则与 JS 行、测试快照、"Feature 状态"改"app 状态" | M2/M3 前 |
| 缺2 | `XY-COMPAT-001 v0.4` §2.1（第 39 行）、§10.3（第 323–326 行） | `JS` 层 1229（27.57%）：含 `@js:` 或 `<js>`，或调用 `java.*`（非 WebView 类）；C2 冻结清单；WebView 相关仅 C 档 `java.webView*`/`startBrowser*`/`getVerificationCode` | §3.1：规则字段含 `@js:`/`<js>` 1875（42.1%）、C2 需 JS 非 WebView 1892（42.44%）、WebView 7（0.16%）；§5.4：L1/L2/L3 通道；L2 是 HTTP 挑战回注，不是 C 档 JS API | M（同一事物三套口径并存，易被误读为数字冲突；非数字错误） | `XY-COMPAT-001` 升 v0.5：加脚注界定三套口径（整源任意 `java.*` 调用=1229；规则字段含 JS=1875；C2 需 JS 非 WebView=1892）；补边界用例、L1/L2/L3 覆盖矩阵、Rhino 范围、C 档不属 1.0 | M1 前 |
| 缺3 | `XY-SPEC-006 v1.0`（第 363、501 行）；`XY-SPEC-007 v2.1`（第 124、276 行）；迁移 `0001` 第 26 行、`0005` 第 20 行；`BookSource` 第 90 行；`import_adapter.rs` 第 140、172 行 | SPEC-006/007 把 `book_sources.concurrent_rate` 与 `subscriptions.concurrent_rate` 都写作 `TEXT`；实际迁移 0001 为 `book_sources.concurrent_rate INTEGER`、模型 `Option<i64>`，迁移 0005 的 `subscriptions.concurrent_rate` 才是 `TEXT`；`int_field` 只解析整数/小数字符串，`"3/1000"` 静默成 `None` | §5.4：解析 `concurrentRate` 两种格式（`N/ms` 与纯毫秒），修复"只解析整数、静默丢"；语料无生效值（非空 0、存在 151），定位为兼容性功能 | M（旧文档与代码本身不一致；本文是要对齐的改动） | `XY-SPEC-006` 升版定论 `book_sources.concurrent_rate` 保留 `INTEGER` 还是改 `TEXT`（改则给出迁移与读写/备份口径）；`XY-SPEC-007` 同步；`subscriptions` 保持 `TEXT`；M3 前置 | M3 前 |
| 缺4 | `XY-ENG-001 v1.0` §1.3（第 59–70 行，全文未约定引擎 crate 命名） | 只约定语言大小写惯例、SQL/资源/包名规则，未约定 `xy-reader-<capability>` crate 命名与目录 | §1.1 D1：`xy-reader-*` 命名空间；§4.2 crate 清单；§4.4 目录布局 | M（补充命名约定） | `XY-ENG-001` 增条：引擎 crate 用 `xy-reader-<capability>`（小写连字符）、模块 `snake_case`、目录按本文 §4.4 | M1 前 |
| 缺5 | `XY-IMPL-031 v1.0`（首切片，8 代次槽）→ 已由 `XY-IMPL-032 v1.0` 补全（2026-12-25） | 原边界"Reader 在线打开/切章/重试仍同步"已关闭：`XY-IMPL-032` 把阅读打开/指定章节打开/上下章/目录与书签跳转/当前章重试/换源后打开迁出 UI 主线程（`RequestGenerations` 增至 9 槽含 `reader_load`；`save_progress`/会话读写仍在 UI 线程）；**仍留边界**：取消=代次丢弃、不中断连接；连接级取消与主线程耗时/并发压测未做 | §5.7：保留 `AsyncTasks`（4 线程、队列各 256、16ms 轮询、9 代次槽）与 `prepare_*/apply_*_result`、`begin_*/finish_*`；§5.5：`AppScope`/token 级取消、合批写库与刷 UI | M（方向一致；实现部分已随时间更新） | E5 前在 E5 实施记录加衔接注记：引擎接入不改 UI 桥、`XY-IMPL-031/032` 契约不变；主线程耗时/并发与 token 级取消由 R-2/后续跟踪 | E5（验证与注记） |
| 名1 | `XY-ARCH-008 v1.0`（第 23–26、46–55、64–75、83–90 行） | "共享核心：`xy-reader-core/data/platform/feature/host` 不依赖任何 UI 框架"；"共享 `xy-reader-host`"；"共享 Feature 层：`xy-reader-feature`"；依赖 bindings/shell → host/feature → core；禁止"`core/data/platform` 出现 UI 类型""Host 暴露裸 store""Binder 复制共享 Feature 的状态机" | §4.2/§5.7：`xy-reader-app`（合并 `feature+host`）只依赖 `xy-reader-model`、不依赖 Slint、不把 `slint::Weak`/`Window`/`Rc<RefCell<_>>` 送进工作线程；端口集中在 `model::ports`；壳层装配实现 | N（八条 UI 原则、单向数据流、Route/Overlay 归 Shell、代次丢弃全部一致；仅名称/箭头/禁用清单点名需换） | `XY-ARCH-008` 升 v1.1：按 §10.1 映射替换名称（`feature+host`→`app`、`core`→`model+app`、五 crate→11 crate）；"共享 `xy-reader-host`"→"共享 `xy-reader-app`"；M1–M4 期间原五 crate 仍在，名称描述保持现状，M5 合并时一次替换 | M5 前 |
| 名2 | `XY-DESIGN-005 v1.0`（第 25、142、159–172 行）；`XY-DESIGN-006 v1.0`（第 317–333 行） | "业务状态由共享 Feature 持有"；"按 Host 统计规则"；`ReaderFeature::chapters()`；Binder → Host 命令；不把桌面事件写进业务 Feature | §4.2/§5.7：渲染仍 `xy-reader-render`，阅读交互/分页/目录/书签/换源规范未改；业务状态由 `app` 持有 | N（无实质冲突，仅称呼引用） | 与 N1 同批替换称呼（Feature/Host → `app` 内模块）；低优先级、不单独阻塞 | M5（可选） |
| 名3 | `XY-ARCH-005 v1.2`（§4.2 第 206–217 行端口表、§8.1 现状）；`XY-ARCH-009` 第 59 行；`XY-SPEC-003` §2.12 第 478 行 | 端口表/矩阵/现状段登记 Platform `source_bridge` 为生产路径（`LegacySourceDiscovery`/`LegacyChapterSource`/`RealDictionaryExecutor`/`RealFeedFetch`）与 `QuickJsEvaluator` 每任务隔离 Runtime | §4.3：`JsEvaluator`/`RuleBridge`/`HttpFetcher`/`CookieStore`/`SourceCache` 等集中 `xy-reader-model::ports`；`platform` 删 `source_bridge/` | N（现状记录，非规则冲突；随实施同步） | `XY-ARCH-005` 随每个替代切片同步 §4.2 与 §8.1；M2 同步 `XY-ARCH-009` 第 59 行与 `XY-SPEC-003` §2.12 的 JS 线程现状描述；M5 完全撤下 `source_bridge` 描述 | 随 M2/M3/M4/M5 |
| 名4 | `XY-ADR-0011 v1.0`（第 13、38–39 行）；`XY-ADR-0010 v1.0`（第 51 行） | ADR-0011 写"共享核心 `xy-reader-core/data/platform/feature/host` 不依赖 Slint"、"未来 `apps/<platform>` 共享 `xy-reader-host`"；ADR-0010 写"新基线 `xy-reader-*` 已按 Core/Data/Platform/Feature/Host 验证标准档" | §4.1–§4.3：仍是"共享无头核心 + 每端独立壳"、两档边界不变；仅核心内部 crate 名与数量变化 | N（ADR 原则与分档判定不变，仅 crate 名称清单过时） | 不改写原 ADR 正文；由 `XY-ADR-0012` 注明"部分取代 `XY-ADR-0011`/`XY-ADR-0010` 中的 crate 名称清单，原则不变" | M5 前 |
| 合1 | `XY-ARCH-011 v1.0` §1.2（第 46–51 行）、§2、§4（第 111–119 行）、§6.1、§8、§9 | UI 线程不阻塞（16ms）；Host/Feature 保持同步接口；禁全局单例；禁止跨线程共享 UI 对象；取消只在协作点生效、`Cancelled` 为正常结果、不写失败缓存；旧任务按 generation 丢弃；raw cache 不被净化改写；SQLite 单写 + 读池；"未测不得宣称达标"；诊断脱敏 | §5.5/§5.6/§5.7/§5.8/§6/§7 全部继承（协作点取消、`AppScope`、代次丢弃、合批写库、raw cache 分离、单写线程 + 读池、指标"基线待测"、诊断不含正文/Token） | C | 无需修改（仅 §1.1/§1.3 见 D3/D5，§8 增注见 T2/T3） | — |
| 合2 | `XY-ARCH-010 v1.0` §3.5（第 149–154 行）、§7、§8；`XY-SPEC-006 v1.0` §8 | 刷新失败保留旧订阅条目/已读/进度；清缓存保留用户数据；替换净化不改 raw cache；备份不含敏感凭证；诊断只含摘要 | §5.6：raw cache 与净化后正文分离；§7：隐私与凭证边界；诊断不含正文/Token | C | 无需修改 | — |
| 合3 | `XY-PLAN-012 v1.0`（P-01～P-03）、`XY-ARCH-009` 第 63 行 P2 表述 | P-01 凭证安全存储、P-02 源健康/高级请求、P-03 规则调试均属 1.0 后；P2 前不开放登录态 | §2.2：不上完整登录态与验证码体系（P-01 后再评估）；§5.3：clearance 只存内存；§13.3：P-01/P-02/P-03 为 Follow-up | C（衔接一致，不越界） | 无需修改 | — |
| 合4 | `XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ADR-0010/0011` | 共享无头核心、每端独立壳、标准档/严格档共享边界；"新基线 `xy-reader-*` 已验证标准档骨架 + 严格档共享核心"（检索两份 ARCH 文档无 `xy-reader-*` crate 名清单） | 11 个 `xy-reader-*` 仍是共享无头核心 + 独立壳 + 分档边界的落地；未改为多套业务内核或服务化 | C（方向一致；ADR-0011/0010 名称清单见 名4） | 无需修改 | — |

> **E1 闸门关闭记录（2026-12-25，`XY-PLAN-014` E1）**：冲1–冲7、张1、张3、张4、缺2、缺4 已按 §11.2/§12.1 口径在现行文档关闭并升版：`XY-ADR-0012`（新引擎立项/白名单/取代 PLAN-011）、`XY-ADR-0013`（JS 运行时模型）、`XY-ARCH-007 v1.3`、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-ARCH-009 v1.0（补充）`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1`、`XY-SPEC-003 v1.5`、`XY-SPEC-005 v0.2`、`XY-SPEC-006 v1.0（补充）`、`XY-SPEC-007 v2.1（补充）`、`XY-COMPAT-001 v0.5`、`XY-ADR-0008（加注）`、`XY-PLAN-011`（归档）；张2、缺1（v1.1 行）、缺3 定论、名1–名4 仍按原时点（1.0 后 M5 或 L2 立项时）。

**结论与执行顺序**：

1. **总判定**：设计原则与 UI 架构**不冲突**——共享无头核心、薄 Binder、独立 Shell、单向数据流、取消协作点、单写库 + 读池、raw cache 不改写、未测不宣称达标在旧文档与本文逐条一致。冲突集中在五处：**crate 组织**（冲1、冲2、冲6）、**JS 线程与 Runtime 模型**（冲3）、**错误枚举**（冲4）、**异步执行器口径与线程归属**（冲5）、**迁移路线与 XY-IR 时序**（冲7、张1、张4）。UI 侧（`XY-ARCH-008`、`XY-DESIGN-005/006`、`XY-ADR-0011`）只有名称引用需随 M5 同步（名1、名2、名4）。
2. **数字更正**：本回答上一轮口头把硬冲突概括为"5 处 + 2 处小冲突"；按行号逐条落表后，**冲类**为 **7 条**（原 5 条对应冲1、冲3、冲4、冲5 与冲7 中的 `XY-PLAN-011`；两处小冲突并入冲2 与冲7；`XY-ENG-002` 依赖矩阵由"待重画"升级为冲6），另新增张类 4 条。
3. **M1 启动前必须关闭**：**全部冲类 7 条**（均为文档/ADR 动作，符合"先规范后实现"；冲3/冲4/冲5 的实现分别在 M2/M3/M4 验证），另加张1、张4、§12.2 的缺2、缺3（类型定论）、缺4（ENG-001 命名约定）。对应产出：`XY-ADR-0012`、`XY-ADR-0013` 第一版，以及 `XY-ARCH-007 v2.0`、`XY-ARCH-010`、`XY-ARCH-011`、`XY-ENG-001/002`、`XY-SPEC-003/005/006`、`XY-COMPAT-001` 修订；`XY-PLAN-011` 归档。
4. **随步骤关闭**：M2 前 = 冲3 的实现与 Spike S-2 验证、`XY-ARCH-009`/`XY-SPEC-003 §2.12`/`XY-ARCH-005` 的现状段同步；M3 前 = 冲4 的代码枚举与 UI 文案、张2、张3、§12.2 的缺1；M4 前 = 冲5 实现、§12.2 的缺5（IMPL-031 衔接）；M5 前 = 名1、名4（名2 可选）；名3 随 M3/M4/M5 同步。
5. **效力**：本节只做文档对照，不改任何规范正文。在上述修订落入对应文档之前，`XY-PLAN-013` 仍是"建议稿 · 设计冻结（未启动）"；§11 启动条件第 3 条以"本节冲类是否全部关闭"为准。

### 12.1 与 `XY-PLAN-011` 的边界（避免两条路线并行）

`XY-PLAN-011` 是现行约束下的 XY-IR 演进计划（仅规则引擎，I-0～I-6）。本文是放开约束后的整体新引擎蓝图，**规则部分是其范围的扩展与替代**。实施启动时必须二选一：以本文为准并把 `XY-PLAN-011` 归档为历史；或把 `XY-PLAN-011` 的有效条目并入本文后归档。**禁止同时按两份文档各自开发引擎。**

---

## 13. 问题账本（截至 2026-12-25）

### 13.1 Blocker：0 个（以下均已在本文关闭）

| 已关闭问题 | 关闭方式 | 位置 |
|---|---|---|
| 新 crate 与旧 `xy-*` 重名 | 改用 `xy-reader-*` 命名空间（D1） | §1.1、§10.1 |
| "Runtime 池"表述不成立（rquickjs `!Send`） | 改为专属 OS 线程池，每线程独占 Runtime | §5.3 |
| `rule ↔ js` 依赖环 | 双端口 `JsEvaluator` / `RuleBridge`，由 source 装配 | §4.3 |
| 作业信号量与 `java.ajax` 重入死锁 | 作业并发与请求限流分离；许可不跨等待持有 | §5.5 |
| Android 隐藏 WebView 不成立 | Android 前台验证回注；Windows 才用隐藏 WebView2 | §5.4 |
| `wreq` 误当稳定无成本依赖 | 仅桌面可选 feature，锁 0.16.5，不碰 6.0.0-rc；`rquest` 已废 | §3.2、§5.4 |
| 语义/统计错误（header、JS 占比、members 数） | 以 §3 表格为准（807 / 42.1% / 18） | §3.1、§3.2 |
| "CPU 池隔离"被同步 JS 抵消 | 1.0 接受 A 方案并写明；2.0 再改分段恢复 | §5.5 |

### 13.2 已锁定决策

D1–D4，见 §1.1。

### 13.3 Follow-up（不阻塞，1.0 后按需）

- 规则执行器分段恢复（CPU 池不再同步等 JS，2.0 候选）；
- IR 持久化与缓存迁移；
- JS 列表批量过桥（须先证明与 Rhino 语义等价）；
- `zstd`、自建异步 DNS/DoH、Happy Eyeballs；
- 桌面 `wreq` TLS 档完整接入与外部 solver 适配；
- 内容寻址 Blob 的成本/收益复核；
- 插件/扩展机制（不属 1.0 路线）；
- `XY-PLAN-012` 中的 P-01（凭证安全存储）、P-02（源健康/高级请求）、P-03（规则调试）。

---

## 14. 自查与核查记录（文档落库时执行）

| # | 核查项 | 方法 | 结果 |
|---|---|---|---|
| 1 | 语料数字：总数 4458、C2 1892（42.44%）、WebView 7（0.16%）、`enabledCookieJar` 1071、`header` 非空 807（存在 1406）、`exploreUrl` 非空 2288、`loginUrl` 非空 464、`jsLib` 非空 1（存在 3）、`concurrentRate` 非空 0（存在 151）、JS 规则 1875（42.1%）、边界 333（7.5%） | Python 重新统计 `corpus/private/unique.json`（strip 判空）并与 `scan.json` 交叉 | 一致 |
| 2 | 旧引擎行数：合计 21200，分项 `xy-js 9122 / xy-source 3251 / xy-rule 2238 / xy-text 1527 / xy-storage 1322 / xy-net 841 / xy-domain 832 / xy-cli 737 / xy-local 712 / xy-render 618` | 对 `crates/*/src/**/*.rs` 行数求和 | 一致 |
| 3 | workspace members = 18（含 2 个 spike） | 解析根 `Cargo.toml` `workspace.members` | 一致（更正此前口述 17） |
| 4 | 现行依赖：`rquickjs 0.9`、`reqwest 0.12`（blocking/rustls-tls/gzip/cookies）、`rusqlite 0.32`（bundled）、`scraper 0.24` | 读取对应 `Cargo.toml` | 一致 |
| 5 | `wreq` / `rquest`：稳定 0.16.5（2026-11-25，MSRV 1.98，Apache-2.0，依赖 `btls`/`btls-sys`）、6.0.0-rc.31（MSRV 1.85）、`rquest` 最大 0.0.0 | crates.io API 查询 | 一致 |
| 6 | `legado-js`：单 `JsEngine` 只 spawn 1 个 Worker；`MAX_CACHED_CONTEXTS=3`；默认 256MB/1MB 栈/30s；rquickjs 0.13 | 读取 `/tmp/ref3/legado-js-0.1.0/src/{lib,worker}.rs` 与 `Cargo.toml` | 一致 |
| 7 | `legado-rule` 规则缓存为规则字符串 `HashMap`（无容量上限/版本键）；`legado-rule` 依赖 libxml2 | 读取 `engine.rs`、`Cargo.toml` | 一致 |
| 8 | `TRNovel/parse-book-source` 10083 行、`fancy_regex`、`boa_engine`、`chromiumoxide`、wreq/FlareSolverr 注释 | 读取参考克隆源码 | 一致 |
| 9 | UI 异步化：`XY-IMPL-031` 首切片（4 线程、队列各 256、16ms `Timer`、8 代次槽）+ `XY-IMPL-032`（Reader 路径迁出、`RequestGenerations` 增至 9 槽含 `reader_load`）；现行基线 172/310/18 | 读取 `docs/engineering/XY-IMPL-031_*.md`、`XY-IMPL-032_*.md` 与 `00-项目文档总索引` 快照 | 一致（2026-12-25 复核） |
| 10 | 引用文档路径存在性（§12 列出的 `XY-ARCH-*`、`XY-SPEC-*`、`XY-ENG-*`、`XY-COMPAT-001`、`XY-PLAN-011/012/014`、`XY-IMPL-031/032`） | 交付前脚本逐一检查文件存在 | 一致（`XY-ADR-0012/0013/0014` 为待新建项，其余文档均存在） |
| 11 | 索引与 README 登记：首版 `00-项目文档总索引.md` 升 v4.44 并加本文行、`README.md` 文档表加本文行；补充 1 后索引升 v4.45、两处同步"补充 1 / §12.2"说明与核查项数；补充 2 后索引升 v4.47（加 `XY-PLAN-014` 行与 013 补充 2 状态）、README 升 v4.47 同步 | 修改后脚本检查链接可解析、版本号与表格列数一致 | 一致（v4.47；五份文件表格 0 处列数不一致） |
| 12 | 本文性能数字均来自 E2/E3/E4/E5 实测证据，未验证项保持"待测/后置"，不写"降一个量级"类断言 | 人工通读 + grep 检查 | 一致（§6 已回填 E2/E3/E4/E5；启动/翻页帧时间/Android RSS/真实站点仍标待测或后置） |
| 13 | 与旧约束的冲突已声明（`XY-ARCH-007` 五 crate、`XY-ENG-002` allowlist、`XY-PLAN-011` 并行风险） | 人工核查 §12 | 一致（补充 1 后扩展为 §12.2 条款级对照 24 条） |
| 14 | 平台事实：`sxd_document::parser::parse` 是 XML 严格解析器，不能保证处理任意 HTML（`reader-rust` 直接对其 `parse(html)`） | 读取 `reader-rust/src/parser/html.rs` | 一致 |
| 15 | §12.2 条款级对照：20 份现行文档（6 份 `XY-ARCH-*`、`XY-DESIGN-005/006`、4 份 `XY-SPEC-*`、`XY-COMPAT-001`、`XY-ENG-001/002`、`XY-ADR-0008/0010/0011`、`XY-PLAN-011`、`XY-IMPL-031`；`XY-IMPL-032` 后补核对 缺5）的行号、原文口径与判定（冲 7 / 张 4 / 缺 5 / 名 4 / 合 4） | 逐文件 `grep`/`Read` 原文并核对代码（`source_failure.rs` 8 变体、`import_adapter.rs` 的 `int_field`、迁移 `0001` 第 26 行 `INTEGER`、迁移 `0005` 第 20 行 `TEXT`） | 一致；`XY-ARCH-005`、`XY-ARCH-008`、`XY-DESIGN-005/006`、`XY-ADR-0008` 已补入 §12 主表 |
| 16 | 补充 1 后全文件 18 个表格列数（未转义 `\|` 计数）、文内路径可解析性 | 交付前脚本逐表校验；提取反引号内 `docs/`、`crates/`、`apps/` 路径检查存在 | 一致：18 个表格 0 处列数不一致；15 个路径中 9 个现存，3 个为规划新增 app（`apps/reader-desktop`/`apps/reader-android`/`apps/xy-doctor`，待 M5），3 个为占位/通配（`apps/<platform>`、`crates/*/src/**/*.rs`、`docs/engineering/XY-IMPL-031_*.md`）；§12.2 共 24 行（冲7/张4/缺5/名4/合4） |
| 17 | 补充 2 后与 `XY-PLAN-014` 口径一致：§11.1 的 1.0 前切片范围（M0 + M1–M4 子集）、K2 删旧时点例外、S-1/S-2/S-3/S-4/S-5a/S-7 子集门槛、S-5b/S-6 后置、文档闸门（E1 关闭冲1–冲7 + 张1/张3/张4 + 缺2/缺4）、G0 Go/No-Go 与 §9 差异表逐项对应 | 对照 `XY-PLAN-014` §1–§9 逐项核对；修订 §4.1.5、§10.2、§11.1、§12 表尾注 | 一致；未改 D1–D4、§4–§7、§9 的架构口径 |
| 18 | 补充 2 后文件结构：表格列数、引用路径存在性（新增 `XY-PLAN-014_1.0前引擎切片实施方案_v1.0.md` 已存在） | 脚本检查全部表格列数与新增链接路径 | 一致：18 个表格 0 处列数不一致（修复了核查表 16→17 行间的空行）；新增 `XY-PLAN-014` 链接文件存在；补充 2 新增引用 `XY-IMPL-032`、`tools/ui_gate.py` 均存在 |
| 19 | 补充 3 与 MD3 开发文档对照：`%%`/`@@` 语义与切分、`{{}}` 上下文标志、`@js:`/`<js>` 位置、连接符同种限制、`@put/@get`、XPath/正则范围、URL options 与扩展字段边界 | 对照 Legado-with-MD3 开发文档（语法、URL 参数、源字段、JS、XPath、正则、调试与扩展页）与 `XY-SPEC-005 v0.2（校订 1）§4.1`、`XY-COMPAT-001 v0.5（补充 1）§12.6` | 一致：`%%` → `Interleave`；`@@` → 模板默认规则标志；其余按 1.0 支持/显式 `Unsupported`/后置登记，不改架构与 C2 范围 |
| 20 | 补充 4（M5 前置，`XY-ADR-0015`）：1.0 范围改完整 M0–M5；E6-M5 与 G0-A/G0-B；旧四件/`source_bridge` 删除时点 M5-5；K1–K7 与 `XY-PLAN-014（补充 2）`/`XY-PLAN-009（增补 2）`/`XY-ARCH-007 v2.0`/ADR-0000 v1.5 一致；Android 新壳留 PLAN-010 | 对照 `XY-ADR-0015`、`XY-PLAN-014` 补充 2、`XY-PLAN-009` 增补 2、`XY-ARCH-007 v2.0` 逐项核对；脚本检查表格列数、链接/路径存在与旧口径残留 | 通过：无“M5 后置到 1.0 后/1.0 只做 5 引擎 crate”现行口径残留（历史归档与旧记录保留）；见 `XY-PLAN-014 §11.1` |

**核查门槛**：以上 20 项任一项不一致时不得冻结本文；当前全部通过。

---

## 15. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-25 | 首版：汇总四轮架构审查与一轮同类项目对比；锁定 D1–D4；固化语料口径与数字更正；给出目标架构、目录、机制、Spike 清单、五步迁移与逐步核查、影响文档、问题账本与核查记录 |
| v1.0（补充 1） | 2026-12-25 | 新增 §12.2 条款级冲突对照表：逐条核对 20 份现行文档（含 UI 架构）与代码/迁移事实，共 24 条（冲 7 / 张 4 / 缺 5 / 名 4 / 合 4；判定编号用 冲/张/缺/名/合 前缀，不与 §1.1 的 D1–D4 决策、§10.2 的 M0–M5 迁移步骤混淆），每条给行号、原文口径、本文口径、判定与修订动作/时机；§12 主表补入 `XY-ARCH-005/008`、`XY-DESIGN-005/006`、`XY-ADR-0008` 并细化触发时机；§11 启动条件第 3 条改为"冲类全部关闭"；§14 增核查项 15/16（门槛 14→16 项）。不改任何规范正文 |
| v1.0（E0 启动同步） | 2026-12-25 | §11.1 前加“启动状态（2026-12-25）”：用户确认启动 `XY-PLAN-014`（E0 完成、E1 进行中），本节口径生效；未改 D1–D4、§4–§7、§9、§12.2 的架构口径 |
| v1.0（补充 2） | 2026-12-25 | 新增 §11.1"1.0 前引擎切片的启动口径"：衔接 `XY-PLAN-014`（1.0 = 旧壳 + 新内核 `model/rule/js/net/source`，E1–E5 = M0–M4 子集，M5 与 L1/L2/L3、`concurrentRate` 类型、TTS/备份等后置；旧四件与 `source_bridge` 1.0 前保留为回退/词典/订阅）；§4.1.5 加"替换即删旧"的 1.0 前例外；§10.2 加 1.0 切片口径注；§12 表加 `XY-PLAN-014` 行与闸门以 014 §6 为准的注；§14 增核查项 17/18（门槛 16→18 项）；同步 `XY-IMPL-032`（Reader 路径异步化、`RequestGenerations` 9 槽、基线 172/310/18）：更新 §3.2 现状行、§5.5/§5.7/§10.2/§11.1、§12 行与 §12.2 缺5；不改 D1–D4、目标架构与 §12.2 其余判定；落库后总索引升 v4.47、README 升 v4.47，登记本文补充 2 与 `XY-PLAN-014` |
| v1.0（E1 闸门关闭） | 2026-12-25 | `XY-PLAN-014` E1 关闭 §12.2 的冲1–冲7、张1、张3、张4、缺2、缺4：目标文档全部升版并落库（ADR-0012/0013、ARCH-007 v1.3、ARCH-010 v1.1、ARCH-011 v1.1、ARCH-009 补注、ENG-001/002 v1.1、SPEC-003 v1.5、SPEC-005 v0.2、SPEC-006/007 补注、COMPAT-001 v0.5、ADR-0008 加注、PLAN-011 归档）；§12.2 前加关闭记录；未关闭项（张2、缺1 新行、缺3 定论、名1–名4）按时点后置 |
| v1.0（E1 执行同步） | 2026-12-25 | E1 完成：§9 S-1/S-2 状态改 ✅（S-1：`rquickjs 0.13` 副本零源码改动、6/6 测试通过；S-2：Context 91.8µs、隔离测试新 Context 无泄漏→维持 D3、默认 4 线程）；§12.2 关闭记录已回填；E2 待用户确认 |
| v1.0（E2 完成同步） | 2026-12-25 | E2 完成：§6 回填规则编译/单页抽取基准实测（7 项 eval 均不劣于旧引擎，证据 `docs/test/evidence/engine-slice/e2/`）；§9 S-3（5761 case、diff 81 全部四分类归因、unexplained=0）与 S-4（维持 D2 简化子集）改 ✅；§11.1 同步 E2 完成待用户确认进入 E3；新引擎依赖矩阵增 `scraper 0.24`/`url 2`/`fancy-regex 0.16`（预算 1,000,000）复审记录；详见 `XY-IMPL-034` |
| v1.0（补充 3） | 2026-12-25 | 按 `Legado-with-MD3` 开发文档校订规则口径：§5.1 第 1 条移除 `@@` 顶层分隔符并明确 `@@` 为 `{{}}` 模板默认规则标志、`%%` 为交替取值（不得 lowering 为 `Alt`/`Concat`）；§5.1 补静态校验上下文、Java 正则矩阵、XPath S-4 边界与 MD3 对照口径；§7 补第 4/5 条未知/不支持字段与 URL options 边界；§11.1 启动状态同步 E1 完成并补 MD3 文档对照条款；§14 增核查项 19（门槛 18→19）；不改 D1–D4、架构与 C2 范围 |
| v1.0（E3 完成同步） | 2026-12-25 | E3 完成：新建 `xy-reader-js`（`rquickjs 0.13`、每线程 Runtime/每 job Context、默认 4/clamp 1–6、3s/64MB 与重建、`HttpFetcher`/`CookieStore`/`RuleBridge` 端口；Host 过渡适配 `SharedCookieStore`/`LegacyHttpFetcher`/`HostRuleBridge`）；§6 回填 JS 单次调用/Context/RSS 实测（1/4/6 worker 各 1000 job、ajax 回环 4/6 worker 各 1000 job，证据 `docs/test/evidence/engine-slice/e3/`）；API 对照 92 项（77 支持/15 登记不支持）；根 367 / 切片 18 / 门禁通过；详见 `XY-IMPL-035`，等待用户确认进入 E4 |
| v1.0（E4 完成同步） | 2026-12-25 | E4 完成：`xy-reader-net`（异步 reqwest H2+br、内存 Cookie、限流解析、挑战三分类、重试退避、`HttpFetcher` 同步端口）与 Host 切换；§6 回填 HTTP 回环基准与 RSS 近似、§9 S-5 改为部分完成（S-5a 默认栈已验，S-5b 后置）、§11.1 同步 E4 完成待确认 E5；详见 `XY-IMPL-036` 与证据 `docs/test/evidence/engine-slice/e4/` |
| v1.0（E5 完成同步） | 2026-12-25 | E5 完成：`xy-reader-source` 与 Host Native 默认切换、Legacy 回退、R-1/E5 回归与 S-7 子集；§6 回填 20 源并发/取消/内存与 Host 耗时口径，§9 S-7 改 🟡 部分完成（E5 子集已验，真实站点/启动/翻页帧待 R-2），§10.2 增 E5 进展，§11.1 同步 E5 完成待确认 E6；详见 `XY-IMPL-037` 与证据 `docs/test/evidence/engine-slice/e5/` |
| v1.0（补充 4：M5 前置） | 2026-12-25 | 按用户确认与 `XY-ADR-0015`：1.0 目标改为完整 M0–M5（11 个 `xy-reader-*` + `apps/reader-desktop`/`apps/xy-doctor`），E0–E5 后进入 E6-M5（M5-0～M5-7）与 G0-A/G0-B 双门，M5-5 删除旧四件/`source_bridge`/`Legacy`（`pre-e6-m5` tag 回退）；替代补充 2 的 M5 后置口径：重写 §4.1.5 删旧时点、§10.2 注、M5 动作/进度/退出/回退、§11.1（补充 4 口径）、§12 影响文档表（归档/版本/阶段）、§14 增核查项 20（门槛 19→20）、§15；Android 新壳仍留 `XY-PLAN-010`；同步 `XY-PLAN-014（补充 2）`、`XY-PLAN-009（增补 2）`、`XY-ARCH-007 v2.0`、`XY-ADR-0000 v1.5`、总索引与 README |
| v1.0（同步） | 2026-12-27 | 文档一致性复核：状态行与 §11.1 追加当前更新（E0–E5、M5-0～M5-4 已完成，M5-4 `b8b163a` + 切片补跑 `7fd2c3c`；待用户确认 M5-5）；明确 `platform::source_bridge` 已于 M5-3 删除，M5-5 剩余旧四件与 app `test-support` Legacy 退场；保留 2026-12-25 历史快照 |
| v1.0（M5-5 同步） | 2026-12-27 | 状态行追加 M5-5 完成补记（`task/m5-5-417d314`，`f98d456`，`XY-IMPL-056`，`remote-m5-5.md`）：11 个旧 `xy-*` crate 与 `EngineBackend::Legacy` 已退场、members=14、`engine_gate` v1.5 旧边为 0、`pre-e6-m5` 回退演练通过、归档 tag `archive-e6-m5-5-old-engine`→`417d314` 已推送；不改 D1–D4 与 §4–§10 目标架构，M5-6/M5-7/E6 未开始 |
| v1.0（补充：M5-6） | 2026-12-27 | M5-6 完成（`task/m5-6-8fe4252`，`XY-IMPL-057`）：`apps/reader-slice` 改名 `apps/reader-desktop`（UI 49 文件哈希一致、`app.slint=741`）、新增 `apps/xy-doctor` 只读诊断（根成员，7 项冒烟）、`engine_gate` v1.6 覆盖 11 目标 crate + 2 壳（members=15，旧边 0，0/0）、`ui_gate` 741 0/0、`cfg(target_os)` 字体选择器迁入 `xy-reader-platform::fonts`；根 88 目标 403 passed / 0 failed（root 1 项 `nobody` 复验）、桌面壳 24/2 ignored；CI 等价命令本机留证（无托管 CI 实跑）；M5-7/G0-B 待开始 |
