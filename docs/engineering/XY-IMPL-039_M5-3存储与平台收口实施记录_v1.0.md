# XY-IMPL-039：E6-M5-3 存储与平台收口实施记录 v1.0

> 日期：2026-12-26｜阶段：`XY-PLAN-014 §5 E6-M5-3`（`XY-PLAN-013` M5 子集）｜状态：✅ M5-3 代码/测试/证据/文档完成，**待用户确认后进入 M5-4**
> 依据：`XY-PLAN-014 v1.0（补充 2）` §5 M5-3、§6.2.1 `M5-3-a`；`XY-ARCH-009`（内部 v1.1，文件名沿用 v1.0）；`XY-ARCH-005 §4.2/§8.1`；`XY-SPEC-003 §2.12`；`XY-SPEC-006/007` 现状登记；`XY-ARCH-007 §2.8`。
> 被测提交：`618605f`（`refactor(engine): M5-3 收口 store 存储层并清理平台与迁移词典/订阅执行器`）；归档 tag：`archive-e6-m5-3-reader-data-and-platform^{}` = `bab8100`（旧实现删除前最后提交）。
> 约束：不改 `apps/reader-slice/ui/**` 与 `src/layout.rs`、不改 UI 行为/路由/浮层、不改数据库 schema（仍 v11、无 `0012+` 迁移）、`RequestGenerations` 9 槽与 Reader 异步边界不变。
> 证据：`docs/test/evidence/engine-slice/e6-m5/m5_3_*`。

## 1. 实施范围与目标

- 新建 `crates/xy-reader-store`：承接原 `xy-reader-data` 全部源码（`xy_reader_data::` → `crate::`）与 `xy-reader-platform` 的 `database/`（含迁移 `0001`～`0011` + `mod.rs`）、`backup/`、`blob/`、`diagnostics.rs`；默认依赖只允许 `xy-reader-model` 与基础库（rusqlite/serde/regex/thiserror/chrono），不依赖 platform/app/旧 `xy-*`。
- `xy-reader-platform` 去 `source_bridge/` 与 DB/排版/本地/备份/blob/诊断实现，只保留系统能力（`clock`、`local_date`、`system_theme`）+ `lifecycle.rs`（驱动 `xy-reader-model::AppScope` 启停/取消/离线）+ `browser/` 降级占位；默认依赖只保留 `xy-reader-model`、`chrono` 与 Windows target `windows-sys`，不引入 WebView。
- `AppScope` 从 `xy-reader-source` 迁至 `xy-reader-model`（source 保留兼容重导出）；`DictionaryRuleExecutor` 端口上移 `xy-reader-model`。
- 真实词典执行器迁 `xy-reader-rule::RealDictionaryExecutor`；真实订阅解析/抓取迁 `xy-reader-net::feed`（`RealFeedFetch` + RSS 2.0/Atom 1.0/RDF/OPML 解析）；Legacy 桥仅留 `xy-reader-app/test-support/legacy_bridge` 作回退对照。
- 壳层组合根切到 Native-only 生产装配（旧 `EngineBackend::Legacy` 分支显式报错），`tools/engine_gate.py` 升 v1.3 纳入 store 与过渡规则；`xy-reader-data` 移出 workspace members（21 个，含 2 个 spike）并打归档 tag。

## 2. 结构与依赖变化

### 2.1 新建 `xy-reader-store`（根 members 21 不变，替换旧 `xy-reader-data`）

