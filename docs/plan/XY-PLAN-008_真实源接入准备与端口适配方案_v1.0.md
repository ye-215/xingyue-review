# XY-PLAN-008：真实源接入准备与端口适配实施方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-008 |
| 版本 | v1.0 |
| 日期 | 2026-12-25 |
| 状态 | **已确认执行（2026-12-25）**：D1/D2/D3 已采纳；**P1、P2、P2b、P3、P4 已实现并通过测试**（P1/P2 见 `XY-IMPL-027`，P2b 见 `XY-IMPL-028`，P3 见 `XY-IMPL-029`，P4 见 `XY-IMPL-030`）；本专项全部阶段完成 |
| 性质 | 横切专项计划（不占 VS 编号；承接 `XY-PLAN-006` VS-16～VS-21 完成后的下一项「真实源接入准备」） |
| 上位依据 | 直接/间接约束清单见 §0.1（`XY-ARCH-010` 为主要直接依据） |
| 现状基线 | 新基线五 crate **171** 测试 / 根 workspace **309** / 切片 **16**；`app.slint=686`（P1/P2 见 `XY-IMPL-027`，P2b 见 `XY-IMPL-028`，P3 见 `XY-IMPL-029`，P4 见 `XY-IMPL-030`，2026-12-25）；Platform 生产适配器已启用 `QuickJsEvaluator`、真实词典执行器 `RealDictionaryExecutor` 与真实订阅抓取 `RealFeedFetch`；Host 双轨发现（有启用真实源只走真实适配器，否则夹具）、正文三路路由（本地/夹具/在线）、词典 `fixture://dict`/真实与订阅 `fixture://`/真实双轨已接入切片并完成本地回环 + P3 桌面 UI 实测；真实外网、自签证书与 Windows/Android 实机未验证；UI 主线程同步调用在线路径的异步化边界见 `XY-IMPL-029 §8` 与 `XY-IMPL-030 §6` |

---

## 0. 摘要与结论

1. **不重写旧引擎**：沿用旧 `xy-source::SourceEngine`（搜索/发现/详情/目录/正文、替换净化、JS 钩子、`search_batch` 并发与单源超时）与 `xy-rule`/`xy-js`/`xy-net`，只在 `xy-reader-platform` 增加端口适配器，由 Host 注入；Core/Feature/UI 不接触旧类型。
2. **先补契约再接线**：当前 `BookDiscoveryPort` 缺来源上下文、无取消/超时上下文、无结构化失败与部分成功聚合、`fetch_chapters` 只收 `book_url`（多源会串目录）；不先修这些，直接把旧引擎塞进端口会产生错误边界与无法定位的失败。
3. **简化首期路线**：先接**无 JS 的 HTTP + HTML/JSON 规则主链**（`SourceEngine::with_fetcher(engine, None)`，规则内 `@js:` 返回结构化 `Script/Unsupported`），用旧引擎已有的 `HttpFetcher` 注入本地 mock 完成零外网测试；JS（`QuickJsEvaluator`）作为独立小步在 P2b 打开，避免首期同时引入网络与 JS 运行时风险。
4. **双轨保旧**：`fixture://` 书源与无真实源时继续走现有夹具，`HostFixtureOptions`/既有测试不受影响；真实适配器只接管非夹具且已启用的书源，失败显式返回，不静默空结果。
5. **下一步入口**：P1/P2/P2b/P3/P4 已全部完成；本专项收口，后续 1.0 发布收口按 `XY-PLAN-009` 由用户确认启动时机（需先处理 UI 主线程同步调用在线路径边界）；每阶段独立测试与文档同步。

---

### 0.1 约束文档清单（直接 / 间接）

**直接约束（实施时必须逐条对照）**

| 文档 | 直接约束点 |
|---|---|
| `XY-ARCH-010 v1.0` | §2 分层与依赖方向（旧引擎只在 Platform/Data 适配、Core 不感知 HTTP/JS）；§3 生命周期与主流程（失败不破坏已存在源、目录空不冒充成功、正文 raw cache 不被净化改写）；§4.3 JS 沙箱边界；§5 错误分类/重试/部分成功；§6 并发取消与线程边界；§9 迁移路线（先立适配层、收口仓储、再抓取与 JS 池、兼容语料与失败注入） |
| `XY-SPEC-003 v1.4` | §2.12 新基线 Core 端口/用例/Data 内部端口契约：`BookDiscoveryPort` 签名与 `ReadingError` 变更必须同步登记；UI 契约不变 |
| `XY-ARCH-005 v1.2` | 端口归属（`BookDiscoveryPort` 在 Core、`ChapterSourceAdapter` 在 Data、`DictionaryRuleExecutor` 在 Data 内部）、Feature 边界与数据归属 |
| `XY-ARCH-009 v1.0` | 平台能力矩阵与降级：网络/规则引擎/JS 未在目标平台验证前不得标 ✅；缺失能力显式 `Unsupported`/可读失败，不暴露死入口；Feature/Core 不写 `cfg` |
| `XY-ARCH-011 v1.0` | 线程/取消/背压/错误/状态一致性/日志诊断/安全底线：UI 主线程禁止网络/JS/长事务；取消不写错误缓存；诊断只存截断摘要，不含正文/Cookie/Token；用户数据失败时保留旧值 |
| `XY-ARCH-007 v1.2` | 目录组织与模块划分：新增 `xy-reader-platform/src/source_bridge/` 与 `xy-reader-core/src/search/source_failure.rs` 等文件须按分层/业务域命名；不按 VS 编号建生产目录 |
| `XY-ENG-002 v1.0` | §2.2 依赖矩阵（`platform → data` 仅实现端口；禁止 `data → platform`；Core 依赖白名单；旧 `xy-*` 只允许 Platform/Data 适配并登记 allowlist 与退出条件）；§3 纯度；§5 规模告警；§7 棘轮 |
| `XY-ENG-001 v1.0` | 文件/类型/命名规范、错误与测试命名 |
| `XY-SPEC-004 v0.1` | 搜索/详情/目录/正文/换源等功能验收口径：失败可区分、保留旧数据、不空列表冒充成功 |
| `XY-PLAN-006 v1.1` | 横切待办口径：`VS-16～VS-21` 已完成、不新增 VS 编号；本专项不改变既有切片范围 |

**间接约束（影响设计取舍与文档同步）**

| 文档 | 间接约束点 |
|---|---|
| `XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ADR-0010` | 分层/共享边界与 `platform → data` 口径来源；旧 `xy-*` 迁移期定位 |
| `XY-DESIGN-004 v1.2` | 主路径 B（搜索/详情/加书架/换源）与 A/C 的页面流程；P1/P2 不改 UI，P3 才按既有页面补提示 |
| `XY-ARCH-008`、`XY-DESIGN-005/006` | 仅 P3 涉及 UI 时生效：不新增 Route、不破坏 `app.slint` 冻结上限与主题 token；P1/P2 不改 UI |
| `XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1` | schema v11 与事务/备份不变量：本专项不新增表/迁移；章节 options 不改列（见 §5.2） |
| `XY-SPEC-001 v0.7` | 领域数据模型术语、`source_key`/`book_url`/`chapter.url` 字段语义参照 |
| `XY-COMPAT-001 v0.4`、`XY-ADR-0008 v1.0`、`XY-SPEC-005 v0.1` | Legado 兼容层语义以旧 `xy-*` 为迁移来源；XY-IR 方向已接受但未实施，本专项不偷跑 XY-IR |
| `XY-ARCH-006 v1.0`、`XY-IMPL-001` | 阅读续读/章节 raw cache 与进度不变量，正文适配失败不得污染缓存或进度 |
| `XY-OVERVIEW-001 v1.7`、`README.md`、`00-项目文档总索引.md v4.42` | 状态快照与文档地图同步要求 |

### 0.2 本次复核修订（2026-12-25）