- `git mv` 迁入：旧 data 的 `src/*`（含 `cache/`、`dictionary/`、`explore/`、`library/`、`reader/`、`settings/`、`source/`、`subscription/`、`time/`、`database/` 等全部模块）与 platform 的 `database/`、`backup/`、`blob/`、`diagnostics.rs`；旧 `crates/xy-reader-data` 删除。
- `Cargo.toml`：默认依赖 `xy-reader-model`、`rusqlite`、`serde`、`serde_json`、`regex`、`thiserror`、`chrono`；新增可选 feature `compat-ports = ["dep:xy-text", "dep:xy-local"]`，仅用于承接原 platform 过渡适配 `layout/` → `src/compat/text_layout.rs`、`local/txt.rs` → `src/compat/local_txt.rs`（M5-4 迁出后删除）。
- 新增 `src/local_date.rs`：`DefaultLocalDateProvider`（与 platform 同实现，因 store 不能依赖 platform），用于无系统日期实现时的默认回退；platform 的系统实现仍可由壳层注入。
- `lib.rs` 导出原 data 公开面 + `SqliteReaderStore` / `FileBackupArchive` / `FileBlobStore` / `DiagnosticService` + `DefaultLocalDateProvider`；`compat-ports` 下导出 `TextChapterLayout` / `LayoutOptions` / `EdgeInsets` / `LocalTxtParser` / `LocalTxtFileSource`。
- 迁移 SQL `0001`～`0011` 与 `mod.rs` 相对归档基线 `bab8100` 位于 `crates/xy-reader-platform/src/database/migrations/`，迁入后逐文件 blob 哈希一致（12/12 OK，differences=0）；无 `0012+`。
- 文件长度棘轮：`src/explore/repository.rs` 508 行、`src/database/stores/book_group_store.rs` 444 行随迁移登记为 `STORE_MIGRATED_OVER_400`（只允许不增长）；其余 store 文件仍受 ≤400 行约束。

### 2.2 `xy-reader-platform` 清理与新增

- 删除 `src/source_bridge/`（`dict.rs` / `feed.rs` / `mod.rs`）、`src/layout/`、`src/local/`、`src/backup/`、`src/blob/`、`src/database/`、`src/diagnostics.rs`。
- 原 `source_bridge` 的 Legacy 桥（`chapter.rs` / `discovery.rs` / `errors.rs` / `mapping.rs` / `tests.rs`）git mv 到 `crates/xy-reader-app/src/test_support/legacy_bridge/`，`mod.rs` 导出 `LegacyChapterSource` / `LegacySourceDiscovery`，内部导入改 `xy_reader_store::`。
- `Cargo.toml`：默认只保留 `xy-reader-model`、`chrono` 与 Windows target `windows-sys`；移除 `xy-domain` / `xy-js` / `xy-net` / `xy-rule` / `xy-source` 等旧依赖。
- `src/lib.rs`：仅导出 `clock`、`local_date`、`system_theme`、`lifecycle`、`browser`。
- 新增 `src/lifecycle.rs`（≤400 行）：`LifecyclePhase::{Running, Background, Stopped}`；`Lifecycle::new/scope/phase/can_accept_work/start/enter_background/enter_foreground/set_offline/shutdown`；后台/离线分别驱动 `AppScope` 的 `set_background` / `set_offline`；`shutdown()` 取消根作用域并进入不可复活终态（修复 CAS 自身旧值导致重复 shutdown 返回 true 的问题，改为循环 load+CAS）；2 单测通过。
- 新增 `src/browser/mod.rs`（≤400 行）：`BrowserSolveRequest` / `BrowserSolveResponse`、`BrowserError::{Unsupported, Cancelled}`、`BrowserSolver` trait、`UnsupportedBrowserSolver`、`degraded_browser_solver()`；不引入 WebView、不实现 L2；2 单测通过。

### 2.3 模型上移与兼容重导出

- `AppScope` 与 `derive_cancel` 从 `xy-reader-source/src/scope.rs` 迁至 `xy-reader-model/src/scope.rs`，model `lib.rs` 导出；`xy-reader-source/src/scope.rs` 重建为兼容重导出 `pub use xy_reader_model::{derive_cancel, AppScope};`，并修复 model 内部对 `SourceCancel` 的导入。
- `DictionaryRuleExecutor` trait 上移 `xy-reader-model/src/dictionary/ports/dictionary_rule_executor.rs`（model `dictionary/mod.rs`、`ports/mod.rs` 导出）；store 的 `dictionary_rule_executor.rs` 改为重导出 + 保留 `FixtureDictionaryExecutor`。

### 2.4 词典执行器迁至 `xy-reader-rule`

- 新增 `crates/xy-reader-rule/src/dictionary.rs`（≤400 行），导出 `RealDictionaryExecutor`：`new(http: Arc<dyn HttpFetcher>, js: Option<Arc<dyn JsEvaluator>>)`。
- 复用新引擎 `compile_rule` / `RuleExecutor` / `RuleContext` 与 `exec::template::detect_kind`；URL 模板支持 `{{key}}` / `{{q}}` / `{q}` 并做 Java `URLEncoder` 风格 UTF-8 编码；`show_rule` 为空时 JSON 原样 trim、HTML 走 `html_to_text`；错误固定可读文案且不泄露响应/URL；2 单测通过。
- app test-support 与壳层 `dictionary_router.rs` 各新增 `build_real_dictionary_executor()`：构造 `NetClient::new(NetConfig::source_compat(), MemoryCookieStore)` → `NetHttpFetcher` → `HostRuleBridge` + `JsPool` → `RealDictionaryExecutor::new(http, Some(js_pool))`。

### 2.5 订阅解析/抓取迁至 `xy-reader-net::feed`

- `blocking.rs` 为 `NetHttpFetcher` 新增 `pub fn fetch_net(&self, request: &NetRequest, cancel: &SourceCancel) -> Result<NetResponse, NetError>`（复用内部运行时线程）。
- 新增 `crates/xy-reader-net/src/feed/{mod.rs,html.rs,opml.rs,fetch.rs,tests.rs}`：`ParsedArticle` / `ParsedFeed` / `FeedParseError`、`parse_feed`（RSS 2.0 / Atom 1.0 / RDF）、`html_to_text`、`parse_opml` / `build_opml` / `OpmlOutline`、`RealFeedFetch` 实现 `FeedFetchPort`。
- `fetch.rs` 行为：仅允许 `http(s)://`；`GET` + `Accept: application/rss+xml, application/atom+xml, application/xml, text/xml, */*`；`timeout_ms=20000`、`max_bytes=8MB`、`enabled_cookie_jar=false`、重试 `max_attempts=2`（base 350 / max 5000）；相对 link 用 `Url::join`；`pub_date` 格式 `%Y-%m-%d`；content 优先 `content_text` 再 `summary`；空 title 兜底 `无标题文章 {index+1}`；`article_key=guid`（无 guid 保持原始 link 字符串）；`sort_key=format!("{:04}", index)`；`SubscriptionKind::Image` → `Article`；错误映射固定文案（网络连接失败/请求超时/请求已取消/订阅请求需要站点验证/订阅请求过于频繁/不支持），4xx 与坏 XML 不重试；`sanitize_request_url` 去 fragment/query 并截 512。
- `xy-reader-net/Cargo.toml` 新增 `roxmltree = "0.21"`、`chrono`；`lib.rs` 增 `pub mod feed;`。
- 测试：`feed/tests.rs` 2 条（RSS/Atom 解析与安全内容、OPML roundtrip）；集成 `tests/feed_fetch.rs` 4 条（相对链接/标题兜底/Image→Article、4xx 安全错误不重试、坏 XML Parse 不重试、非 http(s) Unsupported），全部通过。

### 2.6 app / 壳层组合根装配切换