1. **错误修正**：§5.1 原写 `Text=0/Audio=1/Video=2/Image=3/Other=4` 与 `BookSourceType::from_legado_code` 实际映射不符，已改为 `Text=0/Audio=1/Image=2/Video=3/Other(含 Rss)=4`。
2. **错误修正（raw_json）**：§5.1 原写 `raw_json="{}"`，会导致 `source_json` 返回空对象；改为空串触发旧结构字段重建。
3. **歧义消除（D2）**：`DataError::Source(String)` 被探索/本地 TXT/测试等多处使用，直接改成 `Source(SourceFailure)` 会无谓扩大改动且破坏既有语义；改为**保留 `Source(String)`**、新增 **`DataError::SourceFailure(SourceFailure)`**（`into_reading_error` 映射为 `ReadingError::SourceFailed`；`ChapterContentService` 不再把该类错误压成 `ContentUnavailable`）。
4. **歧义消除（D1）**：明确 `search_books` 一律返回 `Ok(SearchBooksResult)`（`items` 空且 `failures` 非空 = 全部失败），仅仓储/输入等基础错误返回 `Err`；Feature 层在 items 为空且有 failures 时映射为 `Error`（P3 再细分部分失败提示）。
5. **歧义消除（取消传播）**：`SourceCancel` 采用 `Arc<AtomicBool> + 监听回调`（`on_cancel`），适配层注册回调同步置位旧 `CancelToken`，避免轮询线程；子任务使用 `child()` 隔离单源超时。
6. **补充约定**：`source_key` 在全链路统一为 `BookSource.source_url`；`search_books` 固定 `page=1`；`detail_key` 为适配器自持 JSON 数组字符串；`fetch_chapters` 的 `toc_url` 为 `None` 时回退 `book_url`；`book_url_pattern` 非法正则映射为 `Rule` 失败（field=`bookUrlPattern`）。
7. **依赖与验收**：P1 同步收紧 `apps/reader-slice → xy-reader-data` 直接依赖（改由 `xy-reader-host` 重导出），并按 `XY-ENG-002` 记录旧引擎 Platform 依赖 allowlist 与退出条件（P2 起生效）。

---

## 1. 现状盘点（代码事实，2026-12-25）

### 1.1 新基线当前接线

| 位置 | 现状 | 与真实源接入的关系 |
|---|---|---|
| `crates/xy-reader-core/src/search/ports/book_discovery_port.rs` | `BookDiscoveryPort { search_books(&self, query), load_book_detail(&self, detail_key), fetch_chapters(&self, book_url), resolve_book_url(&self, url) }`，全部返回 `ReadingError` | 无来源/取消/超时上下文；`fetch_chapters` 只拿 `book_url`；搜索只能全量成功或整体报错，无每源失败聚合 |
| `crates/xy-reader-data/src/search/discovery_fixture.rs` | `FixtureBookDiscovery`：静态 3 本示例书，`detail_key` 为固定字符串 | 真实源接入后作为夹具分支保留；Host 目前无条件 `Arc::new(FixtureBookDiscovery::new())`（`bootstrap.rs`） |
| `crates/xy-reader-data/src/reader/source/chapter_source_adapter.rs` | `ChapterSourceAdapter::fetch_text(&Book, &Chapter) -> Result<String, DataError>` | 已有 `book.source_key`/`book.book_url`/`chapter.url` 可用；但 `DataError::Source(String)` 是扁平字符串，缺结构化上下文 |
| `crates/xy-reader-data/src/reader/source/routing_source.rs` | `RoutingChapterSourceAdapter` 只按单一 `source_key` 在 primary/fallback 间二选一 | 联网后需要本地 TXT / 夹具 / 在线源三类路由，二选一不足 |
| `crates/xy-reader-host/src/bootstrap.rs` | 注入 `FixtureBookDiscovery`、`FixtureDictionaryExecutor`、`FixtureExploreSource`、`FixtureFeedFetch` | 真实源/词典/发现的注入点集中在 `assemble`，适合按端口替换，不改 Feature/UI |
| `crates/xy-reader-core/src/error.rs` | `ReadingError`：`BookNotFound`/`ChapterNotFound`/`EmptyBook`/`ContentUnavailable`/`LayoutFailed`/`InvalidInput`/`Storage`/`Subscription*`/`RuleFailed{failures}` | 缺 `Network/Timeout/Parse/Rule/Script/Cancelled/Unsupported` 分类，无法按 `XY-ARCH-010 §5.1` 给阶段/字段/规则/来源上下文 |
| `crates/xy-reader-core/src/library/usecases/update_catalog.rs` | `fetch_chapters(&book.book_url)`，未传 `book.source_key`/`book.toc_url` | 多源同 URL 会命中错误来源；真实目录也无法利用已知 `toc_url` |
| `crates/xy-reader-core/src/search/usecases/add_book_by_url.rs` | `resolve_book_url(url)` 一次返回 `BookDetail`（含目录） | 真实实现需按 URL 匹配书源后再抓详情+目录 |
| `crates/xy-reader-data/src/dictionary/dictionary_rule_executor.rs` | `DictionaryRuleExecutor::execute(&DictRule, query) -> Result<Option<DictionaryMatch>, String>`；`FixtureDictionaryExecutor` 仅 `fixture://dict` | 端口形态可复用，真实网络词典放二期；错误需从 `String` 升级为结构化失败（或保留 `RuleFailed` 映射） |
| `apps/reader-slice/src/fixtures/sample_source.rs` | `SampleSource` 为 UI 壳内夹具，生成假正文 | 真实书正文接入后应由 Host/Platform 注入在线适配器，夹具仅保留给示例/开发；`apps/reader-slice` 目前直接依赖 `xy-reader-data` 仅为引入 `ChapterSourceAdapter`/`DataError`（可经 Host 重导出收紧） |

### 1.2 旧引擎可复用能力（不重写）

| 旧 crate | 可复用能力 | 适配时要处理的差异 |
|---|---|---|
| `xy-domain` | `BookSource`（Legado 映射 + `raw_json`）、`Book`/`Chapter`、`SearchItem`、`CancelToken`、`JsEvaluator`、`XyError`（`Network/Rule/Script/Parse/Storage/Platform/Quota/Cancelled`，含 `stage/field/rule/response_snippet≤2048`） | 旧类型不得进入 Core/Feature/UI；只在 Platform 适配层内转换 |
| `xy-net` | `HttpClient`（rustls、重定向、字符集、超时、重试、Cookie）、`resolve_url`、`decode_bytes` | 默认同步阻塞；适配器需按 `XY-ARCH-010 §6` 放受控工作线程并支持取消/超时；测试用 `HttpFetcher` 注入，不触网 |
| `xy-source` | `SourceEngine::{search, search_keys, search_with_fallback, explore, detail, toc, content}`、`search_batch`（并发上限、单源超时、父取消传播、按源错误保留、按 `book_url` 合并去重）、`parse_explore_entries`、`HttpFetcher` trait、`ContentCache` trait | `SourceEngine` 需要旧 `BookSource`；`toc()` 返回 `chapters` + 一一对应的 `chapter_options`，新 `ChapterDraft` 只存 `url/title/is_volume`，需保留 options（见 §5.2） |
| `xy-rule` | Legado 规则子集（CSS/XPath/JSONPath/模板/正则/JS 钩子） | 规则内 `@js:` 在未装 `QuickJsEvaluator` 时失败；需转成结构化 `Script`/`Unsupported`，不得崩溃或静默空结果 |
| `xy-js` | `QuickJsEvaluator`（每次独立运行时、3s 默认超时、64MB 默认内存上限、取消检查）、`install_js_hook` | P2b 已直接依赖并接入 `production_engine`；零外网测试覆盖 `@js:` 成功/异常→`Script`/短注入超时/取消；真实站点脚本仍留 P3 |

### 1.3 阻塞缺口清单

| 编号 | 缺口 | 影响 | 解决落位 |
|---|---|---|---|
| G1 | 发现端口无来源上下文与取消/超时 | 不能实现「离开页面取消」「单源超时」与多源并发 | Core 端口改造（P1） |
| G2 | `fetch_chapters(book_url)` 不带 `source_key`/`toc_url` | 多源目录串源；真实目录只能重新猜源 | Core 端口改造（P1）+ 调用点同步 |
| G3 | 搜索无部分成功/每源错误结构 | 一个坏源拖垮整体或静默丢源 | Core 结果模型 `SearchBooksResult`（P1）+ Feature/UI 后续提示（P3） |
| G4 | `ReadingError` / `DataError` 无网络/规则/脚本/超时/取消/不支持分类与诊断上下文 | 无法按 `XY-ARCH-010 §5.1` 给可定位错误，UI 只能显示扁平字符串 | Core 错误模型（P1）、Data 映射（P1） |
| G5 | 无旧 `xy_domain::BookSource` 转换器 | 旧 `SourceEngine` 不能直接读取新 `BookSource` | Platform 适配器 `mapping`（P2） |
| G6 | 无真实发现/正文适配器与 Host 双轨路由 | `FixtureBookDiscovery`/`SampleSource` 无法被真实源替换 | Platform 适配器 + Host 注入（P2/P3） |
| G7 | 无 JS 引擎与网络失败注入基线 | 打开 JS 后无法证明超时/取消/崩溃边界 | P2b（JS）与 §7 失败注入矩阵 |