- `xy-reader-app/Cargo.toml`：`test-support` 可选依赖由旧 `xy-reader-platform` 改为 `xy-reader-store`（启用 `compat-ports`），并新增旧 `xy-domain` / `xy-js` / `xy-net` / `xy-source` optional 依赖仅供 `legacy_bridge`；默认依赖仍只有 `xy-reader-model`。`test_support/mod.rs` 增加 `pub mod legacy_bridge;`。
- `apps/reader-slice/Cargo.toml`：`xy-reader-data` 换 `xy-reader-store`（启用 `compat-ports`）；Cargo.lock 与切片 Cargo.lock 已更新。
- app 与壳层源码/测试导入 `xy_reader_data::` 全部改 `xy_reader_store::`；bootstrap 从 store 导入 DB/blob/backup/diagnostics/`LayoutOptions`/`LocalTxt`/`TextLayout`，platform 只导入 `SystemClock` / `DefaultLocalDateProvider` / `DesktopSystemThemeSource`；订阅改 `xy_reader_net::feed::RealFeedFetch`；app bootstrap 的 Legacy 导入改 `crate::test_support::legacy_bridge::{LegacyChapterSource, LegacySourceDiscovery}`。
- 壳层生产组合根：`EngineBackend::Legacy` 分支返回 `HostError::Source("Legacy 引擎仅用于 test-support 回退对照，生产壳层仅支持 Native")`；Native 通过新增 `build_native_engine_with_cache_and_scope(..., Lifecycle::new().scope())` 共享平台生命周期 scope，`native_source` 提供 `build_native_engine_with_scope`；删除未用旧包装 `build_native_engine` / `build_native_engine_with_cache` 消除 dead_code warning。
- 保持边界：壳层 bootstrap 中 `let lifecycle = Lifecycle::new()` 目前仅作根 `AppScope` 生成器，局部变量随装配返回 drop，**尚未保存并接线窗口前后台/关闭事件**（留 W1/后续壳层）；`Lifecycle` 自身启停/取消已由 platform 单测覆盖。
- app `host.rs` 的 `test_store` / `store()` 类型改为 `xy_reader_store::SqliteReaderStore`；集成测试 `c_reading_resume.rs` 的 `LayoutOptions` 改 `xy_reader_store::LayoutOptions`。

### 2.7 归档与门禁 `v1.3`

- 删除旧 `crates/xy-reader-data` 并移出根 members；删除前在 `bab8100` 创建 annotated tag **`archive-e6-m5-3-reader-data-and-platform`**（旧 `xy-reader-data` + platform `source_bridge`/DB/排版/本地/备份/blob/诊断最后状态）。
- `tools/engine_gate.py` 升 **v1.3**：`ENGINE_CRATES` 加入 `xy-reader-store`；G1 白名单允许；G3 矩阵 `xy-reader-store -> {"xy-reader-model"}`；G2 允许 `xy-reader-store` 仅在 optional 且名为 `compat-ports` 的 feature 下依赖 `xy-text`/`xy-local`；G5 对 `xy-reader-store` 两个迁移旧文件按不增长棘轮、其余仍 ≤400；G4/G6 覆盖 store；G7 特殊处理 `xy-reader-app`：允许 optional 旧引擎依赖（供 `legacy_bridge`），但 default feature 不得含 `test-support`，出现非 optional 旧依赖仍报错；版本输出 v1.3。

## 3. 验收结果（2026-12-26 实跑，干净 worktree `618605f`）

- 验收隔离：`/tmp/xy-m5-3-clean`（detached `618605f`，`git status --short` 为空）；主工作区并发 UI WIP 与其他会话改动未触碰、未暂存。`corpus/private/unique.json` 仅复制到该 worktree 作 ignored 输入。
- 构建缓存：根 `/home/user/.cache/xy-m5-target`；切片 `/home/user/.cache/xy-slice-target`。