---

## 2. 范围与非目标

**本轮及后续阶段范围**
- 补 Core 端口/错误契约，使真实源可定位可取消可超时；
- 在 Platform 适配旧 `xy-source` 实现 `BookDiscoveryPort` 与 `ChapterSourceAdapter`（P2 首期无 JS；P2b 起生产路径注入 `QuickJsEvaluator`）；
- Host 注入真实适配器并保留夹具双轨，先覆盖搜索 → 详情 → 目录 → 正文主链；
- 用本地 mock `HttpFetcher` 做离线单测/失败注入；真实网络只做手动冒烟，不纳入自动测试；
- 词典执行器与订阅抓取的真实接入在 P4 列项，不混入首期代码。

**非目标**
- 不重写旧引擎、不落地 XY-IR（仍按 `XY-ADR-0008` 另立决策）；
- 不做源登录/验证码/Cookie 持久化、规则调试器、WebDAV、插件市场；
- 不做 Android 新壳 JS 引擎选型、不做 Windows 实机网络验证；
- 不改变现有 VS-16～VS-21 功能口径，不新增数据库表/迁移。

---

## 3. 分层与依赖边界

```text
Core  xy-reader-core
  - 新增 SourceRequestContext（取消句柄/超时预算）、SourceFailure/SourceErrorKind、
    SearchBooksResult、ReadingError::SourceFailed；修改 BookDiscoveryPort 签名
  - 不依赖旧 crate、不出现 XyError/CancelToken/BookSource(旧)/HTTP/JS 类型

Data  xy-reader-data
  - DataError 增加结构化 Source 失败承载；ChapterSourceAdapter 沿用
  - 不依赖 Platform/旧引擎

Platform  xy-reader-platform（新增 source_bridge/ 模块）
  - 唯一允许依赖旧 xy-domain/xy-net/xy-rule/xy-source/xy-js（xy-js 自 P2b 起）的新基线 crate
  - LegacySourceDiscovery 实现 Core BookDiscoveryPort；LegacyChapterSource 实现 Data ChapterSourceAdapter
  - 所有旧类型在该模块内转换，不外泄

Host  xy-reader-host
  - 组装 SourceEngine（默认 HttpClient，不装 JS 首期），注入 LegacySourceDiscovery；
    保留 FixtureBookDiscovery 作为 fixture:// 分支；正文路由扩展为 本地TXT / 夹具 / 在线 三类
  - 不写规则解析；只在构造与分支选择上做编排

Feature / UI
  - 只消费 Core 端口结果与结构化错误；P3 才补「部分源失败」提示与重试交互
  - 不感知旧引擎、不出现 cfg(target_os) 或平台错误类型
```

**依赖门禁说明**：`XY-ENG-002 §2.2` 允许 Platform 在过渡期包装旧引擎；需在门禁 allowlist 登记 `xy-reader-platform -> {xy-domain, xy-net, xy-source, xy-js}` 直接依赖（`xy-source` 传递链接 `xy-rule`，Platform 源码不直接 import `xy-rule`；`xy-js` 自 P2b 起直接依赖），附退出条件：XY-IR/新执行引擎落地后移除旧引擎依赖。Core/Data/Feature/Host/App 不得新增到旧 `xy-*` 的边；Host 通过 Platform 构造适配器，不直接依赖旧引擎类型。

**关于 `apps/reader-slice` 的收紧**：当前 `apps/reader-slice/Cargo.toml` 直接依赖 `xy-reader-data`（仅 `fixtures/sample_source.rs` 用 `ChapterSourceAdapter`/`DataError`）。建议在 P1 顺手由 `xy-reader-host` 重导出这两个类型（或提供 `SampleChapterSource` 工厂），删除 app 对 Data 的直接依赖，使 `XY-ENG-002` 的 app→data 禁止边清零；这是独立小改，可先于真实源适配提交。

---

## 4. 接口契约调整（草案，待用户确认）

### 4.1 取消与超时上下文（Core 自有无依赖类型）

```rust
// xy_reader_core::search::SourceRequestContext
#[derive(Clone, Default)]
pub struct SourceCancel { /* Arc<AtomicBool> + 父标记 */ }
impl SourceCancel {
    pub fn new() -> Self;
    pub fn cancel(&self);
    pub fn is_cancelled(&self) -> bool;
    pub fn child(&self) -> Self; // 父取消传播，子取消不影响父
    pub fn on_cancel(&self, listener: Box<dyn Fn() + Send + Sync>); // 已取消则立即调用；适配层用它同步置位旧 CancelToken
}

#[derive(Clone)]
pub struct SourceRequestContext {
    pub cancel: SourceCancel,
    pub timeout_ms: u64, // 0 = 使用引擎默认（首期 30_000ms，与旧编排器一致）
}
```

- Core 不依赖 `xy_domain::CancelToken`；适配层通过 `on_cancel` 把 `SourceCancel` 映射为旧 `CancelToken`（主令牌+每任务 child，超时/取消时置位），无需轮询线程。
- 取消不写错误缓存、不进 toast 报错；`Cancelled` 以专门 `SourceErrorKind::Cancelled` 返回，Feature 静默结束/保留旧内容。
- 旧 `SearchBatchOptions` 的单源超时 30s 与并发上限 4 作为适配器默认值，可配置但不取消上限。

### 4.2 结构化失败（Core）

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceErrorKind {
    Network, Timeout, Parse, Rule, Script, Cancelled, Unsupported, Platform,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFailure {
    pub kind: SourceErrorKind,
    pub stage: String,              // search/explore/detail/toc/content/dictionary/...
    pub field: Option<String>,      // 规则字段，如 bookList/chapterList/content
    pub rule: Option<String>,       // 触发规则文本（截断）
    pub source_key: String,         // 新基线 source_url（与 Book.source_key 一致）
    pub source_name: String,
    pub request: Option<String>,    // 脱敏 URL（不含 Cookie/Token；可截断）
    pub message: String,            // 可读摘要，不直接拼给用户
    pub retryable: bool,
    pub timed_out: bool,
    pub response_snippet: Option<String>, // ≤2048 字符，已按 XY-ARCH-010 §4.3 截断
}

pub enum ReadingError {
    // ...既有变体不变...
    #[error("source failed: {failure}")]
    SourceFailed { failure: SourceFailure },
}
```

- 旧 `XyError` 映射表：`Network`→`Network`（或 `Timeout` 若 `timed_out`/timeout 文案）、`Rule`→`Rule`、`Script`→`Script`、`Parse`→`Parse`、`Cancelled`→`Cancelled`、`Platform/Quota`→`Platform`、`Storage`→`ReadingError::Storage`/`DataError::Storage`；JS 未安装导致脚本失败归 `Script`（message 注明执行器未接入），不支持的类型归 `Unsupported`。
- `ReadingError` 现有引用集中在 Feature/Host/App（`grep` 共 17 行 `ReadingError::` 构造/模式匹配，其中仅 `DictionaryFeature` 一处 `match`），扩展变体影响小；UI 既有 `Display` 路径可读，P3 再补分类展示与重试按钮，不把 `response_snippet` 直接展示给用户（只进日志/诊断计数）。
- `DataError` 保留现有 `Source(String)`（探索/本地 TXT/测试在用），**新增 `SourceFailure(SourceFailure)`**；`into_reading_error` 将其映射为 `ReadingError::SourceFailed { failure }`，`ChapterContentService` 同样保留该变体不再压成 `ContentUnavailable`。

### 4.3 发现端口（Core）

```rust
pub struct SearchBooksResult {
    pub items: Vec<BookSearchResult>,
    pub failures: Vec<SourceFailure>, // 每源失败摘要；items 可为部分成功
}

pub trait BookDiscoveryPort: Send + Sync {
    fn search_books(&self, query: &str, ctx: &SourceRequestContext)
        -> Result<SearchBooksResult, ReadingError>;
    /// detail_key 为适配器自持的不透明键；Core/UI 不得解析
    fn load_book_detail(&self, detail_key: &str, ctx: &SourceRequestContext)
        -> Result<BookDetail, ReadingError>;
    /// 改为按来源+书 URL 取目录，toc_url 已知时直接使用
    fn fetch_chapters(&self, source_key: &str, book_url: &str, toc_url: Option<&str>, ctx: &SourceRequestContext)
        -> Result<Vec<ChapterDraft>, ReadingError>;
    fn resolve_book_url(&self, url: &str, ctx: &SourceRequestContext)
        -> Result<BookDetail, ReadingError>;
}
```

**调用点同步清单**：`SearchBooks`、`LoadBookDetail`、`UpdateCatalog`（传 `book.source_key`/`book.toc_url`）、`AddBookByUrl`、`FindBookSourceCandidates`、`SwitchBookSource`（传 `detail.source_key`/`detail.toc_url`）、Feature 层的 Binder 调用与 `ScriptedDiscovery`/`FixtureBookDiscovery` 测试替身（约 3 处实现、若干 Host 测试）。`search_books` 语义（已定）：**一律返回 `Ok(SearchBooksResult)`**；`items` 空且 `failures` 非空表示全部源失败，由 Feature 判断为 `Error`（P3 再区分部分失败提示）；仅仓储/输入等基础错误返回 `Err`。固定 `page=1`；`source_key` 一律等于 `BookSource.source_url`；`detail_key` 为适配器自持的不透明 JSON 数组 `[source_id, book_url]` 字符串。

### 4.4 章节正文端口与词典执行器

- `ChapterSourceAdapter::fetch_text(&Book, &Chapter)` 签名保持不变（已有来源键与章节 URL，无需额外上下文；超时/取消由适配器内部按请求默认预算处理，后续如有页面级取消再扩参）。
- `DataError` **新增 `SourceFailure(SourceFailure)`**，保留既有 `Source(String)`；`into_reading_error` 将 `DataError::SourceFailure(f)` 映射为 `ReadingError::SourceFailed { failure: f }`；`ChapterContentService` 对 `DataError::SourceFailure` 保留该分类（不再压成 `ContentUnavailable`），且失败不写缓存；`Storage` 可继续映射为 `ReadingError::Storage`；`Source(String)`/`Blob(String)` 保持原 `ContentUnavailable` 语义。
- `DictionaryRuleExecutor` 保持签名；P4 实施时保留 `Err(String)`，在 Platform 内部先把失败映射为结构化 `SourceFailure` 再压成单句可读原因，由 `DefaultDictionaryRepository` 收集为 `RuleFailed`；不新增 Core 类型，`FixtureDictionaryExecutor` 原样保留。

### 4.5 不变量

1. Core 不出现旧 `xy-*` 类型/依赖、`std::net`/`reqwest`/`rusqlite`/`slint`/`cfg`。
2. 网络与 JS 不在 UI 主线程执行；并发通过旧 `search_batch` 或 Platform 工作池，UI 不建线程。
3. `response_snippet`/规则文本仅用于诊断摘要，不得超过 2048 字符；URL 脱敏、不写 Cookie/Token/正文全文。
4. 用户权威数据（书源/书架/进度/书签/规则）不被失败请求修改；目录更新/换源失败保留原目录与原来源；正文失败不写缓存。
5. 清缓存不删书源/规则/书架；替换净化仍只作用于展示链，不改 raw cache。

---

## 5. 适配器设计（Platform `source_bridge/`）

建议新增目录（P2）：

```text
crates/xy-reader-platform/src/source_bridge/
├── mod.rs          # 导出 LegacySourceDiscovery / LegacyChapterSource / 路由器
├── mapping.rs      # 新 BookSource -> 旧 xy_domain::BookSource；detail_key 编解码
├── errors.rs       # XyError -> SourceFailure；XyError -> DataError；超时/取消判定
├── discovery.rs    # impl BookDiscoveryPort：搜索聚合、详情+目录、URL 解析
└── chapter.rs      # impl ChapterSourceAdapter：按 source_key 取正文
```

### 5.1 书源转换（`mapping.rs`）

| 新 `xy_reader_core::BookSource` | 旧 `xy_domain::BookSource` | 说明 |
|---|---|---|
| `source_url` | `url` | `source_key` 统一使用 `source_url` |
| `name` / `source_type`（转 Legado 数值映射）/ `is_enabled` / `is_explore_enabled` / `is_cookie_jar_enabled` / `manual_order` / `weight` / `last_update_at` / `respond_time_ms` | 同名语义字段 | 以 `BookSourceType::from_legado_code` 为准反向映射：Text=0、Audio=1、Image=2、Video=3、Other=4（Rss 落 Other=4；避免与 Audio/Image/Video 顺序混淆） |
| `book_url_pattern` / `explore_url` / `search_url` | `Option<String>`（空串→None） | 规则匹配仅在旧引擎使用 |
| `rule_search_json` / `rule_explore_json` / `rule_book_info_json` / `rule_toc_json` / `rule_content_json` | 字符串字段（None→`""`） | 旧 `rules.rs` 直接解析 JSON 字段 |
| `header_json` | `header_json`（None→`""`） | 额外 `extra_json`/`variable_comment` 暂不映射（旧结构无对应字段），在适配器注释登记 |
| `js_lib` / `js_lib_enabled` | `js_lib`（P2b 起随 `js_lib_enabled` 决定是否注入） | P2 无 JS 时仅保留；P2b 起启用时执行 |
| — | `raw_json` | 设为**空串**（不是 `"{}"`）：`xy_source::context::source_json` 在 `raw_json` 为空时会按旧结构字段重建 Legado 风格 JSON；若设 `"{}"` 会被解析成空对象导致 JS 侧 `source` 丢失全部字段。P2b 仍保持空串，由 `source_json` 按旧结构字段重建 |
| `comment` / `concurrent_rate` | `comment` / 无 | 并发速率首期用全局上限，不按源细分 |

- 转换纯函数 `to_legacy_source(source: &BookSource) -> Result<LegacyBookSource, SourceFailure>`，输入不完整（空 URL/空 name/非法类型）返回 `InvalidInput`/`Unsupported`，不 panic。
- `detail_key` 建议编码为 `serde_json::to_string(&[source_id, book_url])` 的 JSON 数组字符串（适配器自持不透明格式，避免 URL 中分隔符歧义）；解析失败返回 `ReadingError::InvalidInput("detail_key 无效")`。`BookDetail.source_key = source.source_url`，`source_id = Some(source.id)`。

### 5.2 发现适配器 `LegacySourceDiscovery`

持有 `Arc<dyn BookSourceRepository>`、`Arc<SourceEngine>`（首期通过 `with_fetcher` 注入固定/真实 fetcher），以及默认 `SourceRequestContext` 配置（并发 4、单源超时 30s）：

1. **`search_books(query, ctx)`**
   - 从 `list_sources()` 过滤 `is_enabled && source_type == Text && !source_url.starts_with("fixture://")`；无可用源时返回 `Ok(SearchBooksResult { items: vec![], failures: vec![] })`（或由 Host 路由到夹具，见 §5.5）。
   - 转旧 `BookSource` 列表，调用 `engine.search_batch(sources, query, 1, &SearchBatchOptions { max_concurrency: 4, per_source_timeout: ctx.timeout_ms or 30s, explore_fallback: true, .. }, legacy_cancel)`；父取消则立即返回 `Cancelled`。
   - 将 `SearchBatchOutcome.sources[*]` 的失败映射为 `SourceFailure`（带 source_key/source_name/error 的 stage/field/rule/snippet）；`items` 转为 `BookSearchResult { detail_key, source_key, name, author, source_name, book_type: "text", cover_url, intro }`；`source_key=source_url`；结果按源输入顺序合并去重沿用旧编排器，再按 `XY-SPEC` 业务需要截断上限（旧 `SEARCH_RESULT_LIMIT` 100 留在引擎侧）。
   - 全部源失败：仍返回 `Ok(SearchBooksResult { items: [], failures })`；仅当基础调用/仓储失败时 `Err(Storage/...)`。UI 在 P3 根据 failures 提示「部分源失败/全部源失败」。
2. **`load_book_detail(detail_key, ctx)`**
   - 解出 `(source_id, book_url)` → `get_source(source_id)`（不存在/停用 → `BookNotFound`/`InvalidInput`）。
   - `engine.detail(source, book_url, cancel)` 得 `DetailOutcome`；再 `engine.toc(source, book_url, Some(&detail.toc_url), cancel)` 得目录；合并 `BookDetail { detail_key, source_id: Some(source.id), source_key: source.source_url, source_name, book_url: detail.book.book_url, toc_url: detail.toc_url, name: detail.book.name, author, book_type: "text", cover_url: detail.cover_url, intro: detail.book.intro, chapters }`。
   - 目录解析失败：按 `XY-ARCH-010 §3.3` 不用空列表冒充成功，返回 `SourceFailed`（可带 `chapters: []` 但需区分错误）。
3. **`fetch_chapters(source_key, book_url, toc_url, ctx)`**
   - 通过 `list_sources()` 找到 `source_url == source_key` 且启用的源（避免为查源再暴露额外端口）；找不到 → `BookNotFound/InvalidInput`。
   - 调 `engine.toc(source, book_url, toc_url, cancel)`；目录空由旧引擎返回 `Rule` 错误（`chapterList`）。
   - **章节 options 保留**：旧 `TocOutcome.chapter_options` 与新 `ChapterDraft` 不对应。首期方案：若某章 `chapter_options[i]` 为 `Some(obj)` 且非空，把 `ChapterDraft.url` 写为 `format!("{url},{}", obj)`（与旧 `split_url_and_options` 的 `,{json}` 语法一致，`engine.content` 可直接解析）；`None`/空对象保持纯 URL。此约定写入适配器注释与 `XY-SPEC-003` 注记，不改数据库表；后续如认为 URL 列不宜含 options，再单独评估新增字段迁移。
4. **`resolve_book_url(url, ctx)`**
   - 遍历启用且非夹具源：`book_url_pattern` 非空且正则匹配 `url` 的源优先；`book_url_pattern` 非法正则记录 `SourceFailure { kind: Rule, stage: "resolve", field: Some("bookUrlPattern"), rule: Some(pattern) }` 并跳过该源（不静默当作未匹配）；其余按输入顺序尝试 `engine.detail` 直到成功；全部失败返回 `SourceFailed`（优先返回 pattern 配置错误，否则汇总最后错误上下文），不返回假的示例书。
   - 成功后与 `load_book_detail` 共用详情+目录拼装逻辑。

### 5.3 正文适配器 `LegacyChapterSource`

- 持有同一 `Arc<dyn BookSourceRepository>` 与 `Arc<SourceEngine>`；`fetch_text(book, chapter)`：
  1. 若 `book.source_key.starts_with("fixture://")` 或 `book.source_key == "sample"` 等夹具键，由上层路由器转夹具，不进入本适配器；
  2. 按 `book.source_key` 找启用源，转旧书源；构造默认取消/超时上下文（默认 30s；后续可扩展页面取消）；
  3. 调 `engine.content(source, &book.book_url, &chapter.url, &chapter.title, None, cancel)`（`chapter.url` 可能带 `,{options}`，由旧引擎解析）；
  4. 成功后返回 `outcome.content`（已由旧引擎清洗与 50 字校验）；失败映射为 `DataError::Source(SourceFailure)`（P1 新变体），保留 `stage/field/rule` 与 `retryable`。
- **缓存职责**：新基线 `ChapterContentService` 已有 raw cache；旧 `SourceEngine::with_cache` 首期不挂接（避免双重缓存与 key 语义冲突），由新基线缓存层负责读写与净化不改 raw cache；后续压测后如需引擎内缓存再评估。
- **双轨路由**：建议在 Host 用新组合适配器（或扩展 `RoutingChapterSourceAdapter` 为多分支）：
  - `LOCAL_TXT_SOURCE_KEY` → `LocalTxtFileSource`（现有）
  - `fixture://*` / 显式示例 `source_key` → 现有 `SampleSource`（app 传入）
  - 其他 → `LegacyChapterSource`（P2 后由 Platform 注入）
  这样老示例书、单元测试与真实源可共存；不要求 app 壳改 import 逻辑。

### 5.4 词典执行器与订阅抓取（P4，已完成）

- `DictionaryRuleExecutor` 注入点位于 `DefaultDictionaryRepository::new(rule_repo, executor)`。P4 在 Platform 新增 `source_bridge/dict.rs::RealDictionaryExecutor`：`url_rule` 为 `http(s)://` 查词 URL 模板（支持 `{q}`/`{{q}}`/`{{key}}`，查询词经旧 `xy_source::java_url_encode` 编码），`show_rule` 经旧 `xy-rule::eval_string` 求值（`@js:` 由 `xy_js::install_js_hook` + QuickJS 执行；为空时取响应正文纯文本）；失败压成单句可读原因、不输出 snippet/规则/请求。
- Host 新增 `dictionary_router.rs::CompositeDictionaryExecutor`：`url_rule == "fixture://dict"` 走 `FixtureDictionaryExecutor`（无网络示例词路径），其余规则走真实执行器；初始化失败记 `HostError::Source`。
- Host 新增 `feed_router.rs::CompositeFeedFetch`：`source_url` 以 `fixture://` 开头走 `FixtureFeedFetch`，其余走 Platform `source_bridge/feed.rs::RealFeedFetch`（旧 `xy-net` HTTP + `xy_net::parse_feed` 解析 RSS 2.0/Atom 1.0/RDF，映射 `FeedArticleDraft`）。真实订阅失败返回 `ReadingError::SourceFailed`，不回落夹具；`RefreshSubscription` 失败时保留旧条目/已读/进度并以 `user_message()` 记录友好状态。
- 实际差异：`RealFeedFetch` 暂未映射 `enclosure`/`media:*`（`cover_url`/`media_url=None`）；真实词典与订阅的 UI 调用仍同步（继承 `XY-IMPL-029 §8` 边界）；`RealDictionaryExecutor` 沿用 `Err(String)` 签名（见 §4.4）。

### 5.5 双轨路由（发现）

建议在 Host 增加 `CompositeBookDiscovery`（Data/Host 层组合，不依赖旧引擎）或由 `LegacySourceDiscovery` 内部判断：
- 若库中存在启用且非 `fixture://` 的文本源 → 走真实适配器；否则/或搜索无结果时退回 `FixtureBookDiscovery`；
- **推荐明确前置判断而非自动回退**：有真实源时只走真实适配器（失败如实提示，不混入示例书）；无真实源时走夹具保持 VS-16～VS-21 演示与测试。`HostFixtureOptions` 保持现有 `seed_sample_source` 语义（种子源 `fixture://xingyue` 不触发真实网络）。

---

## 6. 分阶段实施计划

> 每个阶段结束：`cargo fmt --all --check`、五 crate 测试与根 workspace/slice 测试通过、更新对应文档与实现记录；不一次性打开全部能力。

| 阶段 | 内容 | 主要文件 | 退出标准 |
|---|---|---|---|
| **P0 文档与契约确认** | 用户确认 §8 三项决策并按推荐执行（D1 直接改签名 / D2 新增 `ReadingError::SourceFailed` + `DataError::SourceFailure` / D3 首期无 JS）；复核并修订本文 §0.1/§0.2；契约落地后同步 `XY-SPEC-003`、`XY-ARCH-005/007/010`、`XY-ARCH-009` 注记；P1/P2 完成后形成 `XY-IMPL-027` | 文档 | 约束清单/修订记录齐全；契约与代码一致 |
| **P1 Core/Data 契约改造** | 新增 `SourceCancel`/`SourceRequestContext`/`SourceFailure`/`SourceErrorKind`/`SearchBooksResult`；改 `BookDiscoveryPort` 四个方法；同步调用点与 `ScriptedDiscovery`/`FixtureBookDiscovery`/`Scripted` 测试；`ReadingError::SourceFailed`、`DataError::SourceFailure(SourceFailure)` 与映射（`ChapterContentService`/`cache_repository` 补新分支）；Feature 搜索空结果+failures 映射 Error；顺手移除 app→data 直接依赖（Host 重导出 `ChapterSourceAdapter`/`DataError`，更新 `SampleSource` import） | `crates/xy-reader-core/src/error.rs`、`search/source_failure.rs`（新）、`search/ports/book_discovery_port.rs`、`search/usecases/*`、`library/usecases/update_catalog.rs`、`library/usecases/switch_book_source.rs`、`library/usecases/find_book_source_candidates.rs`、`crates/xy-reader-data/src/error.rs`、`search/discovery_fixture.rs`、`crates/xy-reader-host/src/lib.rs`、`bootstrap.rs`、`tests/*`、`apps/reader-slice/Cargo.toml`、`src/fixtures/sample_source.rs` | 五 crate/workspace/slice 全绿；fixture 行为与 UI 不变；新增单测覆盖 `SourceFailure` 映射、取消不写缓存、`fetch_chapters` 按 source_key 传参、全部源失败 Feature 返回 Error；`app` 不再直接依赖 `xy-reader-data`；`ui_gate.py` 通过 |
| **P2 真实适配器（无 JS）** | `xy-reader-platform` 增 `xy-domain`/`xy-net`/`xy-source` 直接依赖（`xy-rule` 经 `xy-source` 传递）与 `source_bridge/`（mapping/errors/discovery/chapter/tests）；首期 `SourceEngine::with_fetcher(fetcher, None)`，默认 HttpClient 但测试注入 mock；实现搜索、详情+目录、URL 解析、正文；`DataError::SourceFailure`/`DataError::Storage` 映射 | `crates/xy-reader-platform/Cargo.toml`、`src/source_bridge/{mod,mapping,errors,discovery,chapter,tests}.rs` | 零外网单测覆盖：搜索多源部分成功/全部失败/坏规则/超时/取消、详情+目录、options 保留、正文成功/失败、URL 匹配、书源转换空值/非法值；`cargo test` 全绿；`arch_gate`（后续）依赖边 allowlist 通过；不触达 UI |
| **P2b JS 打开** | 加 `xy-js` 依赖，构造 `QuickJsEvaluator` 并 `install_js_hook`；默认 `SourceEngine::new(HttpClient, Some(js))`；测试覆盖 `@js:` 规则成功、脚本异常映射 `Script`、3s 超时（测试用短超时注入）、取消；主线程阻塞边界：搜索/详情/目录/正文调用在 Host/Platform 工作线程，不阻塞 UI（沿用旧同步引擎+受控工作池） | `crates/xy-reader-platform/Cargo.toml`、`src/source_bridge/{mod,errors,tests}.rs`、`crates/xy-js/src/lib.rs`、`crates/xy-rule/src/{state,rule}.rs`、`crates/xy-domain/src/error.rs`、`crates/xy-source/src/context.rs`（Host 调用处留 P3） | JS 单测通过；失败注入全部有结构化错误；性能/资源满足 `XY-ARCH-010 §6` 基线；JS 仅在 Platform 工作线程执行；Host 接线时须在后台任务调用 |
| **P3 Host 接线与 UI 提示（已完成）** | Host `assemble` 按有无真实源选择 `CompositeBookDiscovery`（真实/夹具二选一，不混入）；正文路由器增加在线分支；Feature 对 `SearchBooksResult.failures` 保留状态并在搜索页显示「部分源失败/全部源失败」与重试；`LibraryError`/toast 展示 `SourceFailure.kind` 的友好文案（不展示 snippet）；`XY-ARCH-009` 能力矩阵网络/引擎按实测标 🟡（未跨平台实机前不标 ✅） | `crates/xy-reader-host/src/bootstrap.rs`、`lib.rs`、`composite_discovery.rs`、`chapter_router.rs`、`error.rs`；`crates/xy-reader-core/src/{error.rs,search/source_failure.rs}`；`crates/xy-reader-feature/src/search/mod.rs` 及各 Feature 错误文案；`apps/reader-slice/src/bindings/search.rs`、`ui/pages/SearchPage.slint`（仅既有状态位，不新增 Route）、`docs/design/XY-ARCH-009_*.md` | Host 集成测试用 mock fetcher 走通「加真实源 → 搜索 → 详情 → 加书架 → 更新目录 → 阅读正文 → 换源失败保留旧源」；UI 实测 1280×800 与 720×520；VS-16～VS-21 回归全绿；文档/实现记录同步（见 `XY-IMPL-029`） |
| **P4 词典/订阅/兼容回归（已完成）** | Platform `RealDictionaryExecutor`（HTTP + 旧 `xy-rule` 显示规则 + QuickJS 钩子）与 `RealFeedFetch`（`xy-net::parse_feed` 抓取 RSS/Atom）；Host `CompositeDictionaryExecutor`（`fixture://dict` 夹具优先）与 `CompositeFeedFetch`（`fixture://` 夹具优先、真实失败不回落）；订阅失败保留旧条目并写友好状态；旧引擎兼容语料与失败注入回归；`compat-scan` 复跑结果写入实现记录 | `crates/xy-reader-platform/src/source_bridge/{dict,feed,mod}.rs`、`crates/xy-reader-platform/Cargo.toml`、`crates/xy-reader-host/src/{dictionary_router,feed_router,bootstrap,lib}.rs`、`crates/xy-reader-core/src/subscription/usecases/refresh_subscription.rs`、`tools/compat-scan` 复用、`crates/xy-reader-host/tests/u_p4_dictionary_feed_host.rs` | 词典真实规则/未命中/HTTP 失败/无网络夹具短路测试通过；订阅 RSS/Atom 成功、500/坏 XML 保留旧条目与已读进度、不回落夹具测试通过；Go 工具链 + manifest + `compat-scan` 复核通过；能力矩阵更新；形成 `XY-IMPL-030` |

### 6.1 实施进展（2026-12-25）

| 阶段 | 状态 | 落地内容 | 验证 |
|---|---|---|---|
| P0 | 已完成 | §0.1/§0.2 约束复核与 D1/D2/D3 决策记录；方案状态改为已确认执行 | 文档复核 |
| P1 | 已完成 | Core `SourceCancel`/`SourceRequestContext`/`SourceErrorKind`/`SourceFailure`/`SearchBooksResult`、`ReadingError::SourceFailed`、`BookDiscoveryPort` 四方法带 `SourceRequestContext`；Data `DataError::SourceFailure` 与映射、缓存/正文分支；Feature 全失败映射错误/部分失败保留 items；`apps/reader-slice` 移除 `xy-reader-data` 直接依赖并由 Host 重导出 `ChapterSourceAdapter`/`DataError` | 五 crate 测试全绿（Core 31 / Data 16 / Platform 27 / Feature 10 / Host 79，合计 **163**） |
| P2 | 已完成（无 JS） | Platform `source_bridge/`：`mapping`（Legado 类型映射、raw_json 空串、`detail_key`、options URL）、`errors`（`XyError`→`SourceFailure`、超时/取消、`DataError` 映射）、`discovery`（`LegacySourceDiscovery` 搜索/详情+目录/取目录/URL 解析）、`chapter`（`LegacyChapterSource`）、`tests`（8 项零外网 mock 单测） | Platform 27 passed；切片 16 passed 且构建通过；根 workspace **301 passed**；`tools/ui_gate.py` 通过（`app.slint=686`，0 errors/0 warnings） |
| P2b | 已完成 | `xy-js` 依赖 + `production_engine`（`install_js_hook` + `QuickJsEvaluator`）；`Env.cancel`/`StageContext` 注入取消令牌、`rule_js_hook` 使用 `eval_js_with_cancel`；`JS_SCRIPT_ERROR_PREFIX` 将字段级 JS 异常映射 `Script`；`call_with_timeout` 外层超时/取消优先；3 项 JS 测试（全阶段 `@js:` 成功、URL/字段异常→`Script`、短注入超时/取消） | Platform **30 passed**；旧 crate 回归通过；五 crate **166**；根 workspace **304**；切片 16 且构建通过；`ui_gate` 通过（`app.slint=686`，0/0） |
| P3 | 已完成 | Host `CompositeBookDiscovery`（按启用真实源动态二选一、不回落夹具）+ `HostChapterSourceRouter`（本地/夹具/在线三路）；Core `SourceFailure::user_message`/`ReadingError::user_message`；Feature `SearchState::Partial` 保留 items/failures、全部失败「全部源失败」；搜索页「部分源失败/全部源失败」+「重试」且重试保留关键词；Host 本地回环 HTTP 集成测试（生产 HttpClient+QuickJS：搜索→详情→加书架→更新目录→阅读正文→换源失败保留旧源；部分/全部失败不回落夹具） | 五 crate **169**（Core 32/Data 16/Platform 30/Feature 10/Host **81**）；根 workspace **307**；切片 16 且构建通过；`ui_gate` 通过（`app.slint=686`，0/0）；Xvfb 实测 1280×800 与 720×520，证据 `docs/test/evidence/p3/` 6 张；新增 `XY-IMPL-029` |
| P4 | 已完成 | Platform `RealDictionaryExecutor`（`{q}`/`{{key}}` URL 模板 + `xy_source::java_url_encode` + `xy_rule::eval_string` 显示规则 + QuickJS；15s/2 次/4MB）与 `RealFeedFetch`（`xy-net` HTTP + `parse_feed` RSS 2.0/Atom 1.0/RDF；20s/2 次/8MB；相对链接/正文/时间/类型映射）；Host `CompositeDictionaryExecutor`/`CompositeFeedFetch` 双轨（夹具 `fixture://` 优先、真实失败不回落、装配失败 `HostError::Source`）；`RefreshSubscription` 失败状态改记 `user_message()`；订阅测试源迁移至 `fixture://feed/...`；Platform 直接依赖 `xy-rule`；Host 回环集成测试 2 项（词典 JS+夹具+未命中+500；RSS/Atom 成功、500/坏 XML 保留旧条目与已读进度、不回落夹具）；Go 工具链、manifest、`compat-scan` 复跑与归档一致 | 五 crate **171**（Core 32/Data 16/Platform 30/Feature 10/Host **83**）；根 workspace **309**；切片 16 且构建通过；`ui_gate` 通过（`app.slint=686`，0/0）；Go `go vet`/`go test` 通过；manifest `valid:true`；`compat-scan` 指标与归档一致；新增 `XY-IMPL-030` |

**实际差异记录**：P2 阶段 `source_bridge` 直接依赖为 `xy-domain`/`xy-net`/`xy-source`（`xy-rule` 经 `xy-source` 传递）；P4 起为评估词典显示规则**直接新增 `xy-rule` 依赖**（`source_bridge` 不直接引用 Data Repository，旧类型不出模块）；`resolve_book_url` 使用 `stage="resolve"` 表达 `bookUrlPattern` 配置失败；P2 测试为模块内 `source_bridge/tests.rs`（非独立 `tests/source_bridge_*.rs`）；`xy-reader-platform` 的 `with_default_http` 使用 `HttpClient::new()`（非 permissive）。P3 实际差异：① Host 集成测试未采用可注入 MockFetcher，而是在测试内起 `127.0.0.1:0` 回环 HTTP 站，直接覆盖生产 `with_default_http` + `QuickJsEvaluator` 路径；② 双轨判定采用书源 `source_url` 的 `http(s)://` 前缀，不解析规则；③ 正文路由对非 `http(s)://` 且非 `LOCAL_TXT_SOURCE_KEY` 的 key 一律归夹具以兼容既有示例/测试；④ 搜索页未新增 Route/属性，重试按钮复用既有 `run-search`；⑤ `SourceFailure::user_message` 只含来源名 + `kind` 短句（不含阶段/规则/请求/snippet），原 `Display` 不变；⑥ **UI 主线程仍同步调用在线 Host 接口，异步化未完成**（见 `XY-IMPL-029 §8`，需后续专项/发布收口前处理）；真实外网与自签证书仍未验证。P4 实际差异：① `RealDictionaryExecutor` 与 `RealFeedFetch` 同样落在 `source_bridge::{dict,feed}`，未新建 `subscription/feed_*` 目录；② 词典执行器保持 `Err(String)` 签名，内部经结构化 `SourceFailure` 分类后压成可读短句；③ 订阅真实抓取未映射 `enclosure`/`media:*`（`cover_url`/`media_url=None`）；④ 兼容语料/失败注入回归复用旧 `xy-net`/`xy-source`/`xy-rule`/`xy-js` 固定夹具测试 + 根 workspace 全量，未新增独立 `compat` Rust 测试 crate；⑤ `compat-scan` 复跑到临时目录与归档比对，归档报告未覆盖；⑥ 词典/订阅 UI 调用仍同步阻塞主线程，归入 `XY-IMPL-030 §6`。

**里程碑建议**：先做 **P0 + P1**（纯契约/测试，无外网、低风险），跑绿后停一次给用户验收，再启动 P2；P2 无 JS 证明引擎适配可行后再决定是否立即开 P2b，避免一次引入 QuickJS 编译/运行时风险。

---

## 7. 测试与失败注入矩阵

| 场景 | 注入方式 | 期望 |
|---|---|---|
| 搜索多源部分成功 | mock `HttpFetcher`：源 A 返回合法列表 HTML，源 B 500/连接错误/坏规则 | `SearchBooksResult.items` 含 A，`failures` 1 条带 source_key/stage/field/message/retryable；不丢 A |
| 全部源失败 | 所有源抛 `XyError::Network`/`Rule` | items 空 + failures 每源一条；Feature 层显示整体失败（不显示「没有搜索结果」） |
| 单源超时 | mock fetcher 睡眠阻塞 + 短 `per_source_timeout` | 该源 `timed_out=true`、failure `Timeout`；其他源不受影响；超时后取消信号生效 |
| 父取消/离开页面 | `SourceCancel.cancel()` 前置或请求中置位 | 返回 `Cancelled`，不写缓存/不改书架，无用户错误 toast |
| 目录/详情解析失败 | mock HTML 缺选择器 / 空目录 | `SourceFailed(Rule/Parse)` 含 `chapterList`/`name` 等字段与 snippet；不返回空目录成功 |
| 章节 options | 目录规则 `chapterUrl` 产出 `url,{json}`，正文 mock 断言收到同一 options | 正文请求按 options 正确构造（验证 `ChapterDraft.url` 拼接约定） |
| 正文缓存边界 | 正文成功后第二次读取；正文失败后检查缓存 | 首次写 raw cache；失败不写缓存、不改旧缓存；净化不改 raw cache（现有测试回归） |
| URL 解析 | 书源 `bookUrlPattern` 命中/不命中/无源 | 命中直接走该源；无命中按序尝试并汇总失败；不返回示例书 |
| JS（P2b，已覆盖） | `@js:` 正常、抛异常、死循环超 3s、超内存 | 成功/`Script` 带 rule+message/短注入超时 `Script`/外层超时 `Timeout`/取消 `Cancelled`；JS 仅在 Platform 工作线程执行；`xy-js` 超内存回归保留 |
| 双轨隔离 | 有真实源 + 库中同时存在夹具示例源 | 真实源失败时返回失败，不混入 fixture 示例书；无真实源时才走夹具 |
| 词典真实规则（P4，已覆盖） | 回环 HTTP：URL 模板含中文查询词、CSS 显示规则 + `@js:`、未命中节点、HTTP 500 | 命中含 URL 编码请求与 JS 结果；未命中 `Ok(None)` 不伪造；500 返回「网络连接失败」且不含 snippet/不回退夹具 |
| 词典无网络降级（P4，已覆盖） | 库中同时有 `fixture://dict` 与真实规则；查夹具固定词 | 夹具首条命中短路，回环请求数不增加；其余词继续真实规则 |
| 订阅真实抓取（P4，已覆盖） | 回环 RSS 2.0 / Atom 1.0：2 条/1 条，含相对链接与 `content:encoded` | 正确映射标题/链接/正文/时间/类型，打开文章读真实正文，不出现夹具示例文案 |
| 订阅失败保留（P4，已覆盖） | 首次成功后服务端 500 或坏 XML；恢复后再刷新 | 失败返回友好错误并写 `last_update_status=error`/友好 `last_update_error`；旧条目/已读/进度保留、不回落夹具；恢复后正常新增/更新 |
| 数据边界 | 备份/恢复、清缓存、换源失败 | 书源/规则/书架/进度不变；换源失败保留旧来源与原目录（现有用例回归） |

---

## 8. 决策记录（2026-12-25 已确认按推荐执行）

| 编号 | 决策 | 推荐选项 | 备选与影响 |
|---|---|---|---|
| D1 | `BookDiscoveryPort` 是否按 §4.3 **直接改签名**（带 `SourceRequestContext`、`source_key`/`toc_url`、`SearchBooksResult`） | **直接改（已采纳）**：当前仅夹具+测试替身 3 处实现，一次性改干净，避免后续再造一层包装 | 保留旧方法另加 `_with_context` 新方法：改动小但双轨长期存在，容易忘传上下文；不推荐 |
| D2 | 结构化失败如何进入 Core | **新增 `ReadingError::SourceFailed { failure: SourceFailure }` + `DataError::SourceFailure(SourceFailure)`（已采纳）**，保留 `DataError::Source(String)`；`SourceFailure` 用字符串 stage 字段，避免 Core 依赖旧 `SourcePhase` | 用 `ReadingError::ContentUnavailable(String)` 拼文本：无分类/不可诊断，违反 `XY-ARCH-010 §5.1`；直接替换 `DataError::Source` 会破坏既有探索/本地 TXT 调用点；不推荐 |
| D3 | 首期是否先 **无 JS**（P2 后再 P2b） | **先无 JS（已采纳）**：旧 `SourceEngine` 注入 `None` JS，`@js:` 规则报结构化 `Script/Unsupported`；P2b 单独开 `QuickJsEvaluator` | 首期就带 `xy-js`：一次引入 QuickJS 编译与运行时风险，测试面大；若用户要求一次到位则直接做 P2b，但 P2 仍需保留无 JS 测试夹具 |

> 另有两项**无需确认的默认**（如不反对按此执行）：① 适配器落 `xy-reader-platform::source_bridge` 并登记旧引擎依赖 allowlist；② 章节 options 暂以 `url,{json}` 拼入 `ChapterDraft.url`，不改表结构。

---

## 9. 风险与应对

| 风险 | 应对 |
|---|---|
| 旧 `xy-js` 首次加入新基线依赖导致编译/链接问题 | 放 P2b 单独提交，保留无 JS 编译/测试路径；`xy-reader-platform` 只在 P2b 加 `xy-js` |
| 同步阻塞引擎占用 UI 线程 | 首期只在测试/Host 工作线程调用；P3 接入前补线程池与取消传播验证；不在 Binder 回调直接请求 |
| 多源同 `book_url` 串目录/串正文 | P1 即改 `fetch_chapters` 带 `source_key`；正文按 `book.source_key` 路由；`detail_key` 不透明编码 source_id+url |
| 章节 options 丢失导致正文规则失败 | P2 即按 `url,{json}` 保留并在单测断言；若后续判定 URL 列不宜承载 options，再立小迁移/字段方案 |
| 夹具与真实源混淆、示例数据冒充结果 | Host 双轨按「是否存在启用真实源」二选一；真实失败不自动回退夹具；`FixtureOptions` 保持默认不 seed |
| 旧引擎错误/日志泄漏正文或 Cookie | 适配错误只保留截断 snippet（≤2048）；URL 脱敏；不写日志全文；`XY-ARCH-011` 安全底线验收 |
| 依赖边扩大与架构漂移 | 实施前先落 `XY-ENG-002` 依赖门禁/allowlist（或至少同步清单评审）；旧依赖附退出条件（XY-IR/新引擎落地后移除） |
| 误把夹具/真实回归破坏 VS-16～VS-21 | P1/P2 不改 UI 行为；P3 只接既有搜索状态条与重试按钮，且每次跑五 crate+workspace+slice+ui_gate 全量回归（P3 实测已通过） |
| 在线请求阻塞 UI 主线程 | P3/P4 已在回环/桌面验证功能，但 Binder 仍同步调用在线路径（搜索/详情/正文/词典/订阅刷新，最长至单请求超时 15～30s）；`XY-IMPL-029 §8` 与 `XY-IMPL-030 §6` 列为已知边界，后续将耗时操作迁至后台线程/事件回投后再宣称满足 `XY-ARCH-011` |

---

## 10. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-25 | v1.0 | 首次成文：按 `XY-ARCH-010` 盘点新基线端口/错误/适配缺口（G1～G7），给出取消/超时/结构化失败/发现端口契约草案、Platform `source_bridge` 适配器设计、双轨路由、P0～P4 分阶段实施与失败注入矩阵；登记三项待确认决策（D1 端口直接改签名 / D2 `ReadingError::SourceFailed` / D3 首期无 JS） |
| 2026-12-25 | v1.0（复核修订） | 用户要求复核后开始实施：新增 §0.1 直接/间接约束文档清单与 §0.2 复核修订；修正 `BookSourceType` Legado 数值映射（Image=2/Video=3）；D1/D2/D3 采纳推荐；明确 `DataError::SourceFailure` 新变体保留 `Source(String)`、`SourceCancel.on_cancel` 回调传播、`search_books` 全部失败返回 `Ok(failures)`、`source_key=source_url`、`detail_key` 编码与 `page=1` 约定 |
| 2026-12-25 | v1.0（实施进展） | P1/P2 实施记录：Core/Data 源端口与错误契约落地；Platform `source_bridge` 无 JS 适配器与零外网 mock 测试落地；五 crate 163、根 workspace 301、切片 16、`ui_gate` 0/0；修正 allowlist 为直接依赖 `{xy-domain, xy-net, xy-source}` 与 `to_legacy_source`/`{failure}` 文案；P2b/P3/P4 未开始 |
| 2026-12-25 | v1.0（实施进展） | P2b 实施：Platform `production_engine` 注入 `QuickJsEvaluator`（3s/64MB、每任务隔离 Runtime）；`Env.cancel`/`StageContext` 传播取消并在规则钩子用 `eval_js_with_cancel`；字段级 JS 异常经 `JS_SCRIPT_ERROR_PREFIX` 转 `Script`；`call_with_timeout` 外层超时/取消优先；五 crate 166 / 根 workspace 304 / 切片 16 / `ui_gate` 686 0/0；新增 `XY-IMPL-028`；P3/P4 未开始 |
| 2026-12-25 | v1.0（实施进展） | P3 实施：Host `CompositeBookDiscovery` 动态双轨（启用真实文本源只走真实、不回落夹具）+ `HostChapterSourceRouter` 三路正文；Core `SourceFailure/ReadingError::user_message` 友好文案（不含 snippet/规则/请求）；Feature `SearchState::Partial` 保留 items/failures；搜索页部分/全部失败提示 + 重试（保留关键词）；Host 本地回环 HTTP 集成测试 2 项（生产 HttpClient+QuickJS 全链路、换源失败保留旧源、部分/全部失败不回落夹具）；Xvfb 1280×800/720×520 证据 6 张；五 crate **169** / 根 workspace **307** / 切片 16 / `ui_gate` 686 0/0；新增 `XY-IMPL-029`；P4 未开始；UI 主线程同步调用在线路径列为已知边界 |
| 2026-12-25 | v1.0（实施进展） | P4 实施：Platform `RealDictionaryExecutor`（HTTP + 旧 `xy-rule` 显示规则 + QuickJS）与 `RealFeedFetch`（`xy-net::parse_feed` 抓 RSS/Atom）；Host `CompositeDictionaryExecutor`/`CompositeFeedFetch` 双轨（夹具 `fixture://` 优先、真实失败不回落）；`RefreshSubscription` 失败状态记 `user_message`；Platform 直接依赖 `xy-rule`；Host 回环集成测试 2 项（词典真实规则/未命中/500/夹具无网络短路；RSS/Atom 成功、500/坏 XML 保留旧条目与已读进度、不回落夹具）；Go 工具链/manifest/`compat-scan` 复核一致；五 crate **171** / 根 workspace **309** / 切片 16 / `ui_gate` 686 0/0；新增 `XY-IMPL-030`；`XY-PLAN-008` 全部阶段完成，UI 主线程同步与真实外网/跨平台边界保留 |