| 检查 | 结果 | 证据 |
|---|---|---|
| `cargo test --workspace` | **436 passed / 0 failed / 0 ignored**；**102** test-result 目标；rc=0 | `m5_3_root_test_clean_20261226.log`、`m5_3_test_summary_20261226.txt` |
| `cd apps/reader-slice && cargo test` | **18 passed / 0 failed / 0 ignored**；rc=0 | `m5_3_slice_test_20261226.log` |
| `cd apps/reader-slice && cargo build` | 成功，**0 warning** | `m5_3_slice_build_20261226.log` |
| `cargo fmt --all -- --check`；切片 `cargo fmt -- --check` | 均通过（rc=0） | `m5_3_test_summary_20261226.txt` |
| `python3 tools/engine_gate.py --json` | **v1.3，members=21，errors=0 / warnings=0**；model 100/282、rule 34/400、js 25/323、net 27/303、source 29/378、store 95/508 | `m5_3_engine_gate_20261226.json` |
| `python3 tools/engine_fixture.py --check` | `OK：200 条夹具与重算一致，b1=127`，rc=0 | `m5_3_fixture_20261226.log` |
| `python3 tools/ui_gate.py` | **app.slint=686 行；errors=0 warnings=0** | `m5_3_ui_gate_20261226.log` |
| UI 25 文件哈希 | **25/25 OK**，rc=0 | `m5_3_ui_hashes_20261226.log` |
| `cargo tree -p xy-reader-app --edges normal` | 内部仅 `xy-reader-app` + `xy-reader-model` | `m5_3_cargo_tree_app_20261226.txt` |
| `cargo tree -p xy-reader-platform --edges normal` | 内部仅 `xy-reader-platform` + `xy-reader-model` | `m5_3_cargo_tree_platform_20261226.txt` |
| `cargo tree -p xy-reader-store --edges normal` | 内部仅 `xy-reader-store` + `xy-reader-model`（`compat-ports` 可选未启用） | `m5_3_cargo_tree_store_20261226.txt` |
| schema / 迁移等价 | 12 文件 blob 哈希与 `bab8100` 平台旧路径一致（differences=0）；`0001`～`0011` 共 11 SQL + `mod.rs`；无 `0012+` | `m5_3_schema_ui_check_20261226.txt` |
| UI/壳层边界 | `git diff --name-only bab8100..HEAD -- apps/reader-slice/ui apps/reader-slice/src/layout.rs` = 0 行；`app.slint=686` | `m5_3_schema_ui_check_20261226.txt` |
| 生命周期 / 浏览器占位 | platform `lifecycle` 2 单测、`browser` 2 单测通过；`shutdown()` 幂等 | `m5_3_root_test_clean_20261226.log` |
| 词典 / 订阅新实现 | rule 2 单测、net feed 2 单测 + `feed_fetch` 4 集成测试全部通过 | `m5_3_root_test_clean_20261226.log` |
| 测试数对比 | M5-2 基线 424 → **436（+12）**；切片保持 **18**；不下降 | `m5_3_gate_results_20261226.md` |

## 4. M5-3 核查项对照

- [x] `xy-reader-store` 独立承接 DB/迁移/备份/诊断/缓存存储；schema 仍 v11、无 `0012+`；迁移序列与 SQL 逐文件一致（blob 哈希 12/12 相同）。
- [x] 备份导出/恢复、清缓存、删书级联、诊断报告与 M5-0 快照等价：承接代码为 git mv 级迁移且原单测全部随迁通过，无逻辑差异；失败路径保留旧值与事务回滚测试沿用并通过。
- [x] `xy-reader-platform` 不再含 `source_bridge`、默认依赖仅 `xy-reader-model`（+chrono/windows-sys）、不依赖旧 `xy-*`/UI/业务用例；`lifecycle.rs` 启停/取消 2 单测通过；`browser/` 无 WebView 依赖、无平台外 `cfg(target_os)`（2 单测）。
- [x] 词典/订阅新实现测试通过：`RealDictionaryExecutor` 2 单测、`RealFeedFetch` RSS/Atom/RDF/OPML 2 单测 + 4 回环抓取集成测试，错误文案/不重试/相对链接/标题兜底等对照旧行为；过渡差异仅 `compat-ports`/`legacy_bridge` 并登记待 M5-4/M5-5 关闭。
- [x] `xy-reader-app` 默认依赖仍仅 `xy-reader-model`；壳层装配更新后构建/测试通过（切片 18、build 0 warning）；`ui` 零 diff、`app.slint=686`、`ui_gate` 通过、25 哈希 OK。
- [x] 文档按 §6 更新并链接可解析（ARCH-009 v1.1 文件名沿用 v1.0、ARCH-005 §4.2/§8.1、ARCH-007 §2.8、SPEC-003 §2.12/变更记录、SPEC-006/007 现状登记、PLAN-014 §5/§6.2.1/§12/§13、本记录）；旧 `xy-reader-data` 移出 members 并有归档 tag `archive-e6-m5-3-reader-data-and-platform`@`bab8100` 与证据。

## 5. 已知限制与后续边界

1. **`compat-ports` 过渡**：`xy-reader-store` 通过可选 feature 暂承接原 platform 的排版（`TextChapterLayout`/`LayoutOptions`/`EdgeInsets`）与本地 TXT（`LocalTxtParser`/`LocalTxtFileSource`）；M5-4 迁入 `xy-reader-text`/`xy-reader-local` 后删除该 feature 与 `src/compat/`，届时 store 恢复纯存储定位。
2. **Legacy 仅存于 test-support**：`LegacySourceDiscovery`/`LegacyChapterSource` 位于 `xy-reader-app/src/test_support/legacy_bridge/`，依赖 optional `test-support` 的旧 `xy-domain/net/source/js`；生产壳层 Legacy 分支显式返回错误，仅 Native 可装配；M5-5 删除旧引擎时一并移除。
3. **Lifecycle 窗口事件未接线**：`Lifecycle` 提供启停/后台/离线/关闭 API 与根 `AppScope`，当前仅在组合根生成 scope 注入 Native 引擎；窗口前后台切换/应用关闭事件尚未挂接，留 W1/后续壳层接线（不阻塞 M5-3 结构收口，已在 ARCH-009 注明）。
4. **真实外网/平台未复测**：真实外网 R-1、自签证书、Windows/Android 构建不在本轮范围（沿用 M5-1 实测），本轮订阅/词典验证为本地回环 HTTP 与夹具/单元测试。
5. **UI 异步化未改**：Reader 主线程同步调用在线路径的异步边界保持 M5-2 既有状态，本轮零 UI 改动。
6. **文档版本口径**：`XY-ARCH-009` 为保持 `00-项目文档总索引.md`/`README.md` 既有链接稳定，文件名沿用 `_v1.0.md`、正文头部升 **v1.1**（已注明）；`XY-ENG-002` 未同步升版（当前仍记录 v1.2 门禁；是否随 M5-4 更新由后续阶段决定）。

## 6. 证据与文档同步

- 证据目录：`docs/test/evidence/engine-slice/e6-m5/m5_3_gate_results_20261226.md`、`m5_3_test_summary_20261226.txt`、`m5_3_clean_status_20261226.txt`、`m5_3_root_test_clean_20261226.log`、`m5_3_slice_build_20261226.log`、`m5_3_slice_test_20261226.log`、`m5_3_engine_gate_20261226.json`、`m5_3_ui_gate_20261226.log`、`m5_3_ui_hashes_20261226.log`、`m5_3_fixture_20261226.log`、`m5_3_cargo_tree_app_20261226.txt`、`m5_3_cargo_tree_platform_20261226.txt`、`m5_3_cargo_tree_store_20261226.txt`、`m5_3_schema_ui_check_20261226.txt`。
- 文档同步：`XY-ARCH-009`（内部 v1.1：平台能力矩阵、分层/依赖、生命周期/browser、已落地 §2.6、变更记录）；`XY-ARCH-005`（§4.2 端口实现载体、§8.1 M5-3 映射）；`XY-ARCH-007`（§2.7/§2.8 现状注记与旧 crate 退场）；`XY-SPEC-003`（§2.12 M5-3 载体注记、版本头与变更记录）；`XY-SPEC-006/007`（迁移/存储实现路径现状登记与变更记录）；`XY-PLAN-014`（M5-3 核查项、§6.2.1、§12 状态与记录、§13 变更记录）。
- 提交：代码与门禁 `618605f`；文档与证据单独提交（仅暂存本任务文件，不纳入主工作区并发 UI WIP 与既有索引/README/PLAN-015 等改动）。

## 7. 下一步

- 等待用户确认 M5-3 完成；确认后进入 **M5-4 文本/本地/渲染迁移**：将 `xy-reader-store::compat` 承接的排版/本地 TXT 迁移到 `xy-reader-text` / `xy-reader-local`（及渲染层 `xy-reader-render`），删除 store `compat-ports` 过渡 feature，并完成对应测试、门禁与文档回填。